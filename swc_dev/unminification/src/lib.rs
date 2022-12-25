#![feature(box_patterns)]

// TODO: replace nested if let statements with chained if let statements once they become stable

use swc_core::{
	common::{collections::AHashMap, DUMMY_SP},
	ecma::{
		ast::*,
		atoms::{js_word, JsWord},
		transforms::base::hygiene::rename,
		visit::{as_folder, FoldWith, VisitMut, VisitMutWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

pub(crate) mod test;
pub(crate) mod utils;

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
			})) if &*sym1 == "webpackChunkdiscord_app" && &*sym2 == "webpackChunkdiscord_app" && &*sym3 == "push" => {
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
						[Some(ExprOrSpread {
							expr: box Expr::Array(_),
							spread: Option::None,
						}), Some(ExprOrSpread {
							expr: box Expr::Object(obj),
							spread: Option::None,
						}), ..] => {
							for prop in &mut obj.props {
								if let PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
									key: PropName::Num(Number { value: mod_val, .. }),
									value: box fn_expr @ (Expr::Arrow(_) | Expr::Fn(_)),
									..
								})) = prop
								{
									let mut map = TransformWebpackVisitor {
										module: *mod_val,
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
	pub module: f64,
	pub rename: &'a mut AHashMap<Id, JsWord>,
	pub ids: &'b mut Vec<Id>,
}

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
	program.fold_with(&mut as_folder(TransformVisitor))
}
