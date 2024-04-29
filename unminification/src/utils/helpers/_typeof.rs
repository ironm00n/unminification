use crate::{add_to_rename_self, ident_eq, module_test, word_eq, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

const FN_NAME: &str = "_typeof";
const PARAM_0: &str = "obj";

// var _typeof = function (obj) {
// 	return obj && typeof Symbol != "undefined" && obj.constructor === Symbol ? "symbol" : typeof obj;
// };

impl TransformWebpackVisitor {
	pub fn _typeof(&mut self, e: &mut VarDeclarator) -> bool {
		match e {
			VarDeclarator {
				name: Pat::Ident(fn_name),
				init: Option::Some(box Expr::Fn(FnExpr {
					function: box Function {
						params,
						body: Option::Some(BlockStmt { stmts, .. }),
						..
					},
					..
				})),
				..
			} => match &mut params[..] {
				[Param { pat: Pat::Ident(obj_param), .. }] => match &mut stmts[..] {
					[Stmt::Return(ReturnStmt {
						arg: Option::Some(box Expr::Cond(CondExpr {
							test: box Expr::Bin(BinExpr {
								op: op!("&&"),
								left: box Expr::Bin(BinExpr {
									op: op!("&&"),
									left: box Expr::Ident(test_left_left), // obj
									right: box Expr::Bin(BinExpr {
										op: op!("!="),
										left: box Expr::Unary(UnaryExpr {
											op: op!("typeof"),
											arg: box Expr::Ident(symbol_ident_test_left), // Symbol
											..
										}),
										right: box Expr::Lit(Lit::Str(Str { value: test_right_left, .. })), // "undefined"
										..
									}),
									..
								}),
								right: box Expr::Bin(BinExpr {
									op: op!("==="),
									left: box Expr::Member(MemberExpr {
										obj: box Expr::Ident(test_right_obj),       // obj
										prop: MemberProp::Ident(constructor_ident), // constructor
										..
									}),
									right: box Expr::Ident(symbol_ident_test_right), // Symbol
									..
								}),
								..
							}),
							cons: box Expr::Lit(Lit::Str(Str { value: cons_val, .. })), // "symbol"
							alt: box Expr::Unary(UnaryExpr {
								op: op!("typeof"),
								arg: box Expr::Ident(alt_arg), // obj
								..
							}),
							..
						})),
						..
					})]
						if ident_eq!(symbol_ident_test_left, "Symbol") && ident_eq!(constructor_ident, "constructor") && ident_eq!(symbol_ident_test_right, "Symbol") && ident_eq!(test_left_left, obj_param) && word_eq!(test_right_left, "undefined") && ident_eq!(test_right_obj, obj_param) && word_eq!(cons_val, "symbol") && ident_eq!(alt_arg, obj_param) =>
					{
						add_to_rename_self!(self, "_typeof", fn_name, FN_NAME, true);
						add_to_rename_self!(self, "_typeof-param0", obj_param, PARAM_0, true);
						return true;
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
	_typeof,
	r#"var c = function(e) {
		return e && "undefined" != typeof Symbol && e.constructor === Symbol ? "symbol" : typeof e;
	};"#,
	r#"var _typeof = function(obj) {
		return obj && typeof Symbol != "undefined" && obj.constructor === Symbol ? "symbol" : typeof obj;
	};"#
);
