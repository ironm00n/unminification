use crate::TransformWebpackVisitor;
use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
	visit::{VisitMut, VisitMutWith},
};

pub(crate) mod _array_like_to_array;
pub(crate) mod _assert_this_initialized;
pub(crate) mod _async_generator_step;
pub(crate) mod _class_call_check;
pub(crate) mod _define_properties;
pub(crate) mod _define_property;
pub(crate) mod _get_prototype_of;
pub(crate) mod _object_spread;
pub(crate) mod _set_prototype_of;
pub(crate) mod _typeof;

#[macro_export]
macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		if $self.rename.contains_key(&$to_rename.to_id()) {
			if $self.rename.get(&$to_rename.to_id()).unwrap().to_string() != $new_name.to_string() {
				println!(
					"\x1b[93m[{}] already renamed {} to {} (tried {})\x1b[0m",
					$thing,
					$to_rename.sym.to_string(),
					$self.rename.get(&$to_rename.to_id()).unwrap().to_string(),
					JsWord::from($new_name)
				);
			}
		} else {
			add_to_rename_self!($self, $thing, $to_rename, $new_name, true);
		}
	};

	// ignore check
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident, true) => {
		println!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), JsWord::from($new_name));
		$self.rename.insert($to_rename.to_id(), JsWord::from($new_name));
	};
}

#[macro_export]
/// Matches an expression that can optionally be wrapped in parentheses.
macro_rules! opt_paren {
	($match:pat_param) => {
		box Expr::Paren(ParenExpr { expr: $match, .. }) | $match
	};
}

#[macro_export]
macro_rules! ident_eq {
	($a:ident, $b:ident) => {
		$a.to_id() == $b.to_id()
	};

	($js_word:ident, $name:literal) => {
		$js_word.sym.to_string() == $name
	};
}

#[macro_export]
macro_rules! word_eq {
	($js_word:ident, $name:literal) => {
		$js_word.to_string() == $name
	};
}

#[macro_export]
macro_rules! is_true {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: true, .. }))
			| Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
				..
			})
	};
}

#[macro_export]
macro_rules! is_false {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: false, .. }))
			| Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: 1.0, .. })),
				..
			})
	};
}

#[macro_export]
macro_rules! is_undefined {
	() => {
		Expr::Ident(Ident { sym: js_word!("undefined"), .. })
			| Expr::Unary(UnaryExpr {
				op: op!("void"),
				arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
				..
			})
	};
}

impl TransformWebpackVisitor<'_, '_> {
	fn handle_fn_decl(&mut self, e: &mut FnDecl) {
		if self._array_like_to_array(e) {
			return;
		}
		if self._class_call_check(e) {
			return;
		}
		if self._define_properties(e) {
			return;
		}
		if self._define_property(e) {
			return;
		}
		if self._get_prototype_of(e) {
			return;
		}
		if self._set_prototype_of(e) {
			return;
		}
		if self._object_spread(e) {
			return;
		}
		if self._async_generator_step(e) {
			return;
		}
		if self._assert_this_initialized(e) {
			return;
		}
	}

	fn handle_var_fn(&mut self, e: &mut VarDeclarator) {
		if self._typeof(e) {
			return;
		}
	}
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
				left: PatOrExpr::Pat(box Pat::Ident(BindingIdent { id: ref to_rename, .. })),
				right: box Expr::Member(MemberExpr {
					obj: box Expr::Ident(_) | box Expr::This(_),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}),
				..
			}) if sym_prop_name.to_string() != "undefined" && sym_prop_name.to_string() != "null" && to_rename.sym.to_string().len() < 3 => {
				add_to_rename!("destructure-assign", to_rename, sym_prop_name);
			}
			_ => {}
		}
	}

	#[allow(illegal_floating_point_literal_pattern)]
	fn visit_mut_var_declarator(&mut self, e: &mut VarDeclarator) {
		e.visit_mut_children_with(self);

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
				add_to_rename_self!(self, "destructure-var", to_rename, sym_prop_name);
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

			// ex. `var React = require(667294)`
			VarDeclarator {
				name: Pat::Ident(to_rename),
				init: Option::Some(box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Ident(callee)), // require
					args,
					..
				})),
				..
			} if self.ids.len() == 3 && callee.to_id() == self.ids[2] && args.len() == 1 => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Lit(Lit::Num(Number { value, .. })),
					spread: Option::None,
				}] => {
					let mod_name = match value {
						// ordered by usage as of 12/23/2022
						667294.0 => Option::Some("React"),
						461061.0 => Option::Some("Constants"),
						785893.0 => Option::Some("jsx_runtime"),
						791462.0 => Option::Some("Dispatch"),
						173436.0 => Option::Some("DispatcherInstance"),
						959797.0 => Option::Some("LanguageThingy"),
						294184.0 => Option::Some("classnames"),
						496486.0 => Option::Some("lodash"),
						859023.0 => Option::Some("UserStore"),
						356004.0 => Option::Some("ChannelStore"),
						240243.0 => Option::None, // todo: figure out what this is
						653772.0 => Option::Some("GuildStore"),
						335366.0 => Option::None, // todo: figure out what this is
						489992.0 => Option::None, // todo: figure out what this is
						730381.0 => Option::Some("moment"),
						932847.0 => Option::Some("AnalyticsUtils"),
						675860.0 => Option::Some("REST"),
						897576.0 => Option::None, // todo: figure out what this is - generator stuff
						631134.0 => Option::Some("AuthenticationStore"),
						629590.0 => Option::None, // todo: figure out what this is
						441143.0 => Option::Some("invariant"),
						757987.0 => Option::Some("Tooltip"),
						191940.0 => Option::Some("Styling"), // not sure what to call this

						776319.0 => Option::Some("ClipboardUtils"),
						_ => Option::None,
					};

					if let Option::Some(new_name) = mod_name {
						add_to_rename_self!(self, "require", to_rename, new_name);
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
			} if self.ids.len() == 3 && callee_obj.to_id() == self.ids[2] && args.len() == 1 && ident_eq!(callee_prop, "n") => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(import),
					spread: Option::None,
				}] => {
					if let Some(import_rename) = self.rename.get(&import.to_id()) {
						let new_name = &JsWord::from(format!("{}_default", import_rename));
						add_to_rename_self!(self, "require-n", to_rename, new_name);
					}
				}
				_ => {}
			},
			_ => {}
		}
	}

	fn visit_mut_fn_decl(&mut self, e: &mut FnDecl) {
		e.visit_mut_children_with(self);

		self.handle_fn_decl(e);
	}
}
