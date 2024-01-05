use crate::{is_undefined, TransformVisitor};
use swc_core::{common::DUMMY_SP, ecma::ast::*};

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
}
