// todo: refactor, consolidate with helpers, etc.

use crate::{
	add_to_rename_self, ident_eq, module_test,
	renamer::TransformWebpackVisitor,
	utils::{is_effective_literal_ident, map_module_name::map_module_name},
	word_eq,
};
use swc_core::{
	atoms::{js_word, JsWord},
	ecma::{
		ast::*,
		atoms::Atom,
		visit::{noop_visit_mut_type, VisitMut, VisitMutWith},
	},
};

fn ensure_legal(atom: &Atom, include_strict: bool) -> Atom {
	match atom.as_str() {
		"break" | "case" | "catch" | "class" | "const" | "continue" | "debugger" | "default" | "delete" | "do" | "else" | "export" | "extends" | "false" | "finally" | "for" | "function" | "if" | "import" | "in" | "instanceof" | "new" | "null" | "return" | "super" | "switch" | "this" | "throw" | "true" | "try" | "typeof" | "var" | "void" | "while" | "with" | "enum" => pad_name(atom),
		"let" | "static" | "yield" | "await" | "implements" | "interface" | "package" | "private" | "protected" | "public" if include_strict => pad_name(atom),
		str if str.contains(".") => Atom::new(str.replace(".", "$")), // probably shouldn't be in this function
		_ => atom.clone(),
	}
}

fn pad_name(atom: &Atom) -> Atom {
	Atom::new(format!("_{}", atom.to_string()))
}

impl VisitMut for TransformWebpackVisitor {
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
				left: AssignTarget::Simple(SimpleAssignTarget::Member(MemberExpr {
					obj: box Expr::Ident(Ident { sym: ref sym_exports, .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				})),
				right: box Expr::Ident(ref assigned @ Ident { .. }),
				..
			}) if self.ids.try_lock().unwrap().len() > 1 && sym_exports.to_string() == self.ids.try_lock().unwrap()[1].0.to_string() && assigned.sym != js_word!("undefined") => {
				let new_name = &ensure_legal(sym_prop_name, true);
				add_to_rename!("export", assigned, new_name);
			}

			// `a.displayName = "SuperCoolComponent"` -> `SuperCoolComponent.displayName = "SuperCoolComponent"`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: AssignTarget::Simple(SimpleAssignTarget::Member(MemberExpr {
					obj: box Expr::Ident(ref component),
					prop: MemberProp::Ident(ref prop_name),
					..
				})),
				right: box Expr::Lit(Lit::Str(Str { value: ref display_name, .. })),
				..
			}) if ident_eq!(prop_name, "displayName") && !display_name.contains(' ') => {
				let new_name = &ensure_legal(display_name, true);
				add_to_rename!("component", component, new_name);
				// println!("Component {} found in module {}", new_name.to_string(), self.module.clone());
			}

			// `fn(a, "displayName", "SuperCoolComponent")` -> `fn(SuperCoolComponent, "displayName", "SuperCoolComponent")`
			Expr::Call(CallExpr {
				callee: Callee::Expr(box Expr::Ident(ref callee)), // this should be _defineProperty
				ref args,
				..
			}) => match &args[..] {
				[ExprOrSpread {
					spread: None,
					expr: box Expr::Ident(ref component),
				}, ExprOrSpread {
					spread: None,
					expr: box Expr::Lit(Lit::Str(Str { value: ref prop_name, .. })),
				}, ExprOrSpread {
					spread: None,
					expr: box Expr::Lit(Lit::Str(Str { value: ref display_name, .. })),
				}] if word_eq!(prop_name, "displayName") && !display_name.contains(' ') => {
					let maybe_fn_name = {
						let rename = &self.rename.try_lock().unwrap();
						let ret = match rename.get(&callee.to_id()) {
							Some(ref val) => Some(val.to_string().clone()),
							None => None,
						};
						ret
					};

					let new_name = &ensure_legal(display_name, true);

					if let Some(ref fun) = maybe_fn_name
						&& fun == &"_defineProperty"
					{
						add_to_rename!("component-define-prop", component, new_name);
						// println!("[dp] Component {} found in module {}", new_name.to_string(), self.module.clone())
					}
					drop(maybe_fn_name);
				}
				_ => {}
			},

			// `t = a.key` -> `key = a.key`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: AssignTarget::Simple(SimpleAssignTarget::Ident(BindingIdent { id: ref to_rename, .. })),
				right: box Expr::Member(MemberExpr {
					/* box Expr::Member(_) | */
					obj: box Expr::Ident(_) | box Expr::This(_),
					prop: MemberProp::Ident(prop_name),
					..
				}),
				..
			}) if !is_effective_literal_ident(prop_name) && to_rename.sym.to_string().len() < 3 => {
				if self.is_pending_rename(&to_rename.to_id()) {
					return;
				}

				let new_name = &ensure_legal(&prop_name.sym, true);

				add_to_rename!("destructure-assign", to_rename, new_name);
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
			}) if self.ids.try_lock().unwrap().len() == 3 && require_sym.to_string() == self.ids.try_lock().unwrap()[2].0.to_string() && ident_eq!(d_ident, "d") => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(Ident { sym: exports_sym, .. }),
					..
				}, ExprOrSpread {
					expr: box Expr::Object(ObjectLit { props, .. }),
					..
				}] if exports_sym.to_string() == self.ids.try_lock().unwrap()[1].0.to_string() => {
					for prop in props {
						match prop {
							PropOrSpread::Prop(
								box Prop::KeyValue(KeyValueProp {
									key: PropName::Ident(Ident { sym: ref export_name_ident, .. }),
									value: box Expr::Fn(FnExpr {
										function: box Function {
											params: func_params,
											body: Some(BlockStmt { stmts: func_stmts, .. }),
											..
										},
										..
									}),
								})
								| box Prop::Method(MethodProp {
									key: PropName::Ident(Ident { sym: ref export_name_ident, .. }),
									function: box Function {
										params: func_params,
										body: Some(BlockStmt { stmts: func_stmts, .. }),
										..
									},
								}),
							) if func_params.len() == 0 => match &mut func_stmts[..] {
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
			} if to_rename.sym.to_string().len() < 3 => {
				let new_name = &ensure_legal(sym_prop_name, true);

				add_to_rename!("destructure-var", to_rename, new_name);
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
			} if self.ids.try_lock().unwrap().len() == 3 && callee.to_id() == self.ids.try_lock().unwrap()[2] && args.len() == 1 => match &mut args[..] {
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
			} if self.ids.try_lock().unwrap().len() == 3 && callee_obj.to_id() == self.ids.try_lock().unwrap()[2] && args.len() == 1 && ident_eq!(callee_prop, "n") => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(import),
					spread: Option::None,
				}] => {
					let maybe_import_rename = {
						let rename = self.rename.try_lock().unwrap();
						let ret = rename.get(&import.to_id()).cloned();
						drop(rename);
						ret
					};

					if let Some(import_rename) = maybe_import_rename {
						let new_name = &JsWord::from(format!("{}_default", import_rename));
						add_to_rename!("require-n", to_rename, new_name);
					}
				}
				_ => {}
			},

			// let { foo: bar_foo } = bar;
			VarDeclarator {
				name: Pat::Object(ObjectPat { props, .. }),
				init: Option::Some(
					box init @ (Expr::Ident(..)
					| Expr::This(..)
					| Expr::Member(MemberExpr {
						obj: box (Expr::Ident(..) | Expr::This(..)),
						prop: MemberProp::Ident(..),
						..
					})),
				),
				..
			} => {
				let mut base_name = match init {
					Expr::Ident(ident) => match ident.sym.to_string().as_str() {
						"window" | "global" | "globalThis" => format!(""),
						str => format!("{}", str),
					},
					Expr::This(..) => format!(""),
					Expr::Member(MemberExpr {
						obj: box obj @ (Expr::Ident(..) | Expr::This(..)),
						prop: MemberProp::Ident(prop_ident),
						..
					}) => {
						let obj_name = match obj {
							Expr::Ident(ident) => format!("{}", ident.sym),
							Expr::This(..) => format!("this"),
							_ => unreachable!(),
						};

						match (obj_name.as_str(), prop_ident.sym.to_string().as_str()) {
							(obj, "default") => format!("{}", obj), // ignore default export in name
							("this", "props") => format!("p"),
							("window" | "this", prop) => format!("{}", prop),

							(obj, prop) => format!("{}_{}", obj, prop),
						}
					}

					_ => unreachable!(),
				};

				if !base_name.is_empty() {
					base_name += "_";
				}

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
							let new_name = &JsWord::from(format!("{}{}", base_name, prop_key.sym));

							add_to_rename!("let-destructure", bind_ident, new_name);
						}
						ObjectPatProp::Rest(RestPat {
							arg: box Pat::Ident(BindingIdent { id: rest_bind_ident, .. }),
							..
						}) => {
							let new_name = &JsWord::from(format!("{}_rest", base_name));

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

module_test!(
	exports,
	r#"var a = function(){}
	exports.SuperCoolExport = a"#,
	r#"var SuperCoolExport = function(){}
	exports.SuperCoolExport = SuperCoolExport"#
);

module_test!(
	exports_default,
	r#"var aa = "bar";
	exports.default = aa"#,
	r#"var _default = "bar";
	exports.default = _default;"#
);

// module_test!(display_name, r#""#, r#""#);

module_test!(
	display_name_dot,
	r#"      
	let x = (e) => {
		let { text: e_text, extra: e_extra } = e;
		return (0, jsx_runtime.jsxs)(Components.FormTitle, {
			className: I.header,
			children: [e_text, e_extra],
		});
	};
	x.displayName = "InviteButton.Header";
	"#,
	r#"
	let InviteButton$Header = (e) => {
		let { text: e_text, extra: e_extra } = e;
		return (0, jsx_runtime.jsxs)(Components.FormTitle, {
			className: I.header,
			children: [e_text, e_extra],
		});
	};
	InviteButton$Header.displayName = "InviteButton.Header";
	"#
);

module_test!(
	display_name_def_prop,
	r#"
	function Q(e, t, n) {
		return (
			t in e
				? Object.defineProperty(e, t, { value: n, enumerable: !0, configurable: !0, writable: !0 })
				: (e[t] = n),
			e
		);
	}
	class en extends Store {
		initialize() {}
	}
	Q(en, "displayName", "NotificationStore");
	"#,
	r#"
	function _defineProperty(obj, key, value) {
		if (key in obj)
			Object.defineProperty(obj, key, {
				value: value,
				enumerable: true,
				configurable: true,
				writable: true,
			});
		else obj[key] = value;
		return obj;
	}
	class NotificationStore extends Store {
		initialize() {}
	}
	_defineProperty(NotificationStore, "displayName", "NotificationStore");
	"#
);
