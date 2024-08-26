use crate::{add_to_rename_self, ident_eq, module_test, new_or_call, word_eq, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

const FN_NAME: &str = "_classCallCheck";
const PARAM_0: &str = "instance";
const PARAM_1: &str = "Constructor";

// function _classCallCheck(instance, Constructor) {
// 	if (!(instance instanceof Constructor)) throw new TypeError("Cannot call a class as a function");
// }

// function _classCallCheck(instance, Constructor) {
// 	if (!(instance instanceof Constructor)) throw TypeError("Cannot call a class as a function");
// }

impl TransformWebpackVisitor {
	pub fn _class_call_check(&mut self, e: &mut FnDecl) -> bool {
		match e {
			FnDecl {
				ident: fn_name,
				function: box Function {
					params,
					body: Option::Some(BlockStmt { stmts, .. }),
					..
				},
				..
			} => match &mut params[..] {
				[Param { pat: Pat::Ident(instance_param), .. }, Param {
					pat: Pat::Ident(constructor_param), ..
				}] => match &mut stmts[..] {
					[Stmt::If(IfStmt {
						test: box Expr::Unary(UnaryExpr {
							op: op!("!"),
							arg: box Expr::Paren(ParenExpr {
								expr: box Expr::Bin(BinExpr {
									op: op!("instanceof"),
									left: box Expr::Ident(left),
									right: box Expr::Ident(right),
									..
								}),
								..
							}),
							..
						}),
						cons: box Stmt::Throw(ThrowStmt {
							arg: box new_or_call!(type_error, args),
							..
						}),
						..
					})]
						if ident_eq!(left, instance_param) && ident_eq!(right, constructor_param) && ident_eq!(type_error, "TypeError") =>
					{
						match &mut args[..] {
							[ExprOrSpread {
								expr: box Expr::Lit(Lit::Str(Str { value, .. })),
								spread: Option::None,
							}] if word_eq!(value, "Cannot call a class as a function") => {
								add_to_rename_self!(self, "_classCallCheck", fn_name, FN_NAME, true);
								add_to_rename_self!(self, "_classCallCheck-param0", instance_param, PARAM_0, true);
								add_to_rename_self!(self, "_classCallCheck-param1", constructor_param, PARAM_1, true);
								return true;
							}
							_ => false,
						}
					}
					_ => false,
				},
				_ => false,
			},
			_ => false,
		}
	}
}

module_test!(
	_class_call_check_new,
	r#"function n(e, t) {
		if (!(e instanceof t)) throw new TypeError("Cannot call a class as a function");
	}"#,
	r#"function _classCallCheck(instance, Constructor) {
		if (!(instance instanceof Constructor)) throw new TypeError("Cannot call a class as a function");
	}"#
);

module_test!(
	_class_call_check_call,
	r#"function n(e, t) {
		if (!(e instanceof t)) throw TypeError("Cannot call a class as a function");
	}"#,
	r#"function _classCallCheck(instance, Constructor) {
		if (!(instance instanceof Constructor)) throw TypeError("Cannot call a class as a function");
	}"#
);
