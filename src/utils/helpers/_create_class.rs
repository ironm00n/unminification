use crate::{add_to_rename_self, ident_eq, module_test, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

const FN_NAME: &str = "_createClass";
const PARAM_0: &str = "Constructor";
const PARAM_1: &str = "protoProps";
const PARAM_2: &str = "staticProps";

// function _createClass(Constructor, protoProps, staticProps) {
// 	if (protoProps) _defineProperties(Constructor.prototype, protoProps);
// 	if (staticProps) _defineProperties(Constructor, staticProps);
// 	return Constructor;
// }

impl TransformWebpackVisitor {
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
						test: box Expr::Ident(proto_props_test),
						cons: box Stmt::Expr(ExprStmt {
							expr: box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Ident(define_props_1)),
								args: def_props_proto_args,
								..
							}),
							..
						}),
						..
					}), Stmt::If(IfStmt {
						test: box Expr::Ident(static_props_test),
						cons: box Stmt::Expr(ExprStmt {
							expr: box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Ident(define_props_2)),
								args: def_props_proto,
								..
							}),
							..
						}),
						..
					}), Stmt::Return(ReturnStmt {
						arg: Some(box Expr::Ident(constructor_ret)),
						..
					})]
						if ident_eq!(proto_props_test, proto_props_param) && ident_eq!(static_props_test, static_props_param) && ident_eq!(constructor_ret, constructor_param) && ident_eq!(define_props_1, define_props_2) =>
					{
						match &mut def_props_proto_args[..] {
							[ExprOrSpread {
								spread: None,
								expr: box Expr::Member(MemberExpr {
									obj: box Expr::Ident(constructor_obj),
									prop: MemberProp::Ident(prototype_prop),
									..
								}),
							}, ExprOrSpread {
								spread: None,
								expr: box Expr::Ident(proto_props_call0_arg),
							}] if ident_eq!(constructor_obj, constructor_param) && ident_eq!(prototype_prop, "prototype") && ident_eq!(proto_props_call0_arg, proto_props_param) => match &mut def_props_proto[..] {
								[ExprOrSpread {
									spread: None,
									expr: box Expr::Ident(constructor_call1_arg),
								}, ExprOrSpread {
									spread: None,
									expr: box Expr::Ident(static_props_call_1_arg),
								}] if ident_eq!(constructor_call1_arg, constructor_param) && ident_eq!(static_props_call_1_arg, static_props_param) => {
									add_to_rename_self!(self, "_createClass", fn_name, FN_NAME, true);
									add_to_rename_self!(self, "_createClass-param0", constructor_param, PARAM_0, true);
									add_to_rename_self!(self, "_createClass-param1", proto_props_param, PARAM_1, true);
									add_to_rename_self!(self, "_createClass-param2", static_props_param, PARAM_2, true);

									true
								}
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
	_create_class,
	r#"function E(e, t, n) {
		if (t) _defineProperties(e.prototype, t);
		if (n) _defineProperties(e, n);
		return e;
	}"#,
	r#"function _createClass(Constructor, protoProps, staticProps) {
		if (protoProps) _defineProperties(Constructor.prototype, protoProps);
		if (staticProps) _defineProperties(Constructor, staticProps);
		return Constructor;
	}"#
);
module_test!(
	_create_class_orig,
	r#"function A(t, n, i) {
		return n && _defineProperties(t.prototype, n), i && _defineProperties(t, i), t;
	}"#,
	r#"function _createClass(Constructor, protoProps, staticProps) {
		if (protoProps) _defineProperties(Constructor.prototype, protoProps);
		if (staticProps) _defineProperties(Constructor, staticProps);
		return Constructor;
	}"#
);
