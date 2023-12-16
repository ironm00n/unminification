use crate::TransformVisitor;
use swc_core::{
	common::{chain, Mark},
	ecma::{
		transforms::base::resolver,
		transforms::testing::test,
		visit::{as_folder, Fold},
	},
};

#[macro_export]
macro_rules! module_test {
	($test_name:ident, $input:expr, $expected:expr) => {
		swc_core::ecma::transforms::testing::test!(
			Default::default(),
			|_| $crate::test::tr(),
			$test_name,
			concat!("(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], { 0: (e, t, n) => {", $input, "}}]);"),
			concat!(
				"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], { 0: (module, exports, require) => {",
				$expected,
				"}}]);"
			)
		);
	};
}

#[allow(dead_code)]
pub fn tr() -> impl Fold {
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
	alt_module_params,
	r#"!(function () {
		var t,
			e,
			n = {
				404446: function (t, e, n) {}
			},
			r = {};
	})();"#,
	r#"!function () {
		var t,
			e,
			n = {
				404446: function (module, exports, require) {}
			},
			r = {};
	}();"#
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

		var key21;
		var g = { key2: "value2" };
		key21 = g.key2;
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
		function t(e, n) {
			t = Object.setPrototypeOf || function(e, t) {
				e.__proto__ = t;
				return e;
			};
			return t(e, n);
		}
		function n(e, t) {
			if (!(e instanceof t)) throw new TypeError("Cannot call a class as a function");
		}
		function r(e, t, n) {
			t in e ? Object.defineProperty(e, t, {
				value: n,
				enumerable: true,
				configurable: true,
				writable: true
			}) : e[t] = n;
			return e;
		}
		function o(e, t) {
			(null == t || t > e.length) && (t = e.length);
			for(var n = 0, r = new Array(t); n < t; n++)r[n] = e[n];
			return r;
		}
		function u(e, t) {
			for(var n = 0; n < t.length; n++){
				var r = t[n];
				r.enumerable = r.enumerable || false;
				r.configurable = true;
				"value" in r && (r.writable = true);
				Object.defineProperty(e, r.key, r);
			}
		}
		var c = function(e) {
			return e && "undefined" != typeof Symbol && e.constructor === Symbol ? "symbol" : typeof e;
		};
		function f(e) {
			for(var t = 1; t < arguments.length; t++){
				var n = null != arguments[t] ? arguments[t] : {}, o = Object.keys(n);
				"function" == typeof Object.getOwnPropertySymbols && (o = o.concat(Object.getOwnPropertySymbols(n).filter(function(e) {
					return Object.getOwnPropertyDescriptor(n, e).enumerable;
				})));
				o.forEach(function(t) {
					r(e, t, n[t]);
				});
			}
			return e;
		}
		function i(e, t, n, r, o, u, c) {
			try {
				var f = e[u](c), i = f.value;
			} catch (a) {
				n(a);
				return;
			}
			f.done ? t(i) : Promise.resolve(i).then(r, o);
		}
		function a(e) {
			if (undefined === e) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
			return e;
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
		function _assertThisInitialized(self) {
			if (undefined === self) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
			return self;
		}
	}}]);"#
);

test!(
	Default::default(),
	|_| tr(),
	module_mapping,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		0: (e, t, n) => {
			var a = n("884691"),
				r = n("49111"),
				v = n("37983"),
				c = n("913144"),
				d = n("782340"),
				z = n("414456"),
				f = n.n(z);
		}
	}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		0: (module, exports, require) => {
			var React = require("884691"),
				Constants = require("49111"),
				jsx_runtime = require("37983"),
				DispatcherInstance = require("913144"),
				LanguageThingy1 = require("782340"),
				classnames = require("414456"),
				classnames_default = require.n(classnames);
		}
	}]);"#
);

test!(
	Default::default(),
	|_| tr(),
	sequence_to_expression,
	r#"a = 1, b = 2;"#, // input
	r#"a = 1; b = 2;"#  // output
);

test!(
	Default::default(),
	|_| tr(),
	duplicate_key,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
			0: (e, t, n) => {
				var a = { foo: "bar" }, 
					b = { foo: "baz" };
				var c = a.foo, 
					d = b.foo;
			}
		}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
			0: (module, exports, require) => {
				var a = { foo: "bar" }, 
					b = { foo: "baz" };
				var foo = a.foo, 
					foo1 = b.foo;
			}
		}]);"#
);

test!(
	Default::default(),
	|_| tr(),
	_define_properties,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {0: (e, t, n) => {
			function l(e, t) {
				for (var n = 0; n < t.length; n++) {
					var r = t[n];
					(r.enumerable = r.enumerable || !1),
						(r.configurable = !0),
						"value" in r && (r.writable = !0),
						Object.defineProperty(e, r.key, r);
				}
			}
		}
	}]);"#,
	r#"(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([[], {
		0: (module, exports, require) => {
			function _defineProperties(target, props) {
				for (var index = 0; index < props.length; index++) {
					var descriptor = props[index];
					descriptor.enumerable = descriptor.enumerable || false;
					descriptor.configurable = true;
					"value" in descriptor && (descriptor.writable = true);
					Object.defineProperty(target, descriptor.key, descriptor);
				}
			}
		}
	}]);"#
);
