use crate::{is_undefined, TransformVisitor};
use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, atoms::js_word},
};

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
				alt: box Expr::Member(MemberExpr {
					obj: box Expr::Ident(mem_ident),
					prop,
					..
				}),
				..
			}) if test_ident.to_id() == mem_ident.to_id() => {
				*expr = Expr::OptChain(OptChainExpr {
					base: Box::new(OptChainBase::Member(MemberExpr {
						obj: Box::new(Expr::Ident(test_ident.clone())),
						prop: prop.clone(),
						span: DUMMY_SP,
					})),
					optional: true,
					span: DUMMY_SP,
				})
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
					callee: Callee::Expr(box Expr::Member(MemberExpr {
						obj: box Expr::Ident(ref mem_ident),
						ref prop,
						..
					})),
					args,
					..
				}),
				..
			}) if test_ident.to_id() == mem_ident.to_id() => {
				*expr = Expr::OptChain(OptChainExpr {
					base: Box::new(OptChainBase::Call(OptCall {
						callee: Box::new(Expr::OptChain(OptChainExpr {
							base: Box::new(OptChainBase::Member(MemberExpr {
								obj: Box::new(Expr::Ident(test_ident.clone())),
								prop: prop.clone(),
								span: DUMMY_SP,
							})),
							optional: true,
							span: DUMMY_SP,
						})),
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
