use crate::{add_to_rename_self, ident_eq, is_true, module_test, opt_paren, TransformWebpackVisitor};
use swc_core::ecma::{ast::*, atoms::js_word};

const FN_NAME: &str = "_defineProperty";
const PARAM_0: &str = "obj";
const PARAM_1: &str = "key";
const PARAM_2: &str = "value";

// function _defineProperty(obj, key, value) {
// 	if (key in obj)
// 		Object.defineProperty(obj, key, {
// 			value: value,
// 			enumerable: true,
// 			configurable: true,
// 			writable: true
// 		})
//	else obj[key] = value;
// 	return obj;
// }

impl TransformWebpackVisitor {
	#[allow(illegal_floating_point_literal_pattern)]
	pub fn _define_property(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(obj_param), .. }, Param { pat: Pat::Ident(key_param), .. }, Param { pat: Pat::Ident(value_param), .. }] => match &mut stmts[..] {
					[Stmt::If(IfStmt {
						test: box Expr::Bin(BinExpr {
							op: op!("in"),
							left: box Expr::Ident(test_left),
							right: box Expr::Ident(test_right),
							..
						}),
						cons: box Stmt::Expr(ExprStmt {
							expr: box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Member(MemberExpr {
									obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),
									prop: MemberProp::Ident(define_prop),
									..
								})),
								args: def_prop_args,
								..
							}),
							..
						}),
						alt: Some(box Stmt::Expr(ExprStmt {
							expr: opt_paren!(
								box Expr::Assign(AssignExpr {
									op: op!("="),
									left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
										obj: box Expr::Ident(alt_obj),
										prop: MemberProp::Computed(ComputedPropName {
											expr: box Expr::Ident(alt_comp_prop),
											..
										}),
										..
									}))),
									right: box Expr::Ident(alt_right),
									..
								})
							),
							..
						})),
						..
					}), Stmt::Return(ReturnStmt {
						arg: Option::Some(box Expr::Ident(ret)),
						..
					})] if ident_eq!(test_left, key_param) && ident_eq!(test_right, obj_param) && ident_eq!(define_prop, "defineProperty") && ident_eq!(alt_obj, obj_param) && ident_eq!(alt_comp_prop, key_param) && ident_eq!(alt_right, value_param) && ident_eq!(ret, obj_param) => match &mut def_prop_args[..] {
						[ExprOrSpread {
							expr: box Expr::Ident(def_obj),
							spread: Option::None,
						}, ExprOrSpread {
							expr: box Expr::Ident(def_key),
							spread: Option::None,
						}, ExprOrSpread {
							expr: box Expr::Object(ObjectLit { props: def_obj_props, .. }),
							spread: Option::None,
						}] if def_obj.to_id() == obj_param.to_id() && def_key.to_id() == key_param.to_id() => match &mut def_obj_props[..] {
							[PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(value_key),
								value: box Expr::Ident(value_val),
								..
							})), PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(enumerable_key),
								value: box is_true!(),
								..
							})), PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(configurable_key),
								value: box is_true!(),
								..
							})), PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(writable_key),
								value: box is_true!(),
								..
							}))] if ident_eq!(value_key, "value") && ident_eq!(enumerable_key, "enumerable") && ident_eq!(configurable_key, "configurable") && ident_eq!(writable_key, "writable") && ident_eq!(value_val, value_param) => {
								add_to_rename_self!(self, "_defineProperty", fn_name, FN_NAME, true);
								add_to_rename_self!(self, "_defineProperty-param0", obj_param, PARAM_0, true);
								add_to_rename_self!(self, "_defineProperty-param1", key_param, PARAM_1, true);
								add_to_rename_self!(self, "_defineProperty-param2", value_param, PARAM_2, true);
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
		}
	}
}

module_test!(
	_define_property,
	r#"function r(e, t, n) {
		t in e ? Object.defineProperty(e, t, {
			value: n,
			enumerable: true,
			configurable: true,
			writable: true
		}) : e[t] = n;
		return e;
	}"#,
	r#"function _defineProperty(obj, key, value) {
		if (key in obj) Object.defineProperty(obj, key, {
			value: value,
			enumerable: true,
			configurable: true,
			writable: true
		});
		else obj[key] = value;
		return obj;
	}"#
);

module_test!(
	_define_property_ret,
	r#"function d(e, t, n) {
		return (
			t in e
				? Object.defineProperty(e, t, {
						value: n,
						enumerable: true,
						configurable: true,
						writable: true,
					})
				: (e[t] = n),
			e
		);
	}"#,
	r#"function _defineProperty(obj, key, value) {
		if (key in obj) Object.defineProperty(obj, key, {
			value: value,
			enumerable: true,
			configurable: true,
			writable: true
		});
		else obj[key] = value;
		return obj;
	}"#
);
