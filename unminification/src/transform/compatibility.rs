use crate::{is_undefined, module_test, opt_parens, transform_test, TransformVisitor};
use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, atoms::js_word},
};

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
	#[allow(illegal_floating_point_literal_pattern)]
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
				cons: box is_undefined!(),
				alt: box Expr::Member(mem_expr),
				..
			}) if let Some(base_ident) = base_obj(mem_expr).as_ident()
				&& test_ident.to_id() == base_ident.to_id() =>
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
				cons: box is_undefined!(),
				alt: box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Member(mem_expr)),
					args,
					..
				}),
				..
			}) if let Some(base_ident) = base_obj(mem_expr).as_ident()
				&& test_ident.to_id() == base_ident.to_id() =>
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
					// the first stmt in a func is often just empty var decls, which can be 
					// ignored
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
}

fn are_empty_decls(decls: &Vec<VarDeclarator>) -> bool {
	for decl in decls {
		if let Some(_) = &decl.init {
			return false;
		}
	}

	return true;
}

fn manage_default_params(decls: &Vec<VarDeclarator>, new_params: &mut Vec<Param>, new_decls: &mut Vec<VarDeclarator>) {
	for decl in decls {
		match decl {
			// arguments.length > INDEX && arguments[INDEX] !== undefined ? arguments[INDEX] : DEFAULT_VAL;
			VarDeclarator {
				name: name_pat,
				init:
					Some(box Expr::Cond(CondExpr {
						test:
							box Expr::Bin(BinExpr {
								op: op!("&&"),
								left: box Expr::Bin(BinExpr {
									op: op!(">"),
									left: box Expr::Member(MemberExpr {
										obj: box Expr::Ident(Ident {
											sym: js_word!("arguments"),
											optional: false,
											..
										}),
										prop: MemberProp::Ident(Ident {
											sym: js_word!("length"),
											optional: false,
											..
										}),
										..
									}),
									right: box Expr::Lit(Lit::Num(Number { value: num_val, .. })),
									..
								}),
								right: box Expr::Bin(BinExpr {
									op: op!("!=="),
									left: box Expr::Member(MemberExpr {
										obj: box Expr::Ident(Ident {
											sym: js_word!("arguments"),
											optional: false,
											..
										}),
										prop: MemberProp::Computed(ComputedPropName {
											expr: box Expr::Lit(Lit::Num(Number { value: index_num_val, .. })),
											..
										}),
										..
									}),
									right: box Expr::Ident(Ident { sym: js_word!("undefined"), .. }),
									..
								}),
								..
							}),
						cons: box Expr::Member(MemberExpr {
							obj: box Expr::Ident(Ident {
								sym: js_word!("arguments"),
								optional: false,
								..
							}),
							prop: MemberProp::Computed(ComputedPropName {
								expr: box Expr::Lit(Lit::Num(Number { value: index_num_val_res, .. })),
								..
							}),
							..
						}),
						alt: default_value,
						..
					})),
				..
			} if num_val == index_num_val && num_val == index_num_val_res && &(new_params.len() as f64) == num_val => new_params.push(Param {
				pat: Pat::Assign(AssignPat {
					left: Box::new(name_pat.clone()),
					right: default_value.clone(),
					span: DUMMY_SP,
				}),
				decorators: vec![],
				span: DUMMY_SP,
			}),

			// arguments.length > INDEX ? arguments[INDEX] : undefined
			VarDeclarator {
				name: name_pat,
				init: Some(box Expr::Cond(CondExpr {
					test: box Expr::Bin(BinExpr {
						op: op!(">"),
						left: box Expr::Member(MemberExpr {
							obj: box Expr::Ident(Ident {
								sym: js_word!("arguments"),
								optional: false,
								..
							}),
							prop: MemberProp::Ident(Ident {
								sym: js_word!("length"),
								optional: false,
								..
							}),
							..
						}),
						right: box Expr::Lit(Lit::Num(Number { value: num_val, .. })),
						..
					}),
					cons: box Expr::Member(MemberExpr {
						obj: box Expr::Ident(Ident {
							sym: js_word!("arguments"),
							optional: false,
							..
						}),
						prop: MemberProp::Computed(ComputedPropName {
							expr: box Expr::Lit(Lit::Num(Number { value: index_num_val_res, .. })),
							..
						}),
						..
					}),
					alt: box Expr::Ident(Ident { sym: js_word!("undefined"), .. }),
					..
				})),
				..
			} if num_val == index_num_val_res && &(new_params.len() as f64) == num_val => new_params.push(Param {
				pat: name_pat.clone(),
				decorators: vec![],
				span: DUMMY_SP,
			}),

			// !(arguments.length > INDEX) || arguments[INDEX] === undefined || arguments[INDEX]
			VarDeclarator {
				name: name_pat,
				init:
					Some(box Expr::Bin(BinExpr {
						op: op!("||"),
						left:
							box Expr::Bin(BinExpr {
								op: op!("||"),
								left: box Expr::Unary(UnaryExpr {
									op: op!("!"),
									arg: opt_parens!(
										box Expr::Bin(BinExpr {
											op: op!(">"),
											left: box Expr::Member(MemberExpr {
												obj: box Expr::Ident(Ident { sym: js_word!("arguments"), .. }),
												prop: MemberProp::Ident(Ident { sym: js_word!("length"), .. }),
												..
											}),
											right: box Expr::Lit(Lit::Num(Number { value: num_val, .. })),
											..
										})
									),
									..
								}),
								right: box Expr::Bin(BinExpr {
									op: op!("==="),
									left: box Expr::Member(MemberExpr {
										obj: box Expr::Ident(Ident {
											sym: js_word!("arguments"),
											optional: false,
											..
										}),
										prop: MemberProp::Computed(ComputedPropName {
											expr: box Expr::Lit(Lit::Num(Number { value: index_num_val, .. })),
											..
										}),
										..
									}),
									right: box Expr::Ident(Ident { sym: js_word!("undefined"), .. }),
									..
								}),
								..
							}),
						right: box Expr::Member(MemberExpr {
							obj: box Expr::Ident(Ident {
								sym: js_word!("arguments"),
								optional: false,
								..
							}),
							prop: MemberProp::Computed(ComputedPropName {
								expr: box Expr::Lit(Lit::Num(Number { value: index_num_val_res, .. })),
								..
							}),
							..
						}),
						..
					})),
				..
			} if num_val == index_num_val && num_val == index_num_val_res && &(new_params.len() as f64) == num_val => new_params.push(Param {
				pat: Pat::Assign(AssignPat {
					left: Box::new(name_pat.clone()),
					right: Box::new(Expr::Lit(Lit::Bool(Bool { value: true, span: DUMMY_SP }))),
					span: DUMMY_SP,
				}),
				decorators: vec![],
				span: DUMMY_SP,
			}),

			// arguments.length > INDEX && arguments[INDEX] !== undefined && arguments[INDEX]
			VarDeclarator {
				name: name_pat,
				init:
					Some(box Expr::Bin(BinExpr {
						op: op!("&&"),
						left: box Expr::Bin(BinExpr {
							op: op!("&&"),
							left: box Expr::Bin(BinExpr {
								op: op!(">"),
								left: box Expr::Member(MemberExpr {
									obj: box Expr::Ident(Ident { sym: js_word!("arguments"), .. }),
									prop: MemberProp::Ident(Ident { sym: js_word!("length"), .. }),
									..
								}),
								right: box Expr::Lit(Lit::Num(Number { value: num_val, .. })),
								..
							}),
							right: box Expr::Bin(BinExpr {
								op: op!("!=="),
								left: box Expr::Member(MemberExpr {
									obj: box Expr::Ident(Ident {
										sym: js_word!("arguments"),
										optional: false,
										..
									}),
									prop: MemberProp::Computed(ComputedPropName {
										expr: box Expr::Lit(Lit::Num(Number { value: index_num_val, .. })),
										..
									}),
									..
								}),
								right: box Expr::Ident(Ident { sym: js_word!("undefined"), .. }),
								..
							}),
							..
						}),
						right: box Expr::Member(MemberExpr {
							obj: box Expr::Ident(Ident {
								sym: js_word!("arguments"),
								optional: false,
								..
							}),
							prop: MemberProp::Computed(ComputedPropName {
								expr: box Expr::Lit(Lit::Num(Number { value: index_num_val_res, .. })),
								..
							}),
							..
						}),
						..
					})),
				..
			} if num_val == index_num_val && num_val == index_num_val_res && &(new_params.len() as f64) == num_val => new_params.push(Param {
				pat: Pat::Assign(AssignPat {
					left: Box::new(name_pat.clone()),
					right: Box::new(Expr::Lit(Lit::Bool(Bool { value: false, span: DUMMY_SP }))),
					span: DUMMY_SP,
				}),
				decorators: vec![],
				span: DUMMY_SP,
			}),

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
