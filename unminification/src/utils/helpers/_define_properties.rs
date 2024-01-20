use crate::{add_to_rename_self, ident_eq, is_false, is_true, module_test, opt_paren, word_eq, TransformWebpackVisitor};
use swc_core::ecma::{ast::*, atoms::js_word};

const FN_NAME: &str = "_defineProperties";
const PARAM_0: &str = "target";
const PARAM_1: &str = "props";
const FOR_LOOP_INDEX: &str = "index";
const LOCAL_DESCRIPTOR: &str = "descriptor";

// function _defineProperties(target, props) {
// 	for (var index = 0; index < props.length; index++) {
// 		var descriptor = props[index];
// 		descriptor.enumerable = descriptor.enumerable || false;
// 		descriptor.configurable = true;
// 		"value" in descriptor && (descriptor.writable = true);
// 		Object.defineProperty(target, descriptor.key, descriptor);
// 	}
// }

impl TransformWebpackVisitor {
	#[allow(illegal_floating_point_literal_pattern)]
	pub fn _define_properties(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(target_param), .. }, Param { pat: Pat::Ident(props_param), .. }] => match &mut stmts[..] {
					[Stmt::For(ForStmt {
						init: Option::Some(VarDeclOrExpr::VarDecl(box VarDecl { decls: for_decls, .. })),
						test: Option::Some(box Expr::Bin(BinExpr {
							op: op!("<"),
							left: box Expr::Ident(for_test_left),
							right: box Expr::Member(MemberExpr {
								obj: box Expr::Ident(for_test_right_obj),
								prop: MemberProp::Ident(Ident { sym: js_word!("length"), .. }),
								..
							}),
							..
						})),
						update: Option::Some(box Expr::Update(UpdateExpr {
							op: op!("++"),
							prefix: false,
							arg: box Expr::Ident(for_update_arg),
							..
						})),
						body: box Stmt::Block(BlockStmt { stmts, .. }),
						..
					})] => match &mut for_decls[..] {
						[VarDeclarator {
							name: Pat::Ident(index_var),
							init: Option::Some(box Expr::Lit(Lit::Num(Number { value: 0.0, .. }))),
							..
						}] if ident_eq!(for_test_left, index_var) && ident_eq!(for_test_right_obj, props_param) && ident_eq!(for_update_arg, index_var) => {
							let stmts = &mut stmts[..];

							match stmts {
								[Stmt::Decl(Decl::Var(box VarDecl { decls: for_body_decls, .. })), _, _, _, _] => match &mut for_body_decls[..] {
									[VarDeclarator {
										name: Pat::Ident(descriptor_var),
										init: Option::Some(box Expr::Member(MemberExpr {
											obj: box Expr::Ident(descriptor_init_obj),
											prop: MemberProp::Computed(ComputedPropName {
												expr: box Expr::Ident(descriptor_init_prop),
												..
											}),
											..
										})),
										..
									}] if ident_eq!(descriptor_init_obj, props_param) && ident_eq!(descriptor_init_prop, index_var) => match stmts {
										[_, Stmt::Expr(ExprStmt {
											expr: opt_paren!(
												box Expr::Assign(AssignExpr {
													op: op!("="),
													left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
														obj: box Expr::Ident(stmt_1_left_obj),
														prop: MemberProp::Ident(stmt_1_left_prop),
														..
													}))),
													right: box Expr::Bin(BinExpr {
														op: op!("||"),
														left: box Expr::Member(MemberExpr {
															obj: box Expr::Ident(stmt_1_right_left_obj),
															prop: MemberProp::Ident(stmt_1_right_left_prop),
															..
														}),
														right: box is_false!(),
														..
													}),
													..
												})
											),
											..
										}), Stmt::Expr(ExprStmt {
											expr: opt_paren!(
												box Expr::Assign(AssignExpr {
													op: op!("="),
													left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
														obj: box Expr::Ident(stmt_2_left_obj),
														prop: MemberProp::Ident(stmt_2_left_prop),
														..
													}))),
													right: box is_true!(),
													..
												})
											),
											..
										}), Stmt::If(IfStmt {
											test: box Expr::Bin(BinExpr {
												op: op!("in"),
												left: box Expr::Lit(Lit::Str(Str { value: stmt_3_value_lit, .. })),
												right: box Expr::Ident(stmt_3_right),
												..
											}),
											cons: box Stmt::Expr(ExprStmt {
												expr: opt_paren!(
													box Expr::Assign(AssignExpr {
														op: op!("="),
														left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
															obj: box Expr::Ident(stmt_3_right_obj),
															prop: MemberProp::Ident(stmt_3_right_prop),
															..
														}))),
														right: box is_true!(),
														..
													})
												),
												..
											}),
											..
										}), Stmt::Expr(ExprStmt {
											expr: opt_paren!(
												box Expr::Call(CallExpr {
													callee: Callee::Expr(box Expr::Member(MemberExpr {
														obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),
														prop: MemberProp::Ident(stmt_3_call_prop),
														..
													})),
													args,
													..
												})
											),
											..
										})] if ident_eq!(stmt_1_left_obj, descriptor_var) && ident_eq!(stmt_1_left_prop, "enumerable") && ident_eq!(stmt_1_right_left_obj, descriptor_var) && ident_eq!(stmt_1_right_left_prop, "enumerable") && ident_eq!(stmt_2_left_obj, descriptor_var) && ident_eq!(stmt_2_left_prop, "configurable") && word_eq!(stmt_3_value_lit, "value") && ident_eq!(stmt_3_right, descriptor_var) && ident_eq!(stmt_3_right_obj, descriptor_var) && ident_eq!(stmt_3_right_prop, "writable") && ident_eq!(stmt_3_call_prop, "defineProperty") => match &mut args[..] {
											[ExprOrSpread {
												expr: box Expr::Ident(arg_0),
												spread: Option::None,
											}, ExprOrSpread {
												expr: box Expr::Member(MemberExpr {
													obj: box Expr::Ident(arg_1_obj),
													prop: MemberProp::Ident(arg_1_prop),
													..
												}),
												spread: Option::None,
											}, ExprOrSpread {
												expr: box Expr::Ident(arg_3),
												spread: Option::None,
											}] if ident_eq!(arg_0, target_param) && ident_eq!(arg_1_obj, descriptor_var) && ident_eq!(arg_1_prop, "key") && ident_eq!(arg_3, descriptor_var) => {
												add_to_rename_self!(self, "_defineProperties", fn_name, FN_NAME, true);
												add_to_rename_self!(self, "_defineProperties-param0", target_param, PARAM_0, true);
												add_to_rename_self!(self, "_defineProperties-param1", props_param, PARAM_1, true);
												add_to_rename_self!(self, "_defineProperties-var0", index_var, FOR_LOOP_INDEX, true);
												add_to_rename_self!(self, "_defineProperties-var1", descriptor_var, LOCAL_DESCRIPTOR, true);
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
	_define_properties,
	r#"function l(e, t) {
		for (var n = 0; n < t.length; n++) {
			var r = t[n];
			(r.enumerable = r.enumerable || !1),
				(r.configurable = !0),
				"value" in r && (r.writable = !0),
				Object.defineProperty(e, r.key, r);
		}
	}"#,
	r#"function _defineProperties(target, props) {
		for (var index = 0; index < props.length; index++) {
			var descriptor = props[index];
			descriptor.enumerable = descriptor.enumerable || false;
			descriptor.configurable = true;
			if ("value" in descriptor) descriptor.writable = true;
			Object.defineProperty(target, descriptor.key, descriptor);
		}
	}"#
);
