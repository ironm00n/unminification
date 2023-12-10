use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
};

use crate::{add_to_rename_self, ident_eq, TransformWebpackVisitor};

const FN_NAME: &str = "_classCallCheck";
const PARAM_0: &str = "instance";
const PARAM_1: &str = "Constructor";

// function _createClass(Constructor, protoProps, staticProps) {
// 	if (protoProps) _defineProperties(Constructor.prototype, protoProps);
// 	if (staticProps) _defineProperties(Constructor, staticProps);
// 	return Constructor;
// }

// return function (t, n, i) {
// 	return n && _defineProperties(t.prototype, n), i && _defineProperties(t, i), t;
// };

impl TransformWebpackVisitor<'_, '_> {
	pub fn _create_class(&mut self, e: &mut FnDecl) -> bool {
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
				[Param {
					pat: Pat::Ident(constructor_param), ..
				}, Param {
					pat: Pat::Ident(proto_props_param), ..
				}, Param {
					pat: Pat::Ident(static_props_param), ..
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
							arg: box Expr::New(NewExpr {
								callee: box Expr::Ident(Ident { sym: js_word!("TypeError"), .. }),
								args: Some(args),
								..
							}),
							..
						}),
						..
					})] if ident_eq!(left, instance_param) && ident_eq!(right, constructor_param) => match &mut args[..] {
						[ExprOrSpread {
							expr: box Expr::Lit(Lit::Str(Str { value, .. })),
							spread: Option::None,
						}] if value.to_string() == "Cannot call a class as a function" => {
							add_to_rename_self!(self, "_classCallCheck", fn_name, FN_NAME, true);
							add_to_rename_self!(self, "_classCallCheck-param0", instance_param, PARAM_0, true);
							add_to_rename_self!(self, "_classCallCheck-param1", constructor_param, PARAM_1, true);
							return true;
						}
						_ => false,
					},
					_ => false,
				},
				_ => false,
			},
			_ => false,
		}
	}
}
