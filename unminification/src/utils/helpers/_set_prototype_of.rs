use crate::{add_to_rename_self, ident_eq, module_test, opt_parens, utils::is_obj_set_proto, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

const FN_NAME: &str = "_setPrototypeOf";
const PARAM_0: &str = "obj";
const PARAM_1: &str = "proto";
const INNER_PARAM_0: &str = "obj";
const INNER_PARAM_1: &str = "proto";

// function _setPrototypeOf(obj, proto) {
// 	_setPrototypeOf = Object.setPrototypeOf || function(obj, proto) {
// 		obj.__proto__ = proto;
// 		return obj;
// 	};
// 	return _setPrototypeOf(obj, proto);
// }

impl TransformWebpackVisitor {
	pub fn _set_prototype_of(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(obj_param), .. }, Param { pat: Pat::Ident(proto_param), .. }] => match &mut stmts[..] {
					[Stmt::Expr(ExprStmt {
						expr: box Expr::Assign(AssignExpr {
							op: op!("="),
							left: AssignTarget::Simple(SimpleAssignTarget::Ident(assign_ident)),
							right: box Expr::Bin(BinExpr {
								op: op!("||"),
								left: assign_right_left,
								right: box Expr::Fn(FnExpr {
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
					})]
						if is_obj_set_proto(&assign_right_left) && ident_eq!(assign_ident, fn_name) && ident_eq!(callee_ident, fn_name) =>
					{
						match &mut call_args[..] {
							[ExprOrSpread {
								expr: box Expr::Ident(ret_obj_param),
								spread: Option::None,
							}, ExprOrSpread {
								expr: box Expr::Ident(ret_proto_param),
								spread: Option::None,
							}] if ident_eq!(ret_obj_param, obj_param) && ident_eq!(ret_proto_param, proto_param) => match &mut inner_params[..] {
								[Param { pat: Pat::Ident(inner_obj), .. }, Param { pat: Pat::Ident(inner_proto), .. }] => match &mut inner_body[..] {
									[Stmt::Expr(ExprStmt {
										expr: opt_parens!(
											box Expr::Assign(AssignExpr {
												op: op!("="),
												left: AssignTarget::Simple(SimpleAssignTarget::Member(MemberExpr {
													obj: box Expr::Ident(obj),
													prop: MemberProp::Ident(obj_prop_proto),
													..
												})),
												right: box Expr::Ident(proto_assign),
												..
											})
										),
										..
									}), Stmt::Return(ReturnStmt {
										arg: Option::Some(box Expr::Ident(inner_ret)),
										..
									})]
										if ident_eq!(obj, inner_obj) && ident_eq!(obj_prop_proto, "__proto__") && ident_eq!(proto_assign, inner_proto) && ident_eq!(inner_ret, inner_obj) =>
									{
										add_to_rename_self!(self, "_setPrototypeOf", fn_name, FN_NAME, true);
										add_to_rename_self!(self, "_setPrototypeOf-param0", obj_param, PARAM_0, true);
										add_to_rename_self!(self, "_setPrototypeOf-param1", proto_param, PARAM_1, true);
										add_to_rename_self!(self, "_setPrototypeOf-inner-param0", inner_obj, INNER_PARAM_0, true);
										add_to_rename_self!(self, "_setPrototypeOf-inner-param1", inner_proto, INNER_PARAM_1, true);
										return true;
									}
									_ => false,
								},
								_ => false,
							},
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
	_set_prototype_of,
	r#"function t(e, n) {
		t = Object.setPrototypeOf || function(e, t) {
			e.__proto__ = t;
			return e;
		};
		return t(e, n);
	}"#,
	r#"function _setPrototypeOf(obj, proto) {
		_setPrototypeOf = Object.setPrototypeOf || function(obj, proto) {
			obj.__proto__ = proto;
			return obj;
		};
		return _setPrototypeOf(obj, proto);
	}"#
);

module_test!(
	_set_prototype_of_orig,
	r#"function u(e, t) {
		return (u =
			Object.setPrototypeOf ||
			function (e, t) {
				return (e.__proto__ = t), e;
			})(e, t);
	}"#,
	r#"function _setPrototypeOf(obj, proto) {
		_setPrototypeOf = Object.setPrototypeOf || function(obj, proto) {
			obj.__proto__ = proto;
			return obj;
		};
		return _setPrototypeOf(obj, proto);
	}"#
);
