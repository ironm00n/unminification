use crate::{opt_paren, TransformVisitor, TransformWebpackVisitor};
use std::sync::Mutex;
use swc_core::{
	common::collections::AHashMap,
	ecma::{
		ast::*,
		visit::{VisitMut, VisitMutWith},
	},
};
use swc_ecma_transforms_base::{hygiene::Config, rename::renamer};

const ARG_0: &str = "module";
const ARG_1: &str = "exports";
const ARG_2: &str = "require";

impl TransformVisitor {
	/// finds various places that modules can appear
	pub fn webpack_modules(&mut self, e: &mut ModuleItem) {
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
									left: AssignTarget::Simple(SimpleAssignTarget::Member(MemberExpr {
										obj: box Expr::This(_),
										prop: MemberProp::Ident(Ident { sym: ref sym1, .. }),
										..
									})),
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
			}))
				if &*sym1 == "webpackChunkdiscord_app" && &*sym2 == "webpackChunkdiscord_app" && &*sym3 == "push" =>
			{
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
			}))
				if top_call_args.len() == 0 && outer_func_params.len() == 0 =>
			{
				match &mut outer_body_stmts[..] {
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
				}
			}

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
								visitor.ids.try_lock().unwrap().push(id.to_id());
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
								visitor.ids.try_lock().unwrap().push(id.to_id());
							}
						}

						// visit all the children in each model to rename the variables
						function.body.visit_mut_children_with(&mut visitor);
					}
					_ => return,
				};

				if visitor.ids.try_lock().unwrap().len() > 0 {
					visitor.rename.try_lock().unwrap().insert(visitor.ids.try_lock().unwrap()[0].to_owned(), ARG_0.into());
				}
				if visitor.ids.try_lock().unwrap().len() > 1 {
					visitor.rename.try_lock().unwrap().insert(visitor.ids.try_lock().unwrap()[1].to_owned(), ARG_1.into());
				}
				if visitor.ids.try_lock().unwrap().len() > 2 {
					visitor.rename.try_lock().unwrap().insert(visitor.ids.try_lock().unwrap()[2].to_owned(), ARG_2.into());
				}

				fn_expr.visit_mut_with(&mut make_renamer(visitor))
			}
		}
	}
}

fn make_renamer(visitor: TransformWebpackVisitor) -> impl VisitMut {
	renamer(
		Config {
			keep_class_names: false,
			ignore_eval: false,
			// safari_10: false,
			..Default::default()
		},
		visitor,
	)
}
