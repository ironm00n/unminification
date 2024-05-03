use std::collections::VecDeque;

use crate::{ident_eq, module_test, opt_parens, transform_test, utils::is_undefined, TransformVisitor};
use swc_core::{atoms::Atom, common::DUMMY_SP, ecma::ast::*};

/// Returns the first object in a [MemberExpr]:
///
/// ex: returns `foo` in `foo.bar.baz`
fn base_obj(mem_expr: &MemberExpr) -> Box<Expr> {
	match mem_expr {
		MemberExpr { obj: box Expr::Member(inner), .. } => base_obj(&inner),
		_ => mem_expr.obj.clone(),
	}
}

/// Converts a [MemberExpr] into a [OptChainExpr] where the optional value is
/// the base object
///
/// ex: `foo.bar.baz` ➞ `foo?.bar.baz`
fn opt_chain_base(mem_expr: &MemberExpr) -> OptChainExpr {
	match mem_expr {
		MemberExpr {
			obj: box Expr::Member(inner), prop, ..
		} => OptChainExpr {
			base: Box::new(OptChainBase::Member(MemberExpr {
				obj: Box::new(Expr::OptChain(opt_chain_base(inner))),
				prop: prop.clone(),
				span: DUMMY_SP,
			})),
			optional: false,
			span: DUMMY_SP,
		},
		MemberExpr { obj, prop, .. } => OptChainExpr {
			base: Box::new(OptChainBase::Member(MemberExpr {
				obj: obj.clone(),
				prop: prop.clone(),
				span: DUMMY_SP,
			})),
			optional: true,
			span: DUMMY_SP,
		},
	}
}

impl TransformVisitor {
	/// converts functions defined on objects to use the ES6 shorthand notation
	/// this might create issues since methods defined using the ES6 syntax cannot
	/// be constructed with `new`
	pub fn obj_method(&mut self, prop: &mut Prop) {
		match prop {
			Prop::KeyValue(KeyValueProp {
				key: key @ PropName::Ident(..),
				value: box Expr::Fn(FnExpr { ident: None, function }),
			}) => {
				*prop = Prop::Method(MethodProp {
					key: key.clone(),
					function: function.clone(),
				})
			}
			_ => {}
		}
	}

	/// - `foo == null ? undefined : foo.bar` ➞ `foo?.bar`
	/// - `foo == null ? undefined : foo.bar()` ➞ `foo?.bar()`
	pub fn restore_optional_chaining(&mut self, expr: &mut Expr) {
		match expr {
			// foo == null ? undefined : foo.bar
			Expr::Cond(CondExpr {
				test: box Expr::Bin(BinExpr {
					op: op!("=="),
					left: box Expr::Ident(test_ident),
					right: box Expr::Lit(Lit::Null(..)),
					..
				}),
				cons: ref undef,
				alt: box Expr::Member(mem_expr),
				..
			}) if let Some(base_ident) = base_obj(mem_expr).as_ident()
				&& test_ident.to_id() == base_ident.to_id()
				&& is_undefined(undef) =>
			{
				*expr = Expr::OptChain(opt_chain_base(&mem_expr))
			}

			// foo == null ? undefined : foo.bar()
			Expr::Cond(CondExpr {
				test: box Expr::Bin(BinExpr {
					op: op!("=="),
					left: box Expr::Ident(test_ident),
					right: box Expr::Lit(Lit::Null(..)),
					..
				}),
				cons: ref undef,
				alt: box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Member(mem_expr)),
					args,
					..
				}),
				..
			}) if let Some(base_ident) = base_obj(mem_expr).as_ident()
				&& test_ident.to_id() == base_ident.to_id()
				&& is_undefined(undef) =>
			{
				*expr = Expr::OptChain(OptChainExpr {
					base: Box::new(OptChainBase::Call(OptCall {
						callee: Box::new(Expr::OptChain(opt_chain_base(&mem_expr))),
						args: args.clone(),
						span: DUMMY_SP,
						type_args: None,
					})),
					optional: false,
					span: DUMMY_SP,
				})
			}

			_ => {}
		}
	}

	/// - `arguments.length > INDEX && arguments[INDEX] !== undefined ? arguments[INDEX] : DEFAULT_VAL` ➞ `arg = DEFAULT_VAL`
	/// - `arguments.length > INDEX ? arguments[INDEX] : undefined` ➞ `arg`
	/// - `!(arguments.length > INDEX) || arguments[INDEX] === undefined || arguments[INDEX]` ➞ `arg = true`
	/// - `arguments.length > INDEX && arguments[INDEX] !== undefined && arguments[INDEX]` ➞ `arg = false`
	pub fn default_params(&mut self, func: &mut Function) {
		match func {
			Function {
				params,
				body: Some(BlockStmt { stmts, .. }),
				decorators,
				is_async,
				is_generator,
				return_type,
				type_params,
				..
			} => {
				let mut new_params = params.clone();
				let mut new_decls = Vec::new();

				let (kind, i) = match &stmts[..] {
					// the first stmt in a func is often just empty var decls, which can be ignored
					[Stmt::Decl(Decl::Var(box VarDecl {
						kind: VarDeclKind::Var,
						decls: empty_decls,
						..
					})), Stmt::Decl(Decl::Var(box VarDecl { kind, decls, .. })), ..]
						if are_empty_decls(empty_decls) =>
					{
						manage_default_params(decls, &mut new_params, &mut new_decls);
						(Some(kind), 1)
					}

					[Stmt::Decl(Decl::Var(box VarDecl { kind, decls, .. })), ..] => {
						manage_default_params(decls, &mut new_params, &mut new_decls);
						(Some(kind), 0)
					}

					_ => (None, 0),
				};

				if let Some(kind) = kind {
					*func = Function {
						params: new_params,
						body: Some(BlockStmt {
							stmts: if !new_decls.is_empty() {
								stmts[i] = Stmt::Decl(Decl::Var(Box::new(VarDecl {
									kind: *kind,
									decls: new_decls.clone(),
									declare: false,
									span: DUMMY_SP,
								})));
								stmts.clone()
							} else {
								stmts.remove(i);
								stmts.clone()
							},
							span: DUMMY_SP,
						}),
						decorators: decorators.clone(),
						is_async: *is_async,
						is_generator: *is_generator,
						return_type: return_type.clone(),
						type_params: type_params.clone(),
						span: DUMMY_SP,
					};
				}
			}

			_ => {}
		}
	}

	/// - "".concat(var1).concat(var2) ➞ `${var1}${var2}`
	/// - "base".concat(var1).concat(var2) ➞ `base${var1}${var2}`
	/// - "base".concat(var1, "str1").concat(var2) ➞ `base${var1}str1${var2}`
	/// - "base".concat(var1, "str1").concat(var2, "str2") ➞ `base${var1}str1${var2}str2`
	pub fn template_string(&mut self, expr: &mut Expr) {
		if is_template(&expr) {
			let mut quasis = VecDeque::new();
			let mut exprs = VecDeque::new();

			convert_to_template_parts(&expr, &mut quasis, &mut exprs);

			if quasis.len() == exprs.len() {
				quasis.push_back(atom_to_tpl_elem(Atom::from("")))
			}

			if quasis.len() != exprs.len() + 1 {
				panic!("invalid template elements:\n{:#?}\n{:#?}", quasis, exprs)
			}

			*expr = Expr::Tpl(Tpl {
				quasis: quasis.into(),
				exprs: exprs.into(),
				span: DUMMY_SP,
			});
		}
	}
}

fn is_template(expr: &Expr) -> bool {
	match expr {
		Expr::Call(CallExpr {
			callee: Callee::Expr(box Expr::Member(MemberExpr {
				obj: box Expr::Lit(Lit::Str(..)),
				prop: MemberProp::Ident(concat_ident),
				..
			})),
			args,
			..
		}) if ident_eq!(concat_ident, "concat") => is_template_args(args),

		Expr::Call(CallExpr {
			callee: Callee::Expr(box Expr::Member(MemberExpr {
				obj: box inner @ Expr::Call(..),
				prop: MemberProp::Ident(concat_ident),
				..
			})),
			args,
			..
		}) if ident_eq!(concat_ident, "concat") => is_template_args(args) && is_template(inner),

		_ => false,
	}
}

fn is_template_args(args: &Vec<ExprOrSpread>) -> bool {
	// there should only ever be 2 args if generated by swc, but support more if alternate b/c why not
	let mut should_be_quasi = false;
	for arg in args {
		if should_be_quasi {
			if !matches!(arg, ExprOrSpread { spread: None, expr: box Expr::Lit(Lit::Str(..)) }) {
				return false;
			}
		} else {
			if !matches!(arg, ExprOrSpread { spread: None, .. }) {
				return false;
			}
		}
		should_be_quasi = !should_be_quasi;
	}
	true
}

fn convert_to_template_parts(expr: &Expr, mut quasis: &mut VecDeque<TplElement>, mut exprs: &mut VecDeque<Box<Expr>>) {
	match expr {
		Expr::Call(CallExpr {
			callee: Callee::Expr(box Expr::Member(MemberExpr {
				obj: box Expr::Lit(Lit::Str(Str { value: str, .. })),
				prop: MemberProp::Ident(..), // already checked to be "concat"
				..
			})),
			args,
			..
		}) => {
			template_parts_from_call_args(&args, &mut quasis, &mut exprs);
			quasis.push_front(atom_to_tpl_elem(str.to_owned()));
		}

		Expr::Call(CallExpr {
			callee: Callee::Expr(box Expr::Member(MemberExpr {
				obj: box inner @ Expr::Call(..),
				prop: MemberProp::Ident(..), // already checked to be "concat"
				..
			})),
			args,
			..
		}) => {
			template_parts_from_call_args(&args, &mut quasis, &mut exprs);
			convert_to_template_parts(&inner, &mut quasis, &mut exprs)
		}

		_ => unreachable!(), // is_template should prevent this
	}
}

fn template_parts_from_call_args(args: &Vec<ExprOrSpread>, quasis: &mut VecDeque<TplElement>, exprs: &mut VecDeque<Box<Expr>>) {
	let mut should_be_quasi = false;

	let mut temp_quasis = VecDeque::new();
	let mut temp_exprs = VecDeque::new();

	for arg in args {
		match arg {
			ExprOrSpread {
				spread: None,
				expr: box Expr::Lit(Lit::Str(Str { value: str, .. })),
			} if should_be_quasi => temp_quasis.push_front(atom_to_tpl_elem(str.to_owned())),

			ExprOrSpread { spread: None, expr } if !should_be_quasi => temp_exprs.push_front(expr.clone()),

			_ => unreachable!("{:#?}", arg),
		}

		should_be_quasi = !should_be_quasi;
	}

	if !args.is_empty() && should_be_quasi {
		temp_quasis.push_front(atom_to_tpl_elem(Atom::from("")))
	}

	for quasi in temp_quasis {
		quasis.push_front(quasi.to_owned())
	}
	for expr in temp_exprs {
		exprs.push_front(expr.to_owned())
	}
}

fn atom_to_tpl_elem(atom: Atom) -> TplElement {
	TplElement {
		cooked: None,
		raw: atom.replace("`", "\\`").into(), // escape `
		tail: false,
		span: DUMMY_SP,
	}
}

fn are_empty_decls(decls: &Vec<VarDeclarator>) -> bool {
	for decl in decls {
		if let Some(_) = &decl.init {
			return false;
		}
	}

	return true;
}

#[inline]
/// `arguments.length`
fn is_arguments_length(expr: &Box<Expr>) -> bool {
	match expr {
		box Expr::Member(MemberExpr {
			obj: box Expr::Ident(arguments),
			prop: MemberProp::Ident(length),
			..
		}) if ident_eq!(arguments, "arguments") && ident_eq!(length, "length") => true,
		_ => false,
	}
}

#[inline]
/// `arguments.length op INDEX`
fn is_arg_len_op_i(expr: &Box<Expr>, g_op: BinaryOp) -> Option<&f64> {
	match expr {
		box Expr::Bin(BinExpr {
			op,
			ref left,
			right: box Expr::Lit(Lit::Num(Number { value: ref num, .. })),
			..
		}) if *op == g_op && is_arguments_length(&left) => Some(num),
		_ => None,
	}
}

#[inline]
/// `arguments[INDEX]`
fn is_args_i(expr: &Box<Expr>, i: &f64) -> bool {
	match expr {
		box Expr::Member(MemberExpr {
			obj: box Expr::Ident(arguments),
			prop: MemberProp::Computed(ComputedPropName {
				expr: box Expr::Lit(Lit::Num(Number { value: idex_num, .. })),
				..
			}),
			..
		}) if ident_eq!(arguments, "arguments") && idex_num == i => true,
		_ => false,
	}
}

/// `arguments[INDEX] op undefined`
fn is_arg_i_op_undef(expr: &Box<Expr>, i: &f64, g_op: BinaryOp) -> bool {
	match expr {
		box Expr::Bin(BinExpr {
			op,
			ref left,
			right: box Expr::Ident(undefined),
			..
		}) if *op == g_op && is_args_i(left, i) && ident_eq!(undefined, "undefined") => true,
		_ => false,
	}
}

fn manage_default_params(decls: &Vec<VarDeclarator>, new_params: &mut Vec<Param>, new_decls: &mut Vec<VarDeclarator>) {
	for decl in decls {
		match decl {
			// arguments.length > INDEX && arguments[INDEX] !== undefined ? arguments[INDEX] : DEFAULT_VAL;
			VarDeclarator {
				name: name_pat,
				init: Some(box Expr::Cond(CondExpr {
					test: box Expr::Bin(BinExpr {
						op: op!("&&"),
						left: arg_len_gt_i,
						right: arg_i_ne_undef,
						..
					}),
					cons: res_args_i,
					alt: default_value,
					..
				})),
				..
			} if let Some(i) = is_arg_len_op_i(arg_len_gt_i, op!(">"))
				&& is_arg_i_op_undef(arg_i_ne_undef, i, op!("!=="))
				&& is_args_i(res_args_i, i)
				&& new_params.len() as f64 == *i =>
			{
				new_params.push(Param {
					pat: Pat::Assign(AssignPat {
						left: Box::new(name_pat.clone()),
						right: default_value.clone(),
						span: DUMMY_SP,
					}),
					decorators: vec![],
					span: DUMMY_SP,
				})
			}

			// arguments.length > INDEX ? arguments[INDEX] : undefined
			VarDeclarator {
				name: name_pat,
				init: Some(box Expr::Cond(CondExpr {
					test: arg_len_gt_i,
					cons: res_args_i,
					alt: box Expr::Ident(undefined_alt_ident),
					..
				})),
				..
			} if let Some(i) = is_arg_len_op_i(arg_len_gt_i, op!(">"))
				&& is_args_i(res_args_i, i)
				&& ident_eq!(undefined_alt_ident, "undefined")
				&& new_params.len() as f64 == *i =>
			{
				new_params.push(Param {
					pat: name_pat.clone(),
					decorators: vec![],
					span: DUMMY_SP,
				})
			}

			// !(arguments.length > INDEX) || arguments[INDEX] === undefined || arguments[INDEX]
			VarDeclarator {
				name: name_pat,
				init: Some(box Expr::Bin(BinExpr {
					op: op!("||"),
					left: box Expr::Bin(BinExpr {
						op: op!("||"),
						left: box Expr::Unary(UnaryExpr {
							op: op!("!"),
							arg: opt_parens!(arg_len_gt_i),
							..
						}),
						right: arg_i_eq_undef,
						..
					}),
					right: res_args_i,
					..
				})),
				..
			} if let Some(i) = is_arg_len_op_i(arg_len_gt_i, op!(">"))
				&& is_arg_i_op_undef(arg_i_eq_undef, i, op!("==="))
				&& is_args_i(res_args_i, i)
				&& new_params.len() as f64 == *i =>
			{
				new_params.push(Param {
					pat: Pat::Assign(AssignPat {
						left: Box::new(name_pat.clone()),
						right: Box::new(Expr::Lit(Lit::Bool(Bool { value: true, span: DUMMY_SP }))),
						span: DUMMY_SP,
					}),
					decorators: vec![],
					span: DUMMY_SP,
				})
			}

			// arguments.length > INDEX && arguments[INDEX] !== undefined && arguments[INDEX]
			VarDeclarator {
				name: name_pat,
				init: Some(box Expr::Bin(BinExpr {
					op: op!("&&"),
					left: box Expr::Bin(BinExpr {
						op: op!("&&"),
						left: arg_len_gt_i,
						right: arg_i_ne_undef,
						..
					}),
					right: res_args_i,
					..
				})),
				..
			} if let Some(i) = is_arg_len_op_i(arg_len_gt_i, op!(">"))
				&& is_arg_i_op_undef(arg_i_ne_undef, i, op!("!=="))
				&& is_args_i(res_args_i, i)
				&& new_params.len() as f64 == *i =>
			{
				new_params.push(Param {
					pat: Pat::Assign(AssignPat {
						left: Box::new(name_pat.clone()),
						right: Box::new(Expr::Lit(Lit::Bool(Bool { value: false, span: DUMMY_SP }))),
						span: DUMMY_SP,
					}),
					decorators: vec![],
					span: DUMMY_SP,
				})
			}

			_ => new_decls.push(decl.clone()),
		}
	}
}

transform_test!(
	obj_method,
	r#"({
		func: function () {}
	})"#,
	r#"({
		func() {}
	})"#
);

module_test!(
	default_params,
	r#"function func(param1) {
		let param2 = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : {}, 
			param3 = arguments.length > 2 ? arguments[2] : undefined,
			param4 = !(arguments.length > 3) || void 0 === arguments[3] || arguments[3],
			param5 = arguments.length > 4 && void 0 !== arguments[4] && arguments[4];
	}"#,
	r#"function func(param1, param2 = {}, param3, param4 = true, param5 = false) {}"#
);

module_test!(
	template_string,
	r#"
	let a, b, c, d, e, f;
	"".concat();
	"".concat(a);
	"hello ".concat(a, ". Nice to meet you.");
	"There are ".concat(b.toLocalString(), " people");
	"There are ".concat(13, " people");
	"There are ".concat(13, " people, and ").concat(12, " animals");
	"".concat(E ? I : "", "/login").concat(o).concat(e);

	"#,
	r#"
	let a, b, c, d, e, f;
	``;
	`${a}`;
	`hello ${a}. Nice to meet you.`;
	`There are ${b.toLocalString()} people`;
	`There are ${13} people`;
	`There are ${13} people, and ${12} animals`;
	`${E ? I : ""}/login${o}${e}`;
	"#
);

module_test!(
	template_string_escape,
	r#"
	"`".concat(a);
	"#,
	r#"
	`\`${a}`;
	"#
);

module_test!(
	template_string_multi_concat_args,
	r#"
	"".concat(1, "1", 2, "2", 3);
	"".concat(1, "1", 2, "2", 3).concat(4);
	"".concat(1, "1", 2, "2", 3).concat(4).concat(5, "5");
	"#,
	r#"
	`${1}1${2}2${3}`;
	`${1}1${2}2${3}${4}`;
	`${1}1${2}2${3}${4}${5}5`;
	"#
);
