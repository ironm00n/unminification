(this.webpackChunkdiscord_app = this.webpackChunkdiscord_app || []).push([
  [2134325234],
  {
    492345234521596: (module, exports, require) => {
      // asyncGeneratorStep(gen, resolve, reject, _next, _throw, key, arg)
      function asyncGeneratorStep(gen, resolve, reject, _next, _throw, key, arg) {
        try {
          var info = gen[key](arg),
            value = info.value;
        } catch (error) {
          reject(error);
          return;
        }
        info.done ? resolve(value) : Promise.resolve(value).then(_next, _throw);
      } // _asyncToGenerator(fn)
      function _asyncToGenerator(fn) {
        return function () {
          var t = this,
            args = arguments;
          return new Promise(function (resolve, reject) {
            var gen = fn.apply(t, args);
            function _next(value) {
              asyncGeneratorStep(gen, resolve, reject, _next, _throw, "next", value);
            }
            function _throw(err) {
              asyncGeneratorStep(gen, resolve, reject, _next, _throw, "throw", err);
            }
            _next(undefined);
          });
        };
      }
      /*       var ReportNames,
        a = _interopRequireDefault(require(118915)),
        o = _interopRequireDefault(require(71636)),
        Constants = require(770348),
        e,
        r,
        n,
        i,
        u,
        l,
        t;

      function _interopRequireDefault(obj) {
        return obj && obj.__esModule ? obj : { default: obj };
      } */ /*       function f(e, t, r, n, a, o, l) {
        try {
          var i = e[o](l),
            u = i.value;
        } catch (e) {
          r(e);
          return;
        }
        i.done ? t(u) : Promise.resolve(u).then(n, a);
      } */ function asyncGeneratorStep(gen, resolve, reject, _next, _throw, key, arg) {
        try {
          var info = gen[key](arg),
            value = info.value;
        } catch (error) {
          reject(error);
          return;
        }
        info.done ? resolve(value) : Promise.resolve(value).then(_next, _throw);
      }
      function _asyncToGenerator(fn) {
        return function () {
          var t = this,
            r = arguments;
          return new Promise(function (resolve, reject) {
            var gen = fn.apply(t, r);
            function _next(value) {
              asyncGeneratorStep(gen, resolve, reject, _next, _throw, "next", value);
            }
            function _throw(err) {
              asyncGeneratorStep(gen, resolve, reject, _next, _throw, "throw", err);
            }
            _next(undefined);
          });
        };
      } // function y(e, t) {
      //   (null == t || t > e.length) && (t = e.length);
      //   for (var n = 0, r = new Array(t); n < t; n++) r[n] = e[n];
      //   return r;
      // }
      // _toConsumableArray
      function _getRequireWildcardCache(e) {
        return (
          // _arrayWithoutHoles
          (function (e) {
            if (Array.isArray(e)) return v(e);
          })(e) || // _iterableToArray
          (function (e) {
            if (("undefined" != typeof Symbol && null != e[Symbol.iterator]) || null != e["@@iterator"])
              return Array.from(e);
          })(e) || // _unsupportedIterableToArray
          (function (e, t) {
            if (!e) return;
            if ("string" == typeof e) return v(e, t);
            var n = Object.prototype.toString.call(e).slice(8, -1);
            "Object" === n && e.constructor && (n = e.constructor.name);
            if ("Map" === n || "Set" === n) return Array.from(e);
            if ("Arguments" === n || /^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$/.test(n)) return v(e, t);
          })(e) || // _nonIterableSpread
          (function () {
            throw new TypeError(
              "Invalid attempt to spread non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method."
            );
          })()
        );
      }
      function _interopRequireWildcard(obj, nodeInterop) {
        if (!nodeInterop && obj && obj.__esModule) return obj;
        if (null === obj || ("object" != typeof obj && "function" != typeof obj)) return { default: obj };
        var cache = k(nodeInterop);
        if (cache && cache.has(obj)) return cache.get(obj);
        var newObj = {},
          hasPropertyDescriptor = Object.defineProperty && Object.getOwnPropertyDescriptor;
        for (var key in obj)
          if ("default" !== key && Object.prototype.hasOwnProperty.call(obj, key)) {
            var desc = hasPropertyDescriptor ? Object.getOwnPropertyDescriptor(obj, key) : null;
            desc && (desc.get || desc.set) ? Object.defineProperty(newObj, key, desc) : (newObj[key] = obj[key]);
          }
        newObj.default = obj;
        cache && cache.set(obj, newObj);
        return newObj;
      }
      function _interopRequireDefault(obj) {
        return obj && obj.__esModule ? obj : { default: obj };
      }
      _interopRequireDefault(e(441143));
      const testTrue = true;
      const testFalse = false;
      const testUndefined = undefined;
      var REACT_ELEMENT_TYPE;
      (x = _interopRequireDefault(e(441143))),
        (z = _interopRequireDefault(e(730381))),
        (dot = e(723360)),
        (u = _interopRequireDefault(e(616213))),
        (l = _interopRequireDefault(e(709403))),
        (s = _interopRequireDefault(e(415275))),
        (_asyncToGenerator = _interopRequireDefault(e(786345))),
        (_setPrototypeOf = e(81069)),
        (_asyncToGenerator = e(506309)),
        (asyncGeneratorStep = _interopRequireDefault(e(614293))),
        (_getRequireWildcardCache = e(192751)),
        (_asyncToGenerator = e(192110)),
        (A = e(819235)),
        (T = e(894826)),
        (_createRawReactElement = _interopRequireDefault(e(644263))),
        (asyncGeneratorStep = _interopRequireDefault(e(689389))),
        (v = _interopRequireDefault(e(663303))),
        (C = _interopRequireDefault(e(728429))),
        (E = e(65621)),
        (O = e(484278)),
        (UserActivityActionsContainer = e(770348)),
        (g = e(397769)),
        (N = _interopRequireDefault(e(247001)));
      exports.FeedItemInteractionType = r;
      function _createRawReactElement(type, props, key, children) {
        REACT_ELEMENT_TYPE ||
          (REACT_ELEMENT_TYPE = ("function" == typeof Symbol && Symbol.for && Symbol.for("react.element")) || 60103);
        var a = type && type.defaultProps,
          o = arguments.length - 3;
        if ((props || 0 === o || (props = { children: undefined }), 1 === o)) props.children = children;
        else if (o > 1) {
          for (var l = new Array(o), u = 0; u < o; u++) l[u] = arguments[u + 3];
          props.children = l;
        }
        if (props && a) for (var d in a) undefined === props[d] && (props[d] = a[d]);
        else props || (props = a || {});
        return {
          $$typeof: REACT_ELEMENT_TYPE,
          type: type,
          key: undefined === key ? null : "" + key,
          ref: null,
          props: props,
          _owner: null,
        };
      }
      function UserActivityActionsContainer(e) {
        var type = e.type,
          source = e.source,
          activity = e.activity,
          applicationStream = e.applicationStream,
          user = e.user,
          guildId = e.guildId,
          channelId = e.channelId,
          onAction = e.onAction,
          isEmbedded = e.isEmbedded,
          d = undefined === isEmbedded ? (0, l.default)(activity) : isEmbedded;
        return _createRawReactElement(u.default, {
          className: (0, h.getClass)(g.default, "actions", type),
          type: type,
          source: source,
          activity: activity,
          applicationStream: applicationStream,
          user: user,
          guildId: guildId,
          look: _asyncToGenerator.default.Looks.FILLED,
          color: _asyncToGenerator.default.Colors.PRIMARY,
          channelId: channelId,
          onAction: onAction,
          isEmbedded: d,
        });
      }
      UserActivityActionsContainer.displayName = "UserActivityActionsContainer";
      function _extends() {
        _extends =
          Object.assign ||
          function (e) {
            for (var t = 1; t < arguments.length; t++) {
              var r = arguments[t];
              for (var n in r) Object.prototype.hasOwnProperty.call(r, n) && (e[n] = r[n]);
            }
            return e;
          };
        return _extends.apply(this, arguments);
      }
      function _interopRequireWildcard(obj, nodeInterop) {
        if (!nodeInterop && obj && obj.__esModule) return obj;
        if (null === obj || ("object" != typeof obj && "function" != typeof obj)) return { default: obj };
        var cache = k(nodeInterop);
        if (cache && cache.has(obj)) return cache.get(obj);
        var newObj = {},
          hasPropertyDescriptor = Object.defineProperty && Object.getOwnPropertyDescriptor;
        for (var key in obj)
          if ("default" !== key && Object.prototype.hasOwnProperty.call(obj, key)) {
            var desc = hasPropertyDescriptor ? Object.getOwnPropertyDescriptor(obj, key) : null;
            desc && (desc.get || desc.set) ? Object.defineProperty(newObj, key, desc) : (newObj[key] = obj[key]);
          }
        newObj.default = obj;
        cache && cache.set(obj, newObj);
        return newObj;
      }
      a = (function (e, t) {})(require(667294));
      function _setPrototypeOf(object, prototype) {
        _setPrototypeOf =
          Object.setPrototypeOf ||
          function (e, t) {
            e.__proto__ = t;
            return e;
          };
        return _setPrototypeOf(object, prototype);
      } // _isNativeReflectConstruct()
      function _isNativeReflectConstruct() {
        if ("undefined" == typeof Reflect || !Reflect.construct) return false;
        if (Reflect.construct.sham) return false;
        if ("function" == typeof Proxy) return true;
        try {
          Boolean.prototype.valueOf.call(Reflect.construct(Boolean, [], function () {}));
          return true;
        } catch (e) {
          return false;
        }
      } // _getPrototypeOf(object)
      function _getPrototypeOf(object) {
        _getPrototypeOf = Object.setPrototypeOf
          ? Object.getPrototypeOf
          : function (e) {
              return e.__proto__ || Object.getPrototypeOf(e);
            };
        return _getPrototypeOf(object);
      } // todo: _wrapNativeSuper(Class)
      // function sadkljfhalsdkjfh(e) {
      //   var t = "function" == typeof Map ? new Map() : void 0;
      //   sadkljfhalsdkjfh = function (e) {
      //     if (null === e || !((r = e), -1 !== Function.toString.call(r).indexOf("[native code]"))) return e;
      //     var r;
      //     if ("function" != typeof e) throw new TypeError("Super expression must either be null or a function");
      //     if (void 0 !== t) {
      //       if (t.has(e)) return t.get(e);
      //       t.set(e, n);
      //     }
      //     function n() {
      //       return d(e, arguments, dsakjlhasdkjl(this).constructor);
      //     }
      //     n.prototype = Object.create(e.prototype, {
      //       constructor: {
      //         value: n,
      //         enumerable: !1,
      //         writable: !0,
      //         configurable: !0,
      //       },
      //     });
      //     return v(n, e);
      //   };
      //   return sadkljfhalsdkjfh(e);
      // }
      // _defineProperties(target, props)
      function _defineProperties(target, object) {
        for (var r = 0; r < object.length; r++) {
          var n = object[r];
          n.enumerable = n.enumerable || false;
          n.configurable = true;
          "value" in n && (n.writable = true);
          Object.defineProperty(target, n.key, n);
        }
      } // _getRequireWildcardCache(nodeInterop)
      function _getRequireWildcardCache(nodeInterop) {
        if ("function" != typeof WeakMap) return null;
        var cacheBabelInterop = new WeakMap(),
          cacheNodeInterop = new WeakMap();
        return (_getRequireWildcardCache = function (nodeInterop) {
          return nodeInterop ? cacheNodeInterop : cacheBabelInterop;
        })(nodeInterop);
      }
    },
  },
]);
var a = b[indexed];
var dot = d.dot;
const arr = [];
for (var i = arguments.length; false; );
