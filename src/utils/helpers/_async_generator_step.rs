use crate::{add_to_rename_self, ident_eq, module_test, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

const FN_NAME: &str = "_asyncGeneratorStep";
const PARAM_0: &str = "gen";
const PARAM_1: &str = "resolve";
const PARAM_2: &str = "reject";
const PARAM_3: &str = "_next";
const PARAM_4: &str = "_throw";
const PARAM_5: &str = "key";
const PARAM_6: &str = "arg";
const LOCAL_0: &str = "info";
const LOCAL_1: &str = "value";
const LOCAL_CATCH: &str = "error";

// function _asyncGeneratorStep(gen, resolve, reject, _next, _throw, key, arg) {
// 	try {
// 		var info = gen[key](arg),
// 			value = info.value;
// 	} catch (error) {
// 		reject(error);
// 		return;
// 	}
// 	if (info.done) resolve(value);
//	else Promise.resolve(value).then(_next, _throw);
// }

impl TransformWebpackVisitor {
	pub fn _async_generator_step(&mut self, e: &mut FnDecl) -> bool {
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
					pat: Pat::Ident(gen_param), // gen
					decorators: _,
					..
				}, Param {
					pat: Pat::Ident(resolve_param), // resolve
					decorators: _,
					..
				}, Param {
					pat: Pat::Ident(reject_param), // reject
					decorators: _,
					..
				}, Param {
					pat: Pat::Ident(_next_param), // _next
					decorators: _,
					..
				}, Param {
					pat: Pat::Ident(_throw_param), // _throw
					decorators: _,
					..
				}, Param {
					pat: Pat::Ident(key_param), // key
					decorators: _,
					..
				}, Param {
					pat: Pat::Ident(arg_param), // arg
					decorators: _,
					..
				}] => match &mut stmts[..] {
					[Stmt::Try(box TryStmt {
						block: BlockStmt { stmts: try_block, .. },
						handler: Option::Some(CatchClause {
							param: Option::Some(Pat::Ident(catch_error_param)),
							body: BlockStmt { stmts: catch_block, .. },
							..
						}),
						finalizer: Option::None,
						..
					}), Stmt::If(IfStmt {
						test: box Expr::Member(MemberExpr {
							obj: box Expr::Ident(stmt1_test_obj),     // info
							prop: MemberProp::Ident(stmt1_test_prop), // done
							..
						}),
						cons: box Stmt::Expr(ExprStmt {
							expr: box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Ident(stmt1_cons_callee)), // resolve
								args: stmt1_cons_args,                                    // (value)
								..
							}),
							..
						}),
						alt: Some(box Stmt::Expr(ExprStmt {
							expr: box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Member(MemberExpr {
									obj: box Expr::Call(CallExpr {
										callee: Callee::Expr(box Expr::Member(MemberExpr {
											obj: box Expr::Ident(stmt1_alt_callee_obj_callee_obj), // Promise
											prop: MemberProp::Ident(stmt1_alt_callee_obj_callee_prop),
											..
										})),
										args: stmt1_alt_callee_obj_args, // (value)
										..
									}),
									prop: MemberProp::Ident(stmt1_alt_callee_prop), // then
									..
								})),
								args: stmt1_alt_args, // (_next, _throw)
								..
							}),
							..
						})),
						..
					})]
						if ident_eq!(stmt1_test_prop, "done") && ident_eq!(stmt1_cons_callee, resolve_param) && ident_eq!(stmt1_alt_callee_obj_callee_obj, "Promise") && ident_eq!(stmt1_alt_callee_obj_callee_prop, "resolve") && ident_eq!(stmt1_alt_callee_prop, "then") =>
					{
						match &mut try_block[..] {
							[Stmt::Decl(Decl::Var(box VarDecl { decls: try_decls, .. }))] => match &mut try_decls[..] {
								[VarDeclarator {
									name: Pat::Ident(BindingIdent { id: local_info, .. }),
									init: Option::Some(box Expr::Call(CallExpr {
										callee: Callee::Expr(box Expr::Member(MemberExpr {
											obj: box Expr::Ident(try_decls_info_obj), // gen
											prop: MemberProp::Computed(ComputedPropName {
												expr: box Expr::Ident(info_init_prop_expr), // key
												..
											}),
											..
										})),
										args: local_call_args, // (arg)
										..
									})),
									..
								}, VarDeclarator {
									name: Pat::Ident(BindingIdent { id: local_value, .. }),
									init: Option::Some(box Expr::Member(MemberExpr {
										obj: box Expr::Ident(local_value_obj),     // info
										prop: MemberProp::Ident(local_value_prop), // value
										..
									})),
									..
								}] if ident_eq!(stmt1_test_obj, local_info) && ident_eq!(try_decls_info_obj, gen_param) && ident_eq!(info_init_prop_expr, key_param) && ident_eq!(local_value_obj, local_info) && ident_eq!(local_value_prop, "value") => match &mut local_call_args[..] {
									[ExprOrSpread {
										expr: box Expr::Ident(try_decls_info_arg),
										spread: Option::None,
									}] if ident_eq!(try_decls_info_arg, arg_param) => match &mut catch_block[..] {
										[Stmt::Expr(ExprStmt {
											expr: box Expr::Call(CallExpr {
												callee: Callee::Expr(box Expr::Ident(catch_stmt_0_callee)), // reject
												args: catch_stmt_0_args,                                    // (error)
												..
											}),
											..
										}), Stmt::Return(ReturnStmt { arg: Option::None, .. })]
											if ident_eq!(catch_stmt_0_callee, reject_param) =>
										{
											match &mut catch_stmt_0_args[..] {
												[ExprOrSpread {
													expr: box Expr::Ident(catch_stmt_0_arg_0), // error
													spread: Option::None,
												}] if ident_eq!(catch_stmt_0_arg_0, catch_error_param) => match &mut stmt1_cons_args[..] {
													[ExprOrSpread {
														expr: box Expr::Ident(stmt1_cons_arg_0), // value
														spread: Option::None,
													}] if ident_eq!(stmt1_cons_arg_0, local_value) => match &mut stmt1_alt_callee_obj_args[..] {
														[ExprOrSpread {
															expr: box Expr::Ident(stmt1_alt_callee_obj_arg0), // value
															spread: Option::None,
														}] if ident_eq!(stmt1_alt_callee_obj_arg0, local_value) => match &mut stmt1_alt_args[..] {
															[ExprOrSpread {
																expr: box Expr::Ident(stmt1_alt_arg0), // _next
																spread: Option::None,
															}, ExprOrSpread {
																expr: box Expr::Ident(stmt1_alt_arg1), // _throw
																spread: Option::None,
															}] if ident_eq!(stmt1_alt_arg0, _next_param) && ident_eq!(stmt1_alt_arg1, _throw_param) => {
																add_to_rename_self!(self, "_classCallCheck", fn_name, FN_NAME, true);
																add_to_rename_self!(self, "_classCallCheck-param0", gen_param, PARAM_0, true);
																add_to_rename_self!(self, "_classCallCheck-param1", resolve_param, PARAM_1, true);
																add_to_rename_self!(self, "_classCallCheck-param2", reject_param, PARAM_2, true);
																add_to_rename_self!(self, "_classCallCheck-param3", _next_param, PARAM_3, true);
																add_to_rename_self!(self, "_classCallCheck-param4", _throw_param, PARAM_4, true);
																add_to_rename_self!(self, "_classCallCheck-param5", key_param, PARAM_5, true);
																add_to_rename_self!(self, "_classCallCheck-param6", arg_param, PARAM_6, true);
																add_to_rename_self!(self, "_classCallCheck-local0", local_info, LOCAL_0, true);
																add_to_rename_self!(self, "_classCallCheck-local1", local_value, LOCAL_1, true);
																add_to_rename_self!(self, "_classCallCheck-loca-_catch", catch_error_param, LOCAL_CATCH, true);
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
					_ => false,
				},
				_ => false,
			},
			_ => false,
		}
	}
}

module_test!(
	_async_generator_step,
	r#"function i(e, t, n, r, o, u, c) {
		try {
			var f = e[u](c), i = f.value;
		} catch (a) {
			n(a);
			return;
		}
		f.done ? t(i) : Promise.resolve(i).then(r, o);
	}"#,
	r#"function _asyncGeneratorStep(gen, resolve, reject, _next, _throw, key, arg) {
		try {
			var info = gen[key](arg),
				value = info.value;
		} catch (error) {
			reject(error);
			return;
		}
		if (info.done) resolve(value);
		else Promise.resolve(value).then(_next, _throw);
	}"#
);
