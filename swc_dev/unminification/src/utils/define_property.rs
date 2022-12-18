use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
};

use crate::{add_to_rename_self, opt_paren, TransformWebpackVisitor};

const FN_NAME: &str = "_defineProperty";
const PARAM_0: &str = "obj";
const PARAM_1: &str = "key";
const PARAM_2: &str = "value";

// function _defineProperty(obj, key, value) {
// 	key in obj ? Object.defineProperty(obj, key, {
// 		value: value,
// 		enumerable: true,
// 		configurable: true,
// 		writable: true
// 	}) : obj[key] = value;
// 	return obj;
// }

impl TransformWebpackVisitor<'_, '_> {
	pub fn define_property(&mut self, e: &mut FnDecl) -> bool {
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
					[Stmt::Expr(ExprStmt {
						expr: box Expr::Cond(CondExpr {
							test: box Expr::Bin(BinExpr {
								op: op!("in"),
								left: box Expr::Ident(test_left),
								right: box Expr::Ident(test_right),
								..
							}),
							cons: box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Member(MemberExpr {
									obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),
									prop: MemberProp::Ident(define_prop),
									..
								})),
								args: def_prop_args,
								..
							}),
							alt: opt_paren!(box Expr::Assign(AssignExpr {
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
							})),
							..
						}),
						..
					}), Stmt::Return(ReturnStmt {
						arg: Option::Some(box Expr::Ident(ret)),
						..
					})] if test_left.to_id() == key_param.to_id() && test_right.to_id() == obj_param.to_id() && define_prop.sym.to_string() == "defineProperty" && alt_obj.to_id() == obj_param.to_id() && alt_comp_prop.to_id() == key_param.to_id() && alt_right.to_id() == value_param.to_id() && ret.to_id() == obj_param.to_id() => match &mut def_prop_args[..] {
						[ExprOrSpread { expr: box Expr::Ident(def_obj), .. }, ExprOrSpread { expr: box Expr::Ident(def_key), .. }, ExprOrSpread {
							expr: box Expr::Object(ObjectLit { props: def_obj_props, .. }),
							..
						}] if def_obj.to_id() == obj_param.to_id() && def_key.to_id() == key_param.to_id() => match &mut def_obj_props[..] {
							[PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(Ident { sym: value_key, .. }),
								value: box Expr::Ident(value_val),
								..
							})), PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(Ident { sym: enumerable_key, .. }),
								value: box Expr::Lit(Lit::Bool(Bool { value: true, .. })),
								..
							})), PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(Ident { sym: configurable_key, .. }),
								value: box Expr::Lit(Lit::Bool(Bool { value: true, .. })),
								..
							})), PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(Ident { sym: writable_key, .. }),
								value: box Expr::Lit(Lit::Bool(Bool { value: true, .. })),
								..
							}))] if value_key.to_string() == "value" && enumerable_key.to_string() == "enumerable" && configurable_key.to_string() == "configurable" && writable_key.to_string() == "writable" && value_val.to_id() == value_param.to_id() => {
								add_to_rename_self!(self, "_defineProperty", fn_name, FN_NAME);
								add_to_rename_self!(self, "_defineProperty-param0", obj_param, PARAM_0);
								add_to_rename_self!(self, "_defineProperty-param1", key_param, PARAM_1);
								add_to_rename_self!(self, "_defineProperty-param2", value_param, PARAM_2);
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
