#![feature(box_patterns)]

// TODO: replace nested if let statements with chained if let statements once they become stable

use swc_core::{
	common::{collections::AHashMap, DUMMY_SP},
	ecma::{
		ast::*,
		atoms::{js_word, JsWord},
		transforms::base::hygiene::rename,
		transforms::testing::test,
		visit::{as_folder, FoldWith, VisitMut, VisitMutWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

const ARG_0: &str = "module";
const ARG_1: &str = "exports";
const ARG_2: &str = "require";

pub struct TransformVisitor;

impl TransformVisitor {
	/// renames the module params to be (module, exports, require)
	fn rename_module_params(&mut self, e: &mut ModuleItem) {
		match e {
			ModuleItem::Stmt(Stmt::Expr(ExprStmt {
				expr: box Expr::Call(
					CallExpr {
						callee: Callee::Expr(box Expr::Member(MemberExpr {
							obj: box Expr::Paren(ParenExpr {
								expr: box Expr::Assign(AssignExpr {
									op: op!("="),
									left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
										obj: box Expr::This(_),
										prop: MemberProp::Ident(Ident { sym: ref sym1, .. }),
										..
									}))),
									right: box Expr::Bin(BinExpr {
										op: op!("||"),
										left: box Expr::Member(MemberExpr {
											obj: box Expr::This(_),
											prop: MemberProp::Ident(Ident { sym: ref sym2, .. }),
											..
										}),
										right: box Expr::Array(_),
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
				if args.len() != 1 {
					println!("Too many arguments, received {} but only expected 1", args.len());
					return;
				}

				if let Some(arg_arr) = &mut args[0].expr.as_mut_array() {
					let len = arg_arr.elems.len();
					if len != 2 && len != 3 {
						println!("Incorrect number of array elements, received {} but expected 2 or 3", len);
						return;
					}

					match arg_arr.elems.as_mut_slice() {
						[Some(ExprOrSpread { expr: box Expr::Array(_), .. }), Some(ExprOrSpread { expr: box Expr::Object(obj), .. }), ..] => {
							for prop in &mut obj.props {
								if let PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
									key: PropName::Num(_),
									value: box fn_expr @ (Expr::Arrow(_) | Expr::Fn(_)),
									..
								})) = prop
								{
									let mut map = TransformWebpackVisitor {
										rename: &mut AHashMap::default(),
										ids: &mut vec![],
									};

									match fn_expr {
										Expr::Arrow(arrow @ ArrowExpr { params: _, .. }) => {
											for param in &arrow.params {
												if let Pat::Ident(BindingIdent { id, .. }) = param {
													map.ids.push(id.to_id());
												}
											}

											// visit all the children in each model to rename the variables
											arrow.body.visit_mut_children_with(&mut map);
										}
										Expr::Fn(FnExpr {
											function: box function @ Function { params: _, .. },
											..
										}) => {
											for param in &function.params {
												if let Param {
													pat: Pat::Ident(BindingIdent { id, .. }),
													..
												} = param
												{
													map.ids.push(id.to_id());
												}
											}

											// visit all the children in each model to rename the variables
											function.body.visit_mut_children_with(&mut map);
										}
										_ => return,
									};

									if map.ids.len() > 0 {
										map.rename.insert(map.ids[0].to_owned(), JsWord::from(ARG_0));
									}
									if map.ids.len() > 1 {
										map.rename.insert(map.ids[1].to_owned(), JsWord::from(ARG_1));
									}
									if map.ids.len() > 2 {
										map.rename.insert(map.ids[2].to_owned(), JsWord::from(ARG_2));
									}

									if map.ids.len() > 0 {
										fn_expr.visit_mut_children_with(&mut rename(&map.rename));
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
	#[allow(illegal_floating_point_literal_pattern)]
	fn visit_mut_expr(&mut self, e: &mut Expr) {
		match e {
			// `!0` or `!1` -> `true` or `false`
			Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(ref num_lit @ Number { value: 0.0 | 1.0, .. })),
				..
			}) => {
				*e = Expr::Lit(Lit::Bool(Bool {
					span: DUMMY_SP,
					value: num_lit.value == 0.0,
				}));
			}
			// `void 0` -> `undefined`
			Expr::Unary(UnaryExpr {
				op: op!("void"),
				arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
				..
			}) => {
				*e = Expr::Ident(Ident::new(js_word!("undefined"), DUMMY_SP));
			}
			// `1/0` or `-1/0` -> `Infinity` or `-Infinity`
			Expr::Bin(binary @ BinExpr { op: op!("/"), .. }) => {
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
					let infinity = Expr::Ident(Ident::new(js_word!("Infinity"), DUMMY_SP));

					if negative {
						*e = Expr::Unary(UnaryExpr {
							span: DUMMY_SP,
							op: op!(unary, "-"),
							arg: Box::new(infinity),
						})
					} else {
						*e = infinity;
					}
				}
			}
			_ => {}
		};

		e.visit_mut_children_with(self);
	}

	fn visit_mut_module_item(&mut self, e: &mut ModuleItem) {
		e.visit_mut_children_with(self);

		self.rename_module_params(e);
	}
}

pub struct TransformWebpackVisitor<'a, 'b> {
	pub rename: &'a mut AHashMap<Id, JsWord>,
	pub ids: &'b mut Vec<Id>,
}

macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		println!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), JsWord::from($new_name));
		$self.rename.insert($to_rename.to_id(), JsWord::from($new_name));
	};
}

impl VisitMut for TransformWebpackVisitor<'_, '_> {
	fn visit_mut_expr(&mut self, e: &mut Expr) {
		e.visit_mut_children_with(self);

		macro_rules! add_to_rename {
			($thing:literal, $to_rename:ident, $new_name:ident) => {
				add_to_rename_self!(self, $thing, $to_rename, $new_name);
			};
		}

		match e {
			// `exports.SuperCoolExport = a` -> `exports.SuperCoolExport = SuperCoolExport`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(Ident { sym: ref sym_exports, .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}))),
				right: box Expr::Ident(ref assigned @ Ident { .. }),
				..
			}) if self.ids.len() > 1 && sym_exports.to_string() == self.ids[1].0.to_string() && assigned.sym != js_word!("undefined") => {
				add_to_rename!("export", assigned, sym_prop_name);
			}
			// `a.displayName = "SuperCoolComponent"` -> `SuperCoolComponent.displayName = "SuperCoolComponent"`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(ref component @ Ident { .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}))),
				right: box Expr::Lit(Lit::Str(Str { value: ref display_name, .. })),
				..
			}) if sym_prop_name.to_string() == "displayName" && !display_name.to_string().contains(' ') && !display_name.to_string().contains('.') => {
				add_to_rename!("component", component, display_name);
			}
			// `t = a.key` -> `key = a.key`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Ident(BindingIdent { id: ref destructured, .. })),
				right: box Expr::Member(MemberExpr {
					obj: box Expr::Ident(Ident { .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}),
				..
			}) => {
				add_to_rename!("destructure-assign", destructured, sym_prop_name);
			}
			_ => {}
		}
	}

	fn visit_mut_var_declarator(&mut self, e: &mut VarDeclarator) {
		match e {
			// `var a = b.key` -> `var key = b.key`
			VarDeclarator {
				name: Pat::Ident(BindingIdent { id: ref to_rename, .. }),
				init: Option::Some(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(Ident { .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				})),
				..
			} => {
				add_to_rename_self!(self, "destructure-var", to_rename, sym_prop_name);
			}
			_ => {}
		}
	}

	fn visit_mut_fn_decl(&mut self, e: &mut FnDecl) {
		match e {
			// function _getPrototypeOf(obj) {
			// 	_getPrototypeOf = Object.setPrototypeOf ? Object.getPrototypeOf : function(obj) {
			// 		return obj.__proto__ || Object.getPrototypeOf(obj);
			// 	};
			// 	return _getPrototypeOf(obj);
			// }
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
										let new_fn_name = "_getPrototypeOf";
										add_to_rename_self!(self, "_getPrototypeOf", fn_name, new_fn_name);
										let new_param_name = "obj";
										add_to_rename_self!(self, "_getPrototypeOf(obj)", param, new_param_name);
										add_to_rename_self!(self, "_getPrototypeOf-inner_obj", inner_param, new_param_name);
									}
									_ => {}
								},
								_ => {}
							},

							_ => {}
						},

						_ => {}
					},
					_ => {}
				},
				_ => {}
			},
			_ => {}
		}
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

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	renaming_in_module,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		1: (e, t, n) => {
			var a = n(123);
			t.SuperCoolExport = a;

			function b() {}
			b.displayName = "SuperCoolComponent";

			var c = { key: "value" };
			var d = c.key;

			var f;
			var g = { key2: "value2" };
			f = g.key2;
		}
	}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		1: (module, exports, require) => {
			var SuperCoolExport = require(123);
			exports.SuperCoolExport = SuperCoolExport;

			function SuperCoolComponent() {}
			SuperCoolComponent.displayName = "SuperCoolComponent";

			var c = { key: "value" };
			var key = c.key;

			var key2;
			var g = { key2: "value2" };
			key2 = g.key2;
		}
	}]);"#
);

test!(
	Default::default(),
	|_| as_folder(TransformVisitor),
	rename_helpers,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		1: (e, t, n) => {
			function w(z) {
				w = Object.setPrototypeOf ? Object.getPrototypeOf : function(z) {
					return z.__proto__ || Object.getPrototypeOf(z);
				};
				return w(z);
			}
		}
	}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		1: (module, exports, require) => {
			function _getPrototypeOf(obj) {
				_getPrototypeOf = Object.setPrototypeOf ? Object.getPrototypeOf : function(obj) {
					return obj.__proto__ || Object.getPrototypeOf(obj);
				};
				return _getPrototypeOf(obj);
			}
		}
	}]);"#
);
