use crate::{add_to_rename_self, ident_eq, module_test, opt_paren, word_eq, TransformWebpackVisitor};
use swc_core::ecma::{ast::*, atoms::js_word};

const FN_NAME: &str = "_objectSpread";
const PARAM_0: &str = "target";
const FOR_LOOP_INDEX: &str = "index";
const LOCAL_SOURCE: &str = "source";
const LOCAL_OWN_KEYS: &str = "ownKeys";
const CB_0_PARAM_0: &str = "sym";
const CB_1_PARAM_0: &str = "key";

// function _objectSpread(target) {
// 	for (var index = 1; index < arguments.length; index++) {
// 		var source = arguments[index] != null ? arguments[index] : {},
// 			ownKeys = Object.keys(source);
// 		if (typeof Object.getOwnPropertySymbols == "function")
// 			ownKeys = ownKeys.concat(
// 				Object.getOwnPropertySymbols(source).filter(function (sym) {
// 					return Object.getOwnPropertyDescriptor(source, sym).enumerable;
// 				})
// 			);
// 		ownKeys.forEach(function (key) {
// 			_defineProperty(target, key, source[key]);
// 		});
// 	}
// 	return target;
// }

impl TransformWebpackVisitor {
	// this is a mess
	#[allow(illegal_floating_point_literal_pattern)]
	pub fn _object_spread(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(param_target), .. }] => match &mut stmts[..] {
					[Stmt::For(ForStmt {
						init: Option::Some(VarDeclOrExpr::VarDecl(box VarDecl { decls: for_init_decls, .. })), // index
						test: Option::Some(box Expr::Bin(BinExpr {
							op: op!("<"),
							left: box Expr::Ident(for_test_left), // index
							right: box Expr::Member(MemberExpr {
								obj: box Expr::Ident(Ident { sym: js_word!("arguments"), .. }), // arguments
								prop: MemberProp::Ident(Ident { sym: js_word!("length"), .. }), // length
								..
							}),
							..
						})),
						update: Option::Some(box Expr::Update(UpdateExpr {
							op: op!("++"),
							arg: box Expr::Ident(for_update_arg), // index
							..
						})),
						body: box Stmt::Block(BlockStmt { stmts: for_stmts, .. }),
						..
					}), Stmt::Return(ReturnStmt {
						arg: Option::Some(box Expr::Ident(ret_arg)), // target
						..
					})] if ident_eq!(ret_arg, param_target) => match &mut for_init_decls[..] {
						[VarDeclarator {
							name: Pat::Ident(BindingIdent { id: for_index, .. }),
							init: Option::Some(box Expr::Lit(Lit::Num(Number { value: 1.0, .. }))),
							..
						}] if ident_eq!(for_test_left, for_index) && ident_eq!(for_update_arg, for_index) => match &mut for_stmts[..] {
							[Stmt::Decl(Decl::Var(box VarDecl { decls: for_body_decls, .. })), Stmt::If(IfStmt {
								test: box Expr::Bin(BinExpr {
									op: op!("=="),
									left: box Expr::Unary(UnaryExpr {
										op: op!("typeof"),
										arg: box Expr::Member(MemberExpr {
											obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }), // Object
											prop: MemberProp::Ident(stmt_1_left_right_arg_prop),         // getOwnPropertySymbols
											..
										}),
										..
									}),
									right: box Expr::Lit(Lit::Str(Str { value: stmt_1_left_left, .. })), // "function"
									..
								}),
								cons: box Stmt::Expr(ExprStmt {
									expr: opt_paren!(
										box Expr::Assign(AssignExpr {
											op: op!("="),
											left: PatOrExpr::Pat(box Pat::Ident(BindingIdent { id: stmt_1_right_expr_left, .. })), // ownKeys
											right: box Expr::Call(CallExpr {
												callee: Callee::Expr(box Expr::Member(MemberExpr {
													obj: box Expr::Ident(stmt_1_right_expr_right_callee_obj),       // ownKeys
													prop: MemberProp::Ident(Ident { sym: js_word!("concat"), .. }), // concat
													..
												})),
												args: stmt_1_right_expr_args,
												..
											}),
											..
										})
									),
									..
								}),
								..
							}), Stmt::Expr(ExprStmt {
								expr: box Expr::Call(CallExpr {
									callee: Callee::Expr(box Expr::Member(MemberExpr {
										obj: box Expr::Ident(stmt_2_expr_callee_obj),     // ownKeys
										prop: MemberProp::Ident(stmt_2_expr_callee_prop), // forEach
										..
									})),
									args: stmt_2_expr_args,
									..
								}),
								..
							})] if word_eq!(stmt_1_left_left, "function") && ident_eq!(stmt_1_left_right_arg_prop, "getOwnPropertySymbols") && ident_eq!(stmt_2_expr_callee_prop, "forEach") => {
								//--
								return self.obj_spread_cont(
									fn_name,
									param_target,
									for_body_decls,
									stmt_1_right_expr_left,
									stmt_1_right_expr_right_callee_obj,
									stmt_2_expr_callee_obj,
									for_index,
									stmt_1_right_expr_args,
									stmt_2_expr_args,
								);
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

	// makes formatting quicker (reduces nesting)
	#[inline(always)]
	fn obj_spread_cont(&mut self, fn_name: &mut Ident, param_target: &mut BindingIdent, for_body_decls: &mut Vec<VarDeclarator>, stmt_1_right_expr_left: &mut Ident, stmt_1_right_expr_right_callee_obj: &mut Ident, stmt_2_expr_callee_obj: &mut Ident, for_index: &mut Ident, stmt_1_right_expr_args: &mut Vec<ExprOrSpread>, stmt_2_expr_args: &mut Vec<ExprOrSpread>) -> bool {
		match &mut for_body_decls[..] {
			[VarDeclarator {
				name: Pat::Ident(source_var),
				init: Option::Some(box Expr::Cond(CondExpr {
					test: box Expr::Bin(BinExpr {
						op: op!("!="),
						left: box Expr::Member(MemberExpr {
							obj: box Expr::Ident(Ident { sym: js_word!("arguments"), .. }), // arguments
							prop: MemberProp::Computed(ComputedPropName {
								expr: box Expr::Ident(local_var_0_init_test_right), // index
								..
							}),
							..
						}),
						right: box Expr::Lit(Lit::Null(_)),
						..
					}),
					cons: box Expr::Member(MemberExpr {
						obj: box Expr::Ident(Ident { sym: js_word!("arguments"), .. }), // arguments
						prop: MemberProp::Computed(ComputedPropName {
							expr: box Expr::Ident(local_var_0_init_cons), // index
							..
						}),
						..
					}),
					alt: box Expr::Object(ObjectLit { props: local_var_0_init_props, .. }), // {}
					..
				})),
				..
			}, VarDeclarator {
				name: Pat::Ident(own_keys_var),
				init: Option::Some(box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Member(MemberExpr {
						obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }), // Object
						prop: MemberProp::Ident(local_var_0_init_prop),              // keys
						..
					})),
					args: local_var_0_args,
					..
				})),
				..
			}] if ident_eq!(stmt_1_right_expr_left, own_keys_var) && ident_eq!(stmt_1_right_expr_right_callee_obj, own_keys_var) && ident_eq!(stmt_2_expr_callee_obj, own_keys_var) && ident_eq!(local_var_0_init_test_right, for_index) && ident_eq!(local_var_0_init_cons, for_index) && local_var_0_init_props.len() == 0 && ident_eq!(local_var_0_init_prop, "keys") => match &mut local_var_0_args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(local_var_0_arg_0), // source
					spread: Option::None,
				}] if ident_eq!(local_var_0_arg_0, source_var) => match &mut stmt_1_right_expr_args[..] {
					[ExprOrSpread {
						expr: box Expr::Call(CallExpr {
							callee: Callee::Expr(box Expr::Member(MemberExpr {
								obj: box Expr::Call(CallExpr {
									callee: Callee::Expr(box Expr::Member(MemberExpr {
										obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }),              // Object
										prop: MemberProp::Ident(stmt_1_right_expr_args_0_callee_obj_callee_prop), // getOwnPropertySymbols
										..
									})),
									args: stmt_1_right_expr_args_0_callee_obj_args,
									..
								}),
								prop: MemberProp::Ident(Ident { sym: js_word!("filter"), .. }), // filter
								..
							})),
							args: stmt_1_right_expr_args_0_args,
							..
						}),
						spread: Option::None,
					}] if ident_eq!(stmt_1_right_expr_args_0_callee_obj_callee_prop, "getOwnPropertySymbols") => match &mut stmt_1_right_expr_args_0_callee_obj_args[..] {
						[ExprOrSpread {
							expr: box Expr::Ident(stmt_1_right_expr_args_0_callee_obj_args_0), // source
							spread: Option::None,
						}] if ident_eq!(stmt_1_right_expr_args_0_callee_obj_args_0, source_var) => match &mut stmt_1_right_expr_args_0_args[..] {
							[ExprOrSpread {
								expr: opt_paren!(
									box Expr::Fn(FnExpr {
										ident: Option::None,
										function: box Function {
											params: cb_0_params,
											body: Option::Some(BlockStmt { stmts: cb_0_stmts, .. }),
											..
										},
									})
								),
								spread: Option::None,
							}] => match &mut cb_0_params[..] {
								[Param { pat: Pat::Ident(cb_0_param_sym), .. }] => match &mut cb_0_stmts[..] {
									[Stmt::Return(ReturnStmt {
										arg: Option::Some(box Expr::Member(MemberExpr {
											obj: box Expr::Call(CallExpr {
												callee: Callee::Expr(box Expr::Member(MemberExpr {
													obj: box Expr::Ident(Ident { sym: js_word!("Object"), .. }), // Object
													prop: MemberProp::Ident(cb_0_stmt_0_arg_obj_callee_prop),    // getOwnPropertyDescriptor
													..
												})),
												args: cb_0_stmt_0_arg_obj_args,
												..
											}),
											prop: MemberProp::Ident(cb_0_stmt_0_arg_prop), // enumerable
											..
										})),
										..
									})] if ident_eq!(cb_0_stmt_0_arg_obj_callee_prop, "getOwnPropertyDescriptor") && ident_eq!(cb_0_stmt_0_arg_prop, "enumerable") => {
										// --
										return self.obj_spread_cont2(fn_name, param_target, for_index, source_var, own_keys_var, cb_0_param_sym, cb_0_stmt_0_arg_obj_args, stmt_2_expr_args);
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

	// makes formatting quicker (reduces nesting)
	#[inline(always)]
	fn obj_spread_cont2(&mut self, fn_name: &mut Ident, param_target: &mut BindingIdent, for_index: &mut Ident, source_var: &mut BindingIdent, own_keys_var: &mut BindingIdent, cb_0_param_sym: &mut BindingIdent, cb_0_stmt_0_arg_obj_args: &mut Vec<ExprOrSpread>, stmt_2_expr_args: &mut Vec<ExprOrSpread>) -> bool {
		match &mut cb_0_stmt_0_arg_obj_args[..] {
			[ExprOrSpread {
				expr: box Expr::Ident(cb_0_stmt_0_arg_obj_args_0), // source
				spread: Option::None,
			}, ExprOrSpread {
				expr: box Expr::Ident(cb_0_stmt_0_arg_obj_args_1), // sym
				spread: Option::None,
			}] if ident_eq!(cb_0_stmt_0_arg_obj_args_0, source_var) && ident_eq!(cb_0_stmt_0_arg_obj_args_1, cb_0_param_sym) => {
				match &mut stmt_2_expr_args[..] {
					[ExprOrSpread {
						expr: opt_paren!(
							box Expr::Fn(FnExpr {
								ident: Option::None,
								function: box Function {
									params: cb_1_params,
									body: Option::Some(BlockStmt { stmts: cb_1_stmts, .. }),
									..
								},
							})
						),
						spread: Option::None,
					}] => match &mut cb_1_params[..] {
						[Param { pat: Pat::Ident(cb_1_param_key), .. }] => match &mut cb_1_stmts[..] {
							// todo
							[Stmt::Expr(ExprStmt {
								expr: box Expr::Call(CallExpr {
									callee: Callee::Expr(box Expr::Ident(_)), // _defineProperty -> not checked
									args: cb_1_stmt_0_expr_args,
									..
								}),
								..
							})] => match &mut cb_1_stmt_0_expr_args[..] {
								[ExprOrSpread {
									expr: box Expr::Ident(cb_1_stmt_0_expr_arg_0),
									spread: Option::None,
								}, ExprOrSpread {
									expr: box Expr::Ident(cb_1_stmt_0_expr_arg_1),
									spread: Option::None,
								}, ExprOrSpread {
									expr: box Expr::Member(MemberExpr {
										obj: box Expr::Ident(cb_1_stmt_0_expr_arg_2_obj),
										prop: MemberProp::Computed(ComputedPropName {
											expr: box Expr::Ident(cb_1_stmt_0_expr_arg_2_prop_expr),
											..
										}),
										..
									}),
									spread: Option::None,
								}] if ident_eq!(cb_1_stmt_0_expr_arg_0, param_target) && ident_eq!(cb_1_stmt_0_expr_arg_1, cb_1_param_key) && ident_eq!(cb_1_stmt_0_expr_arg_2_obj, source_var) && ident_eq!(cb_1_stmt_0_expr_arg_2_prop_expr, cb_1_param_key) => {
									add_to_rename_self!(self, "_objectSpread", fn_name, FN_NAME, true);
									add_to_rename_self!(self, "_objectSpread-param0", param_target, PARAM_0, true);
									add_to_rename_self!(self, "_objectSpread-for0", for_index, FOR_LOOP_INDEX, true);
									add_to_rename_self!(self, "_objectSpread-local0", source_var, LOCAL_SOURCE, true);
									add_to_rename_self!(self, "_objectSpread-local1", own_keys_var, LOCAL_OWN_KEYS, true);
									add_to_rename_self!(self, "_objectSpread-cb0-param0", cb_0_param_sym, CB_0_PARAM_0, true);
									add_to_rename_self!(self, "_objectSpread-cb1-param0", cb_1_param_key, CB_1_PARAM_0, true);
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
		}
	}
}

module_test!(
	_object_spread,
	r#"function f(e) {
		for(var t = 1; t < arguments.length; t++) {
			var n = null != arguments[t] ? arguments[t] : {}, 
				o = Object.keys(n);
			"function" == typeof Object.getOwnPropertySymbols && 
				(o = o.concat(Object.getOwnPropertySymbols(n).filter(function(e) {
					return Object.getOwnPropertyDescriptor(n, e).enumerable;
				})));
			o.forEach(function(t) {
				_defineProperty(e, t, n[t]);
			});
		}
		return e;
	}"#,
	r#"function _objectSpread(target) {
		for(var index = 1; index < arguments.length; index++) {
			var source = arguments[index] != null ? arguments[index] : {}, 
				ownKeys = Object.keys(source);
			if (typeof Object.getOwnPropertySymbols == "function") 
				ownKeys = ownKeys.concat(Object.getOwnPropertySymbols(source).filter(function(sym) {
					return Object.getOwnPropertyDescriptor(source, sym).enumerable;
				}));
			ownKeys.forEach(function(key) {
				_defineProperty(target, key, source[key]);
			});
		}
		return target;
	}"#
);
