#![feature(box_patterns)]

// TODO: replace nested if let statements with chained if let statements once they become stable

use swc_core::{
	common::{chain, collections::AHashMap, Mark, DUMMY_SP},
	ecma::{
		ast::*,
		atoms::{js_word, JsWord},
		transforms::base::{hygiene::rename, resolver},
		transforms::testing::test,
		visit::{as_folder, Fold, FoldWith, VisitMut, VisitMutWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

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

#[macro_export]
macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		if $self.rename.contains_key(&$to_rename.to_id()) {
			if $self.rename.get(&$to_rename.to_id()).unwrap().to_string() != $new_name.to_string() {
				println!(
					"\x1b[93m[{}] already renamed {} to {} (tied {})\x1b[0m",
					$thing,
					$to_rename.sym.to_string(),
					$self.rename.get(&$to_rename.to_id()).unwrap().to_string(),
					JsWord::from($new_name)
				);
			}
		} else {
			println!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), JsWord::from($new_name));
			$self.rename.insert($to_rename.to_id(), JsWord::from($new_name));
		}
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
macro_rules! any_true {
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
macro_rules! any_false {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: false, .. }))
			| Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: 1.0, .. })),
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
			_ => {}
		}
	}

	fn visit_mut_fn_decl(&mut self, e: &mut FnDecl) {
		e.visit_mut_children_with(self);

		self.handle_fn_decl(e);
	}
}

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
	program.fold_with(&mut as_folder(TransformVisitor))
}

#[allow(dead_code)]
fn tr() -> impl Fold {
	chain!(resolver(Mark::new(), Mark::new(), false), as_folder(TransformVisitor))
}

test!(
	Default::default(),
	|_| tr(),
	expand_true,
	r#"!0;"#,   // input
	r#"true;"#  // output
);

test!(
	Default::default(),
	|_| tr(),
	expand_false,
	r#"!1;"#,    // input
	r#"false;"#  // output
);

test!(
	Default::default(),
	|_| tr(),
	expand_undefined,
	r#"void 0;"#,    // input
	r#"undefined;"#  // output
);

test!(
	Default::default(),
	|_| tr(),
	expand_infinity,
	r#"1 / 0; -1 / 0;"#,      // input
	r#"Infinity; -Infinity"#  // output
);

test!(
	Default::default(),
	|_| tr(),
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
	|_| tr(),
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
	|_| tr(),
	renaming_in_module,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], { 0: (module, exports, require) => {
		var a = require(123);
		exports.SuperCoolExport = a;

		function b() {}
		b.displayName = "SuperCoolComponent";

		var c = { key: "value" };
		var d = c.key, e = this.key2;

		var f;
		var g = { key2: "value2" };
		f = g.key2;
	}}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], { 0: (module, exports, require) => {
		var SuperCoolExport = require(123);
		exports.SuperCoolExport = SuperCoolExport;

		function SuperCoolComponent() {}
		SuperCoolComponent.displayName = "SuperCoolComponent";

		var c = { key: "value" };
		var key = c.key, key2 = this.key2;

		var key2;
		var g = { key2: "value2" };
		key2 = g.key2;
	}}]);"#
);

test!(
	Default::default(),
	|_| tr(),
	rename_helpers,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], { 0: (module, exports, require) => {
		function e(t) {
			e = Object.setPrototypeOf ? Object.getPrototypeOf : function(e) {
				return e.__proto__ || Object.getPrototypeOf(e);
			};
			return e(t);
		}
		function t(e, r) {
			t = Object.setPrototypeOf || function(e, t) {
				e.__proto__ = t;
				return e;
			};
			return t(e, r);
		}
		function r(e, t) {
			if (!(e instanceof t)) throw new TypeError("Cannot call a class as a function");
		}
		function n(e, t, r) {
			t in e ? Object.defineProperty(e, t, {
				value: r,
				enumerable: true,
				configurable: true,
				writable: true
			}) : e[t] = r;
			return e;
		}
		function o(e, t) {
			(null == t || t > e.length) && (t = e.length);
			for(var r = 0, n = new Array(t); r < t; r++)n[r] = e[r];
			return n;
		}
		function u(e, t) {
			for(var r = 0; r < t.length; r++){
				var n = t[r];
				n.enumerable = n.enumerable || false;
				n.configurable = true;
				"value" in n && (n.writable = true);
				Object.defineProperty(e, n.key, n);
			}
		}
		var f = function(e) {
			return e && "undefined" != typeof Symbol && e.constructor === Symbol ? "symbol" : typeof e;
		};
	}}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], { 0: (module, exports, require) => {
		function _getPrototypeOf(obj) {
			_getPrototypeOf = Object.setPrototypeOf ? Object.getPrototypeOf : function(obj) {
				return obj.__proto__ || Object.getPrototypeOf(obj);
			};
			return _getPrototypeOf(obj);
		}
		function _setPrototypeOf(obj, proto) {
			_setPrototypeOf = Object.setPrototypeOf || function(obj, proto) {
				obj.__proto__ = proto;
				return obj;
			};
			return _setPrototypeOf(obj, proto);
		}
		function _classCallCheck(instance, Constructor) {
			if (!(instance instanceof Constructor)) throw new TypeError("Cannot call a class as a function");
		}
		function _defineProperty(obj, key, value) {
			key in obj ? Object.defineProperty(obj, key, {
				value: value,
				enumerable: true,
				configurable: true,
				writable: true
			}) : obj[key] = value;
			return obj;
		}
		function _arrayLikeToArray(arr, len) {
			(null == len || len > arr.length) && (len = arr.length);
			for (var index = 0, arr2 = new Array(len); index < len; index++) arr2[index] = arr[index];
			return arr2;
		}
		function _defineProperties(target, props) {
			for (var index = 0; index < props.length; index++) {
				var descriptor = props[index];
				descriptor.enumerable = descriptor.enumerable || false;
				descriptor.configurable = true;
				"value" in descriptor && (descriptor.writable = true);
				Object.defineProperty(target, descriptor.key, descriptor);
			}
		}
		var _typeof = function (obj) {
			return obj && "undefined" != typeof Symbol && obj.constructor === Symbol ? "symbol" : typeof obj;
		};
	}}]);"#
);
