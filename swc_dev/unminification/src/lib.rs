#![feature(box_patterns)]

// TODO: replace nested if let statements with chained if let statements once they become stable

use std::collections::HashMap;
use swc_core::{
	common::DUMMY_SP,
	ecma::{
		ast::*,
		atoms::{js_word, JsWord},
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
		match e {
			ModuleItem::Stmt(Stmt::Expr(ExprStmt {
				expr:
					box Expr::Call(
						CallExpr {
							callee:
								Callee::Expr(box Expr::Member(MemberExpr {
									obj:
										box Expr::Paren(ParenExpr {
											expr:
												box Expr::Assign(AssignExpr {
													op: op!("="),
													left:
														PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
															obj: box Expr::This(_),
															prop: MemberProp::Ident(Ident { sym: ref sym1, .. }),
															..
														}))),
													right:
														box Expr::Bin(BinExpr {
															op: op!("||"),
															left:
																box Expr::Member(MemberExpr {
																	obj: box Expr::This(_),
																	prop: MemberProp::Ident(Ident { sym: ref sym2, .. }),
																	..
																}),
															right: box Expr::Array(ArrayLit { .. }),
															..
														}),
													..
												}),
											..
										}),
									prop: MemberProp::Ident(Ident { sym: ref sym3, .. }),
									..
								})),
							ref mut args,
							..
						},
						..,
					),
				..
			})) if sym1.to_string() == "webpackChunkdiscord_app" && sym2.to_string() == "webpackChunkdiscord_app" && sym3.to_string() == "push" => {
				let len = args.len();
				if len != 1 {
					println!("Too many arguments, received {} but only expected 1", len);
					return;
				}

				if let Some(arg_arr) = &mut args[0].expr.as_mut_array() {
					let len = arg_arr.elems.len();
					if len != 2 && len != 3 {
						println!("Incorrect number of array elements, received {} but expected 2 or 3", len);
						return;
					}

					match arg_arr.elems.as_mut_slice() {
						[Some(ExprOrSpread { expr: box Expr::Array(_), .. }), Some(ExprOrSpread { expr: box Expr::Object(obj), .. })] => {
							for prop in &mut obj.props {
								if let PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
									key: PropName::Num(_),
									value: box Expr::Arrow(arrow_fn),
									..
								})) = prop
								{
									let mut rename_map = HashMap::default();

									if arrow_fn.params.len() > 0 {
										if let Some(module_ident) = arrow_fn.params[0].as_mut_ident() {
											rename_map.insert(module_ident.id.to_id(), js_word!("module"));
										}
									}
									if arrow_fn.params.len() > 1 {
										if let Pat::Ident(exports_ident) = &arrow_fn.params[1] {
											rename_map.insert(exports_ident.id.to_id(), JsWord::from("exports"));
										};
									}
									if arrow_fn.params.len() > 2 {
										if let Some(require_ident) = arrow_fn.params[2].as_mut_ident() {
											rename_map.insert(require_ident.id.to_id(), js_word!("require"));
										};
									}

									if arrow_fn.params.len() > 0 {
										arrow_fn.visit_mut_children_with(&mut rename(&rename_map));
									}
								}
							}
						}
						_ => {}
					}
				}
			}
			_ => {}
		}
	}
}

// see https://rustdoc.swc.rs/swc_ecma_visit/trait.VisitMut.html
impl VisitMut for TransformVisitor {
	/// !0     -> true  <br/>
	/// !1     -> false <br/>
	/// void 0 -> undefined
	#[allow(unused_mut)]
	fn visit_mut_expr(&mut self, e: &mut Expr) {
		e.visit_mut_children_with(self);

		match e {
			Expr::Unary(
				UnaryExpr {
					arg: box Expr::Lit(Lit::Num(num_lit)),
					op,
					mut span,
				},
				..,
			) => match op {
				op!("!") => {
					if num_lit.value == 0.0 || num_lit.value == 1.0 {
						*e = Expr::Lit(Lit::Bool(Bool {
							span: num_lit.span,
							value: if num_lit.value == 0.0 { true } else { false },
						}));
					}
				}
				op!("void") => {
					if num_lit.value == 0.0 {
						*e = Expr::Ident(Ident::new(js_word!("undefined"), span.into()));
					}
				}
				_ => {}
			},
			// infinity
			Expr::Bin(binary) => match binary.op {
				op!("/") => {
					let mut negative = false;

					let num_left = match &*binary.left {
						Expr::Lit(Lit::Num(num_lit)) => num_lit,
						Expr::Unary(UnaryExpr {
							op: op!(unary, "-"),
							arg: box Expr::Lit(Lit::Num(num_lit)),
							..
						}) => {
							negative = true;
							num_lit
						}
						_ => return,
					};
					let num_right = match binary.right.as_lit() {
						Some(Lit::Num(num_lit)) => num_lit,
						_ => return,
					};

					if num_left.value == 1.0 && num_right.value == 0.0 {
						if negative {
							*e = Expr::Unary(UnaryExpr {
								span: DUMMY_SP,
								op: op!(unary, "-"),
								arg: Box::new(Expr::Ident(Ident::new(js_word!("Infinity"), DUMMY_SP))),
							})
						} else {
							*e = Expr::Ident(Ident::new(js_word!("Infinity"), DUMMY_SP));
						}
					}
				}
				_ => {}
			},
			Expr::Assign(_assign @ AssignExpr { op: op!("="), .. }) => {}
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
