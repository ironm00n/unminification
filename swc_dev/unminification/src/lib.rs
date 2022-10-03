// TODO: replace nested if let statements with chained if let statements once they become stable

use std::collections::HashMap;
use swc_core::{
	common::DUMMY_SP,
	ecma::{
		ast::*,
		transforms::base::hygiene::rename,
		transforms::testing::test,
		visit::{as_folder, FoldWith, VisitMut, VisitMutWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

pub struct TransformVisitor;

impl TransformVisitor {
	/// renames the module params to be (module, exports, require)
	fn rename_module_params(&mut self, e: &mut ModuleItem) {
		if let Some(top_stmt) = e.as_mut_stmt() {
			if let Some(top_expr_stmt) = top_stmt.as_mut_expr() {
				if let Some(push_call) = top_expr_stmt.expr.as_mut_call() {
					if let Some(callee) = push_call.callee.as_expr() {
						if let Some(callee_mem) = callee.as_member() {
							if let Some(callee_mem_paren) = callee_mem.obj.as_paren() {
								if let Some(callee_mem_paren_assign) = callee_mem_paren.expr.as_assign() {
									if callee_mem_paren_assign.op == op!("=") {
										if let PatOrExpr::Pat(callee_assign_pat) = &callee_mem_paren_assign.left {
											if let Some(callee_assign_pat_exp) = callee_assign_pat.as_expr() {
												if let Some(callee_assign_pat_exp_mem_exp) = callee_assign_pat_exp.as_member() {
													if callee_assign_pat_exp_mem_exp.obj.is_this() {
														if let Some(webpack_chunk_ident_right) = callee_assign_pat_exp_mem_exp.prop.as_ident() {
															if webpack_chunk_ident_right.sym.to_string() == "webpackChunkdiscord_app" {
																if let Some(callee_assign_right_bin) = callee_mem_paren_assign.right.as_bin() {
																	if callee_assign_right_bin.op == op!("||") {
																		if let Some(callee_mem_paren_assign_right_bin_mem_exp) = callee_assign_right_bin.left.as_member() {
																			if callee_mem_paren_assign_right_bin_mem_exp.obj.is_this() {
																				if let Some(webpack_chunk_ident_left) = callee_mem_paren_assign_right_bin_mem_exp.prop.as_ident() {
																					if webpack_chunk_ident_left.sym.to_string() == "webpackChunkdiscord_app" {
																						if callee_assign_right_bin.right.is_array() {
																							if let Some(callee_push_ident) = callee_mem.prop.as_ident() {
																								if callee_push_ident.sym.to_string() == "push" {
																									let len = push_call.args.len();
																									if len != 1 {
																										println!("Too many arguments, received {} but only expected 1", len);
																										return;
																									}

																									let arg = &mut push_call.args[0];

																									if let Some(arg_arr) = arg.expr.as_mut_array() {
																										let len = arg_arr.elems.len();
																										if len != 2 && len != 3 {
																											println!("Incorrect number of array elements, received {} but expected 2 or 3", len);
																											return;
																										}

																										if let Some(first_elem) = &mut arg_arr.elems[0] {
																											if first_elem.expr.is_array() {
																												if let Some(second_elem) = &mut arg_arr.elems[1] {
																													if let Some(obj) = second_elem.expr.as_mut_object() {
																														for prop in &mut obj.props {
																															if let Some(kv_prop) = prop.as_mut_prop() {
																																if let Some(key_value) = kv_prop.as_mut_key_value() {
																																	if key_value.key.is_num() {
																																		if let Some(arrow_fn) = key_value.value.as_mut_arrow() {
																																			let mut rename_map = HashMap::default();

																																			if arrow_fn.params.len() > 0 {
																																				if let Some(module_ident) = arrow_fn.params[0].as_mut_ident() {
																																					rename_map.insert(module_ident.id.to_id(), "module".into());
																																				}
																																			}
																																			if arrow_fn.params.len() > 1 {
																																				if let Some(exports_ident) = arrow_fn.params[1].as_mut_ident() {
																																					rename_map.insert(exports_ident.id.to_id(), "exports".into());
																																				};
																																			}
																																			if arrow_fn.params.len() > 2 {
																																				if let Some(require_ident) = arrow_fn.params[2].as_mut_ident() {
																																					rename_map.insert(require_ident.id.to_id(), "require".into());
																																				};
																																			}

																																			if arrow_fn.params.len() > 0 {
																																				arrow_fn.visit_mut_children_with(&mut rename(&rename_map));
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

// see https://rustdoc.swc.rs/swc_ecma_visit/trait.VisitMut.html
impl VisitMut for TransformVisitor {
	/// !0     -> true  <br/>
	/// !1     -> false <br/>
	/// void 0 -> undefined
	fn visit_mut_expr(&mut self, e: &mut Expr) {
		e.visit_mut_children_with(self);

		match e {
			Expr::Unary(unary) => {
				let num_lit = match unary.arg.as_lit() {
					Some(lit) => match lit {
						Lit::Num(num_lit) => num_lit,
						_ => return,
					},
					_ => return,
				};

				match unary.op {
					op!("!") => {
						if num_lit.value == 0.0 || num_lit.value == 1.0 {
							*e = Expr::Lit(Lit::Bool(Bool { span: num_lit.span, value: if num_lit.value == 0.0 { true } else { false } }));
						}
					}
					op!("void") => {
						if num_lit.value == 0.0 {
							*e = Expr::Ident(Ident::new("undefined".into(), unary.span.into()));
						}
					}
					_ => {}
				}
			}
			Expr::Bin(binary) => match binary.op {
				op!("/") => {
					let mut negative = false;

					let num_left = match &*binary.left {
						Expr::Lit(lit) => match lit {
							Lit::Num(num_lit) => num_lit,
							_ => return,
						},
						Expr::Unary(unary) => match unary.op {
							op!(unary, "-") => match &*unary.arg {
								Expr::Lit(lit) => match lit {
									Lit::Num(num_lit) => {
										negative = true;
										num_lit
									}
									_ => return,
								},
								_ => return,
							},
							_ => return,
						},
						_ => return,
					};
					let num_right = match binary.right.as_lit() {
						Some(lit) => match lit {
							Lit::Num(num_lit) => num_lit,
							_ => return,
						},
						_ => return,
					};

					if num_left.value == 1.0 && num_right.value == 0.0 {
						if negative {
							*e = Expr::Unary(UnaryExpr { span: DUMMY_SP, op: op!(unary, "-"), arg: Box::new(Expr::Ident(Ident::new("Infinity".into(), DUMMY_SP))) })
						} else {
							*e = Expr::Ident(Ident::new("Infinity".into(), DUMMY_SP));
						}
					}
				}
				_ => {}
			},
			Expr::Assign(assign) => match assign.op {
				op!("=") => {}
				_ => {}
			},
			_ => return,
		};
	}

	fn visit_mut_module_item(&mut self, e: &mut ModuleItem) {
		e.visit_mut_children_with(self);

		self.rename_module_params(e);
	}
}

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
	program.fold_with(&mut as_folder(TransformVisitor))
}

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	expand_true,
	r#"!0;"#,   // input
	r#"true;"#  // output
);

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	expand_false,
	r#"!1;"#,    // input
	r#"false;"#  // output
);

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	expand_undefined,
	r#"void 0;"#,    // input
	r#"undefined;"#  // output
);

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	expand_infinity,
	r#"1 / 0; -1 / 0;"#,      // input
	r#"Infinity; -Infinity"#  // output
);

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	expand_literals,
	r#"
	if (!0) {
		const literals = {
			true: !0,
			false: !1,
			undefined: void 0,
		};
	}"#,
	r#"
	if (true) {
		const literals = {
			true: true,
			false: false,
			undefined: undefined
		};
	}"#
);

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	module_params,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([
		[69572],
		{
			669572: (e, t, n) => {
				console.log(e);
				console.log(t);
				console.log(n);
			}
		}
	]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([
		[69572],
		{
			669572: (module, exports, require) => {
				console.log(module);
				console.log(exports);
				console.log(require);
			}
		}
	]);"#
);
