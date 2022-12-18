use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
};

use crate::{add_to_rename_self, TransformWebpackVisitor};

const FN_NAME: &str = "_getPrototypeOf";
const PARAM_0: &str = "obj";
const INNER_PARAM_0: &str = "obj";

// function _getPrototypeOf(obj) {
// 	_getPrototypeOf = Object.setPrototypeOf ? Object.getPrototypeOf : function(obj) {
// 		return obj.__proto__ || Object.getPrototypeOf(obj);
// 	};
// 	return _getPrototypeOf(obj);
// }

impl TransformWebpackVisitor<'_, '_> {
	pub fn get_prototype_of(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(param), .. }] => match &mut stmts[..] {
					[Stmt::Expr(ExprStmt {
						expr: box Expr::Assign(AssignExpr {
							op: op!("="),
							left: PatOrExpr::Pat(box Pat::Ident(assign_ident)),
							right: box Expr::Cond(CondExpr {
								test: box Expr::Member(MemberExpr {
									obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),
									prop: MemberProp::Ident(obj_set_proto),
									..
								}),
								cons: box Expr::Member(MemberExpr {
									obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),
									prop: MemberProp::Ident(obj_get_proto),
									..
								}),
								alt: box Expr::Fn(FnExpr {
									function: box Function {
										params: inner_params,
										body: Option::Some(BlockStmt { stmts: inner_body, .. }),
										..
									},
									..
								}),
								..
							}),
							..
						}),
						..
					}), Stmt::Return(ReturnStmt {
						arg: Option::Some(box Expr::Call(
							CallExpr {
								callee: Callee::Expr(box Expr::Ident(callee_ident)),
								args: call_args,
								..
							},
							..,
						)),
						..
					})] if obj_set_proto.sym.to_string() == "setPrototypeOf" && obj_get_proto.sym.to_string() == "getPrototypeOf" && assign_ident.to_id() == fn_name.to_id() && callee_ident.to_id() == fn_name.to_id() => match &mut call_args[..] {
						[ExprOrSpread { expr: box Expr::Ident(ret_arg), .. }] if ret_arg.to_id() == param.to_id() => match &mut inner_params[..] {
							[Param { pat: Pat::Ident(inner_param), .. }] => match &mut inner_body[..] {
								[Stmt::Return(ReturnStmt {
									arg: Option::Some(box Expr::Bin(BinExpr {
										op: op!("||"),
										left: box Expr::Member(MemberExpr {
											obj: box Expr::Ident(obj),
											prop: MemberProp::Ident(obj_proto),
											..
										}),
										right: box Expr::Call(CallExpr {
											callee: Callee::Expr(box Expr::Member(MemberExpr {
												obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),
												prop: MemberProp::Ident(obj_get_proto),
												..
											})),
											args: inner_ret_args,
											..
										}),
										..
									})),
									..
								})] if obj.to_id() == inner_param.to_id() && obj_proto.sym.to_string() == "__proto__" && obj_get_proto.sym.to_string() == "getPrototypeOf" => match &mut inner_ret_args[..] {
									[ExprOrSpread {
										expr: box Expr::Ident(inner_ret_arg),
										..
									}] if inner_ret_arg.to_id() == inner_param.to_id() => {
										add_to_rename_self!(self, "_getPrototypeOf", fn_name, FN_NAME);
										add_to_rename_self!(self, "_getPrototypeOf-param0", param, PARAM_0);
										add_to_rename_self!(self, "_getPrototypeOf-inner-param0", inner_param, INNER_PARAM_0);
										return true;
									}
									_ => false,
								},
								_ => false,
							},
							_ => false,
						},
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
