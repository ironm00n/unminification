use crate::{ident_eq, TransformWebpackVisitor};
use map_module_name::map_module_name;
use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
	visit::{noop_visit_mut_type, VisitMut, VisitMutWith},
};

pub(crate) mod helpers;
mod macros;
mod map_module_name;

#[macro_export]
macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		if $self.rename.try_lock().unwrap().contains_key(&$to_rename.to_id()) {
			if $self.rename.try_lock().unwrap().get(&$to_rename.to_id()).unwrap().to_string() != $new_name.to_string() {
				if false {
					println!(
						"\x1b[93m[{}] already renamed {} to {} (tried {})\x1b[0m",
						$thing,
						$to_rename.sym.to_string(),
						$self.rename.try_lock().unwrap().get(&$to_rename.to_id()).unwrap().to_string(),
						swc_core::ecma::atoms::JsWord::from($new_name)
					);
				}
			}
		} else {
			add_to_rename_self!($self, $thing, $to_rename, $new_name, true);
		}
	};

	// ignore check
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident, true) => {
		if false {
			println!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), swc_core::ecma::atoms::JsWord::from($new_name));
		}

		$self.rename.try_lock().unwrap().insert($to_rename.to_id(), swc_core::ecma::atoms::JsWord::from($new_name));
	};
}

// _asyncToGenerator

// _objectSpreadProps
// _createClass

impl TransformWebpackVisitor {
	fn handle_fn_decl(&mut self, e: &mut FnDecl) {
		[
			Self::_array_like_to_array,
			Self::_class_call_check,
			Self::_define_properties,
			Self::_define_property,
			Self::_get_prototype_of,
			Self::_set_prototype_of,
			Self::_object_spread,
			Self::_async_generator_step,
			Self::_assert_this_initialized,
		]
		.into_iter()
		.any(|func| func(self, e));
	}

	fn handle_var_fn(&mut self, e: &mut VarDeclarator) {
		if self._typeof(e) {
			return;
		}
	}
}

// fn get_last_prop(mem: MemberExpr) -> Option<Ident> {
// 	match mem {
// 		MemberExpr { prop: MemberProp::Ident(), .. } => {}
// 		_ => None,
// 	}
// }

impl VisitMut for TransformWebpackVisitor /* <'_, '_> */ {
	noop_visit_mut_type!();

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
			}) if self.ids.lock().unwrap().len() > 1 && sym_exports.to_string() == self.ids.lock().unwrap()[1].0.to_string() && assigned.sym != js_word!("undefined") => {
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
				// println!("Component {} found in module {}", display_name.to_string(), self.module);
			}

			// `t = a.key` -> `key = a.key`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Ident(BindingIdent { id: ref to_rename, .. })),
				right: box Expr::Member(MemberExpr {
					/* box Expr::Member(_) | */
					obj: box Expr::Ident(_) | box Expr::This(_),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}),
				..
			}) if sym_prop_name.to_string() != "undefined" && sym_prop_name.to_string() != "null" && to_rename.sym.to_string().len() < 3 => {
				add_to_rename!("destructure-assign", to_rename, sym_prop_name);
			}

			// require.d(exports, { ... })
			Expr::Call(CallExpr {
				callee: Callee::Expr(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(Ident { sym: require_sym, .. }),
					prop: MemberProp::Ident(d_ident),
					..
				})),
				args,
				..
			}) if self.ids.lock().unwrap().len() == 3 && require_sym.to_string() == self.ids.lock().unwrap()[2].0.to_string() && ident_eq!(d_ident, "d") => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(Ident { sym: exports_sym, .. }),
					..
				}, ExprOrSpread {
					expr: box Expr::Object(ObjectLit { props, .. }),
					..
				}] if exports_sym.to_string() == self.ids.lock().unwrap()[1].0.to_string() => {
					for prop in props {
						match prop {
							PropOrSpread::Prop(box Prop::KeyValue(KeyValueProp {
								key: PropName::Ident(Ident { sym: ref export_name_ident, .. }),
								value: box Expr::Fn(FnExpr {
									function: box Function {
										params: func_params,
										body: Some(BlockStmt { stmts: func_stmts, .. }),
										..
									},
									..
								}),
							})) if func_params.len() == 0 => match &mut func_stmts[..] {
								[Stmt::Return(ReturnStmt {
									arg: Some(box Expr::Ident(from_ident)),
									..
								})] => {
									add_to_rename!("require.d", from_ident, export_name_ident);
								}
								_ => {}
							},
							_ => {}
						}
					}
				}
				_ => {}
			},

			_ => {}
		}
	}

	fn visit_mut_var_declarator(&mut self, e: &mut VarDeclarator) {
		e.visit_mut_children_with(self);

		macro_rules! add_to_rename {
			($thing:literal, $to_rename:ident, $new_name:ident) => {
				add_to_rename_self!(self, $thing, $to_rename, $new_name);
			};
		}

		match e {
			// `var a = b.key` -> `var key = b.key`
			VarDeclarator {
				name: Pat::Ident(BindingIdent { id: ref to_rename, .. }),
				init: Option::Some(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(_) | box Expr::This(_),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				})),
				..
			} if sym_prop_name.to_string() != "undefined" && sym_prop_name.to_string() != "null" && to_rename.sym.to_string().len() < 3 => {
				add_to_rename!("destructure-var", to_rename, sym_prop_name);
			}

			VarDeclarator {
				name: Pat::Ident(_),
				init: Option::Some(box Expr::Fn(FnExpr {
					function: box Function { params: _, body: Some(_), .. },
					..
				})),
				..
			} => {
				self.handle_var_fn(e);
			}

			// ex. `var React = require("667294")`
			VarDeclarator {
				name: Pat::Ident(to_rename),
				init: Option::Some(box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Ident(callee)), // require
					args,
					..
				})),
				..
			} if self.ids.lock().unwrap().len() == 3 && callee.to_id() == self.ids.lock().unwrap()[2] && args.len() == 1 => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Lit(Lit::Str(Str { value, .. })),
					spread: Option::None,
				}] => {
					let mod_num = &value.to_string();
					let mod_name = map_module_name(mod_num.as_str());

					if let Some(new_name) = mod_name {
						add_to_rename!("require", to_rename, new_name);
					}
				}
				_ => {}
			},

			// ex. `var assert_default = require.n(assert)`
			VarDeclarator {
				name: Pat::Ident(to_rename),
				init: Option::Some(box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Member(MemberExpr {
						obj: box Expr::Ident(callee_obj),     // require
						prop: MemberProp::Ident(callee_prop), // n
						..
					})),
					args,
					..
				})),
				..
			} if self.ids.lock().unwrap().len() == 3 && callee_obj.to_id() == self.ids.lock().unwrap()[2] && args.len() == 1 && ident_eq!(callee_prop, "n") => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(import),
					spread: Option::None,
				}] => {
					let maybe_import_rename = {
						let rename = self.rename.try_lock().unwrap();
						rename.get(&import.to_id()).cloned()
					};

					if let Some(import_rename) = maybe_import_rename {
						let new_name = &JsWord::from(format!("{}_default", import_rename));
						add_to_rename!("require-n", to_rename, new_name);
					}
				}
				_ => {}
			},

			// let { foo: foo_bar } = bar;
			VarDeclarator {
				name: Pat::Object(ObjectPat { props, .. }),
				init: Option::Some(box Expr::Ident(init_ident)),
				..
			} => {
				for prop in props {
					match prop {
						ObjectPatProp::KeyValue(KeyValuePatProp {
							key: PropName::Ident(prop_key),
							value: box Pat::Ident(BindingIdent { id: bind_ident, .. })
							| box Pat::Assign(AssignPat {
								left: box Pat::Ident(BindingIdent { id: bind_ident, .. }),
								..
							}),
						}) => {
							let new_name = &JsWord::from(format!("{}_{}", init_ident.sym, prop_key.sym));

							add_to_rename!("let-destructure", bind_ident, new_name);
						}
						ObjectPatProp::Rest(RestPat {
							arg: box Pat::Ident(BindingIdent { id: rest_bind_ident, .. }),
							..
						}) => {
							let new_name = &JsWord::from(format!("{}__rest", init_ident.sym));

							add_to_rename!("let-destructure-rest", rest_bind_ident, new_name);
						}
						_ => {}
					}
				}
			}
			_ => {}
		}
	}

	fn visit_mut_fn_decl(&mut self, e: &mut FnDecl) {
		e.visit_mut_children_with(self);

		self.handle_fn_decl(e);
	}
}
