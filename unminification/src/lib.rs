#![feature(box_patterns)]

// TODO: replace nested if let statements with chained if let statements once they become stable

use std::sync::{Arc, Mutex};

use swc_core::{
	common::{collections::AHashMap, DUMMY_SP},
	ecma::{
		ast::*,
		atoms::{js_word, JsWord},
		visit::{as_folder, noop_visit_mut_type, FoldWith, VisitMut, VisitMutWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};
use swc_ecma_transforms_base::{
	hygiene::Config,
	rename::{renamer, Renamer},
};

pub(crate) mod test;
pub(crate) mod utils;

const ARG_0: &str = "module";
const ARG_1: &str = "exports";
const ARG_2: &str = "require";

pub struct TransformVisitor;

fn desequence_stmt(stmt: &mut Stmt, stmts: &mut Vec<Stmt>) {
	match stmt {
		// converts a sequence of expressions into normal statements
		Stmt::Expr(ExprStmt {
			expr: box Expr::Seq(SeqExpr { exprs: seq_exprs, .. }),
			..
		}) => {
			for expr in seq_exprs {
				stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
			}
		}

		// removes all but the last element in a sequence from a return statement
		// and converts the into normal statements
		Stmt::Return(ReturnStmt {
			arg: Some(opt_paren!(box Expr::Seq(SeqExpr { exprs, .. }))),
			..
		}) => {
			for (i, expr) in exprs.iter().enumerate() {
				if i < exprs.len() - 1 {
					stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
				} else {
					stmts.push(Stmt::Return(ReturnStmt {
						arg: Some(expr.clone()),
						span: DUMMY_SP,
					}))
				}
			}
		}

		// removes all but the last element in a sequence from an if statement
		// and converts the into normal statements
		Stmt::If(IfStmt {
			test: opt_paren!(box Expr::Seq(SeqExpr { exprs, .. })),
			cons,
			alt,
			..
		}) => {
			for (i, expr) in exprs.iter().enumerate() {
				if i < exprs.len() - 1 {
					stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
				} else {
					stmts.push(Stmt::If(IfStmt {
						test: expr.clone(),
						cons: cons.clone(),
						alt: alt.clone(),
						span: DUMMY_SP,
					}))
				}
			}
		}

		// removes all but the last element in a sequence from a switch statement
		// and converts the into normal statements
		Stmt::Switch(SwitchStmt {
			discriminant: opt_paren!(box Expr::Seq(SeqExpr { exprs, .. })),
			cases,
			..
		}) => {
			for (i, expr) in exprs.iter().enumerate() {
				if i < exprs.len() - 1 {
					stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
				} else {
					stmts.push(Stmt::Switch(SwitchStmt {
						discriminant: expr.clone(),
						cases: cases.clone(),
						span: DUMMY_SP,
					}))
				}
			}
		}

		// removes all but the last element in a sequence from a throw statement
		// and converts the into normal statements
		Stmt::Throw(ThrowStmt {
			arg: opt_paren!(box Expr::Seq(SeqExpr { exprs, .. })),
			..
		}) => {
			for (i, expr) in exprs.iter().enumerate() {
				if i < exprs.len() - 1 {
					stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
				} else {
					stmts.push(Stmt::Throw(ThrowStmt { arg: expr.clone(), span: DUMMY_SP }))
				}
			}
		}

		_ => stmts.push(stmt.clone()),
	}
}

// see https://rustdoc.swc.rs/swc_ecma_visit/trait.VisitMut.html
impl VisitMut for TransformVisitor {
	noop_visit_mut_type!();

	fn visit_mut_expr(&mut self, expr: &mut Expr) {
		self.restore_booleans(expr);
		self.restore_undefined(expr);
		self.restore_infinity(expr);

		expr.visit_mut_children_with(self);
	}

	fn visit_mut_module_item(&mut self, module_item: &mut ModuleItem) {
		module_item.visit_mut_children_with(self);

		self.webpack_modules(module_item);
	}

	fn visit_mut_module_items(&mut self, module_items: &mut Vec<ModuleItem>) {
		module_items.visit_mut_children_with(self);

		let mut stmts_updated = Vec::with_capacity(module_items.len());

		for module_item in module_items.drain(..) {
			match module_item {
				ModuleItem::Stmt(Stmt::Expr(ExprStmt {
					expr: box Expr::Seq(SeqExpr { exprs: seq_exprs, .. }),
					..
				})) => {
					for expr in seq_exprs {
						stmts_updated.push(ModuleItem::Stmt(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr })));
					}
				}
				_ => stmts_updated.push(module_item),
			}
		}

		*module_items = stmts_updated;
	}

	fn visit_mut_stmts(&mut self, stmts: &mut Vec<Stmt>) {
		stmts.visit_mut_children_with(self);

		let mut stmts_updated = Vec::with_capacity(stmts.len());

		for mut stmt in stmts.drain(..) {
			match stmt {
				// converts a sequence of expressions into normal statements
				Stmt::Expr(ExprStmt { expr: box Expr::Seq(..), .. })
				| Stmt::Return(ReturnStmt {
					arg: Some(opt_paren!(box Expr::Seq(..))),
					..
				})
				| Stmt::If(IfStmt {
					test: opt_paren!(box Expr::Seq(..)), ..
				})
				| Stmt::Switch(SwitchStmt {
					discriminant: opt_paren!(box Expr::Seq(..)),
					..
				})
				| Stmt::Throw(ThrowStmt {
					arg: opt_paren!(box Expr::Seq(..)), ..
				}) => {
					desequence_stmt(&mut stmt, &mut stmts_updated);
				}

				Stmt::If(IfStmt {
					test,
					cons: mut inner_stmt @ box (Stmt::Expr(ExprStmt { expr: box Expr::Seq(..), .. })
					| Stmt::Return(ReturnStmt {
						arg: Some(opt_paren!(box Expr::Seq(..))),
						..
					})
					| Stmt::If(IfStmt {
						test: opt_paren!(box Expr::Seq(..)), ..
					})
					| Stmt::Switch(SwitchStmt {
						discriminant: opt_paren!(box Expr::Seq(..)),
						..
					})
					| Stmt::Throw(ThrowStmt {
						arg: opt_paren!(box Expr::Seq(..)), ..
					})),
					alt,
					..
				}) => {
					let mut if_stmts = Vec::new();
					
					desequence_stmt(&mut inner_stmt, &mut if_stmts);

					stmts_updated.push(Stmt::If(IfStmt {
						test,
						cons: Box::new(Stmt::Block(BlockStmt { span: DUMMY_SP, stmts: if_stmts })),
						alt,
						span: DUMMY_SP,
					}))
				}

				Stmt::For(ForStmt {
					test,
					body: mut inner_stmt @ box (Stmt::Expr(ExprStmt { expr: box Expr::Seq(..), .. })
					| Stmt::Return(ReturnStmt {
						arg: Some(opt_paren!(box Expr::Seq(..))),
						..
					})
					| Stmt::If(IfStmt {
						test: opt_paren!(box Expr::Seq(..)), ..
					})
					| Stmt::Switch(SwitchStmt {
						discriminant: opt_paren!(box Expr::Seq(..)),
						..
					})
					| Stmt::Throw(ThrowStmt {
						arg: opt_paren!(box Expr::Seq(..)), ..
					})),
					init,
					update,
					..
				}) => {
					let mut for_stmts = Vec::new();
					
					desequence_stmt(&mut inner_stmt, &mut for_stmts);

					stmts_updated.push(Stmt::For(ForStmt {
						test,
						body: Box::new(Stmt::Block(BlockStmt { span: DUMMY_SP, stmts: for_stmts })),
						init,
						update,
						span: DUMMY_SP,
					}))
				}

				Stmt::While(WhileStmt {
					test,
					body: mut inner_stmt @ box (Stmt::Expr(ExprStmt { expr: box Expr::Seq(..), .. })
					| Stmt::Return(ReturnStmt {
						arg: Some(opt_paren!(box Expr::Seq(..))),
						..
					})
					| Stmt::If(IfStmt {
						test: opt_paren!(box Expr::Seq(..)), ..
					})
					| Stmt::Switch(SwitchStmt {
						discriminant: opt_paren!(box Expr::Seq(..)),
						..
					})
					| Stmt::Throw(ThrowStmt {
						arg: opt_paren!(box Expr::Seq(..)), ..
					})),
					..
				}) => {
					let mut while_stmts = Vec::new();
					
					desequence_stmt(&mut inner_stmt, &mut while_stmts);

					stmts_updated.push(Stmt::While(WhileStmt {
						test,
						body: Box::new(Stmt::Block(BlockStmt { span: DUMMY_SP, stmts: while_stmts })),
						span: DUMMY_SP,
					}))
				}

				// Stmt::If(IfStmt {
				// 	test,
				// 	cons: box Stmt::Expr(SeqExpr {
				// 		arg: Some(opt_paren!(box Expr::Seq(SeqExpr { exprs, .. }))),
				// 		..
				// 	}),
				// 	alt,
				// 	..
				// }) => {
				// 	let mut if_stmts = Vec::with_capacity(exprs.len() - 1);

				// 	for (i, expr) in exprs.iter().enumerate() {
				// 		if i < exprs.len() - 1 {
				// 			if_stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
				// 		} else {
				// 			if_stmts.push(Stmt::Return(ReturnStmt {
				// 				arg: Some(expr.clone()),
				// 				span: DUMMY_SP,
				// 			}))
				// 		}
				// 	}

				// 	stmts_updated.push(Stmt::If(IfStmt {
				// 		test,
				// 		cons: Box::new(Stmt::Block(BlockStmt { span: DUMMY_SP, stmts: if_stmts })),
				// 		alt,
				// 		span: DUMMY_SP,
				// 	}))
				// }
				_ => stmts_updated.push(stmt),
			}
		}

		*stmts = stmts_updated;
	}
}

impl TransformVisitor {
	/// - `!0` ➞ `true`
	/// - `!1` ➞ `false`
	fn restore_booleans(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: ref num_val, .. })),
				..
			}) if *num_val == 0.0 || *num_val == 1.0 => {
				*expr = Expr::Lit(Lit::Bool(Bool {
					span: DUMMY_SP,
					value: num_val == &0.0,
				}));
			}
			_ => {}
		}
	}

	/// - `void 0` ➞ `undefined`
	fn restore_undefined(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Unary(UnaryExpr {
				op: op!("void"),
				arg: box Expr::Lit(Lit::Num(Number { value: ref num_val, .. })),
				..
			}) if *num_val == 0.0 => {
				*expr = Expr::Ident(Ident::new(js_word!("undefined"), DUMMY_SP));
			}
			_ => {}
		}
	}

	/// - `1/0` ➞ `Infinity`
	/// - `-1/0` ➞ `-Infinity`
	fn restore_infinity(&mut self, expr: &mut Expr) {
		match expr {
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
						*expr = Expr::Unary(UnaryExpr {
							span: DUMMY_SP,
							op: op!(unary, "-"),
							arg: Box::new(infinity),
						})
					} else {
						*expr = infinity;
					}
				}
			}
			_ => {}
		}
	}

	/// finds various places that modules can appear
	fn webpack_modules(&mut self, e: &mut ModuleItem) {
		match e {
			// (this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([
			//		["100"],
			//		{
			//			1000: function (module, exports, require) { ... }
			//  	},
			// ]);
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

					match &mut arg_arr.elems[..] {
						[Some(ExprOrSpread {
							expr: box Expr::Array(_),
							spread: Option::None,
						}), Some(ExprOrSpread {
							expr: box Expr::Object(ref mut obj),
							spread: Option::None,
						}), ..] => self.module_object_lit(obj),
						_ => {}
					}
				}
			}

			// !(function () {
			//    var a,
			// 		  b,
			// 		  c = {
			// 			  1000: function (module, exports, require) { ... }
			// 		  },
			// 		  d = {};
			//		...
			// })()
			ModuleItem::Stmt(Stmt::Expr(ExprStmt {
				expr: box Expr::Unary(UnaryExpr {
					op: op!("!"),
					arg: box Expr::Call(CallExpr {
						callee: Callee::Expr(
							opt_paren!(
								box Expr::Fn(FnExpr {
									function: box Function {
										body: Some(BlockStmt { stmts: outer_body_stmts, .. }),
										params: outer_func_params,
										..
									},
									..
								})
							),
						),
						args: top_call_args,
						..
					}),
					..
				}),
				..
			})) if top_call_args.len() == 0 && outer_func_params.len() == 0 => match &mut outer_body_stmts[..] {
				[Stmt::Decl(Decl::Var(box VarDecl { decls: var_decls, .. })), ..] => {
					for decl in var_decls {
						match decl {
							VarDeclarator {
								init: Some(box Expr::Object(ref mut obj)),
								..
							} if obj.props.len() != 0 => {
								self.module_object_lit(obj);

								break;
							}
							_ => {}
						}
					}
				}
				_ => {}
			},

			_ => {}
		}
	}

	/// renames the module params to be (module, exports, require)
	///
	/// renames everything within the module
	fn module_object_lit(&mut self, obj: &mut ObjectLit) {
		for prop in &mut obj.props {
			if let PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
				key: PropName::Num(Number { value: mod_val, .. }),
				value: box fn_expr @ (Expr::Arrow(_) | Expr::Fn(_)),
				..
			})) = prop
			{
				let mut visitor = TransformWebpackVisitor {
					module: *mod_val,
					rename: Mutex::new(AHashMap::default()).into(),
					ids: Mutex::new(vec![]).into(),
				};

				match fn_expr {
					Expr::Arrow(arrow @ ArrowExpr { params: _, .. }) => {
						for param in &arrow.params {
							if let Pat::Ident(BindingIdent { id, .. }) = param {
								visitor.ids.lock().unwrap().push(id.to_id());
							}
						}

						// visit all the children in each model to rename the variables
						arrow.body.visit_mut_children_with(&mut visitor);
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
								visitor.ids.lock().unwrap().push(id.to_id());
							}
						}

						// visit all the children in each model to rename the variables
						function.body.visit_mut_children_with(&mut visitor);
					}
					_ => return,
				};

				if visitor.ids.lock().unwrap().len() > 0 {
					visitor.rename.lock().unwrap().insert(visitor.ids.lock().unwrap()[0].to_owned(), ARG_0.into());
				}
				if visitor.ids.lock().unwrap().len() > 1 {
					visitor.rename.lock().unwrap().insert(visitor.ids.lock().unwrap()[1].to_owned(), ARG_1.into());
				}
				if visitor.ids.lock().unwrap().len() > 2 {
					visitor.rename.lock().unwrap().insert(visitor.ids.lock().unwrap()[2].to_owned(), ARG_2.into());
				}

				fn_expr.visit_mut_with(&mut renamer(
					Config {
						keep_class_names: false,
						ignore_eval: false,
						safari_10: false,
						..Default::default()
					},
					visitor,
				));
			}
		}
	}
}

pub struct TransformWebpackVisitor {
	pub module: f64,
	pub rename: Arc<Mutex<AHashMap<Id, JsWord>>>,
	pub ids: Arc<Mutex<Vec<Id>>>,
}

impl Clone for TransformWebpackVisitor {
	fn clone(&self) -> Self {
		TransformWebpackVisitor {
			module: self.module.clone(),
			rename: Arc::clone(&self.rename),
			ids: Arc::clone(&self.ids),
		}
	}
}

impl Renamer for TransformWebpackVisitor {
	const MANGLE: bool = false;
	const RESET_N: bool = true;

	fn new_name_for(&self, orig: &Id, n: &mut usize) -> JsWord {
		let rename = self.rename.lock().unwrap();
		if let Some(name) = rename.get(orig) {
			let res = if *n == 0 { name.clone() } else { format!("{}{}", name, n).into() };
			*n += 1;
			res
		} else {
			let res = if *n == 0 { orig.0.clone() } else { format!("{}{}", orig.0, n).into() };
			*n += 1;
			res
		}
	}
}

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
	program.fold_with(&mut as_folder(TransformVisitor))
}
