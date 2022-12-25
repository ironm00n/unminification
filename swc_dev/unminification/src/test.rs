use crate::TransformVisitor;
use swc_core::{
	common::{chain, Mark},
	ecma::{
		transforms::base::resolver,
		transforms::testing::test,
		visit::{as_folder, Fold},
	},
};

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
		var c = function(e) {
			return e && "undefined" != typeof Symbol && e.constructor === Symbol ? "symbol" : typeof e;
		};
		function f(e) {
			for(var t = 1; t < arguments.length; t++){
				var r = null != arguments[t] ? arguments[t] : {}, o = Object.keys(r);
				"function" == typeof Object.getOwnPropertySymbols && (o = o.concat(Object.getOwnPropertySymbols(r).filter(function(e) {
					return Object.getOwnPropertyDescriptor(r, e).enumerable;
				})));
				o.forEach(function(t) {
					n(e, t, r[t]);
				});
			}
			return e;
		}
		function a(e, t, r, n, o, u, c) {
			try {
				var f = e[u](c), a = f.value;
			} catch (l) {
				r(l);
				return;
			}
			f.done ? t(a) : Promise.resolve(a).then(n, o);
		}
		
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
			for(var index = 0, arr2 = new Array(len); index < len; index++)arr2[index] = arr[index];
			return arr2;
		}
		function _defineProperties(target, props) {
			for(var index = 0; index < props.length; index++){
				var descriptor = props[index];
				descriptor.enumerable = descriptor.enumerable || false;
				descriptor.configurable = true;
				"value" in descriptor && (descriptor.writable = true);
				Object.defineProperty(target, descriptor.key, descriptor);
			}
		}
		var _typeof = function(obj) {
			return obj && "undefined" != typeof Symbol && obj.constructor === Symbol ? "symbol" : typeof obj;
		};
		function _objectSpread(target) {
			for(var index = 1; index < arguments.length; index++){
				var source = null != arguments[index] ? arguments[index] : {}, ownKeys = Object.keys(source);
				"function" == typeof Object.getOwnPropertySymbols && (ownKeys = ownKeys.concat(Object.getOwnPropertySymbols(source).filter(function(sym) {
					return Object.getOwnPropertyDescriptor(source, sym).enumerable;
				})));
				ownKeys.forEach(function(key) {
					_defineProperty(target, key, source[key]);
				});
			}
			return target;
		}
		function _asyncGeneratorStep(gen, resolve, reject, _next, _throw, key, arg) {
			try {
				var info = gen[key](arg),
					value = info.value;
			} catch (error) {
				reject(error);
				return;
			}
			info.done ? resolve(value) : Promise.resolve(value).then(_next, _throw);
		}
	}}]);"#
);

test!(
	Default::default(),
	|_| tr(),
	module_mapping,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		0: (e, t, n) => {
			var a = n(667294),
				r = n(461061),
				v = n(785893),
				b = n(791462),
				c = n(173436),
				d = n(959797),
				z = n(294184),
				f = n.n(z);
		}
	}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		0: (module, exports, require) => {
			var React = require(667294),
				Constants = require(461061),
				jsx_runtime = require(785893),
				Dispatch = require(791462),
				DispatcherInstance = require(173436),
				LanguageThingy = require(959797),
				classnames = require(294184),
				classnames_default = require.n(classnames);
		}
	}]);"#
);
