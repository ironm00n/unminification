use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
};

use crate::{add_to_rename_self, TransformWebpackVisitor};

const FN_NAME: &str = "_classCallCheck";
const PARAM_0: &str = "instance";
const PARAM_1: &str = "Constructor";

// function _classCallCheck(instance, Constructor) {
// 	if (!(instance instanceof Constructor)) throw new TypeError("Cannot call a class as a function");
// }

impl TransformWebpackVisitor<'_, '_> {
	pub fn class_call_check(&mut self, e: &mut FnDecl) -> bool {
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
							arg: box Expr::New(NewExpr {
								callee: box Expr::Ident(Ident { sym: js_word!("TypeError"), .. }),
								args: Some(args),
								..
							}),
							..
						}),
						..
					})] if left.to_id() == instance_param.to_id() && right.to_id() == constructor_param.to_id() => match &mut args[..] {
						[ExprOrSpread {
							expr: box Expr::Lit(Lit::Str(Str { value, .. })),
							..
						}] if value.to_string() == "Cannot call a class as a function" => {
							add_to_rename_self!(self, "_getPrototypeOf", fn_name, FN_NAME);
							add_to_rename_self!(self, "_getPrototypeOf-param0", instance_param, PARAM_0);
							add_to_rename_self!(self, "_getPrototypeOf-param1", constructor_param, PARAM_1);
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
