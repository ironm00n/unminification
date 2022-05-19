// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });

const t = require("@babel/types");
const {
  _arrayLikeToArray,
  _createRawReactElement,
  _defineProperties,
  _extends,
  _getPrototypeOf,
  _getRequireWildcardCache,
  _interopRequireDefault,
  _interopRequireWildcard,
  _isNativeReflectConstruct,
  _setPrototypeOf,
  _toConsumableArray,
  _wrapNativeSuper,
} = require("./functions/index.js");
const { rename } = require("./utils");

const c = {
  RESET: "\u001B[0m",
  BLACK: "\u001B[30m",
  RED: "\u001B[31m",
  GREEN: "\u001B[32m",
  YELLOW: "\u001B[33m",
  BLUE: "\u001B[34m",
  MAGENTA: "\u001B[35m",
  CYAN: "\u001B[36m",
  WHITE: "\u001B[37m",
  GRAY: "\u001B[90m",
  BRIGHT_RED: "\u001B[91m",
  BRIGHT_GREEN: "\u001B[92m",
  BRIGHT_YELLOW: "\u001B[93m",
  BRIGHT_BLUE: "\u001B[94m",
  BRIGHT_MAGENTA: "\u001B[95m",
  BRIGHT_CYAN: "\u001B[96m",
  BRIGHT_WHITE: "\u001B[97m",
};
exports.colors = c;

const log = false;
exports.log = log;

module.exports = function myCustomPlugin() {
  return {
    /**
     * @type {import('@babel/traverse').Visitor}
     */
    visitor: {
      UnaryExpression(path) {
        /* replace !0 with true and !1 with false */
        if (path.node.operator === "!" && path.node.argument.type === "NumericLiteral") {
          if (path.node.argument.value === 0) {
            if (log) console.log(`[${c.BRIGHT_CYAN}unbabel${c.RESET}] ${c.GRAY}!0${c.RESET} → ${c.GRAY}true${c.RESET}`);
            path.replaceWith(t.booleanLiteral(true));
          } else if (path.node.argument.value === 1) {
            if (log) console.log(`[${c.CYAN}unbabel${c.RESET}] ${c.GRAY}!1${c.RESET} → ${c.GRAY}false${c.RESET}`);
            path.replaceWith(t.booleanLiteral(false));
          }
        }

        if (
          t.isUnaryExpression(path.node, { operator: "void" }) &&
          t.isNumericLiteral(path.node.argument, { value: 0 })
        ) {
          if (log) console.log(`[${c.BLUE}unbabel${c.RESET}] ${c.GRAY}void 0${c.RESET} → ${c.GRAY}undefined${c.RESET}`);
          path.replaceWith(t.identifier("undefined"));
        }
      },

      FunctionDeclaration(path) {
        for (const func of [
          _arrayLikeToArray,
          _createRawReactElement,
          _defineProperties,
          _extends,
          _getPrototypeOf,
          _getRequireWildcardCache,
          _interopRequireDefault,
          _interopRequireWildcard,
          _isNativeReflectConstruct,
          _setPrototypeOf,
          _toConsumableArray,
          _wrapNativeSuper,
        ]) {
          const res = func.call(this, path);
          if (res) break;
        }
      },

      Function(path) {
        /* renames the module params to be (module, exports, require) */
        if (
          (t.isArrowFunctionExpression(path.node) || t.isFunctionExpression(path.node)) &&
          path.scope.parent.block.type === "Program"
        ) {
          for (let i = 0; i < path.node.params.length; i++) {
            const param = path.node.params[i];
            if (param.type !== "Identifier") continue;

            const map = {
              0: "module",
              1: "exports",
              2: "require",
            };
            const newName = i in map ? map[i] : param.name;
            rename(path.scope, param.name, newName);
          }
        }
      },

      VariableDeclaration(path) {
        for (const declaration of path.node.declarations) {
          if (!t.isIdentifier(declaration.id)) continue;

          /**
           * @param {t.VariableDeclarator} dec
           */
          const opt1 =
            t.isCallExpression(declaration.init) &&
            (t.isIdentifier(declaration.init.callee /* { name: "__importDefault" } */) ||
              t.isFunctionExpression(declaration.init.callee)) &&
            t.isCallExpression(declaration.init.arguments[0]) &&
            t.isIdentifier(declaration.init.arguments[0].callee, { name: "require" });

          if (
            opt1 ||
            (t.isCallExpression(declaration.init) && t.isIdentifier(declaration.init.callee, { name: "require" }))
          ) {
            const module = opt1 ? declaration.init["arguments"][0]["arguments"][0] : declaration.init["arguments"][0];
            if (!t.isNumericLiteral(module)) continue;

            const moduleMap = {
              723360: "MessageTypesConstants",
              636602: "DispatcherInstance",
              770348: "Constants",
              854641: "LanguageThingy",
              247001: "LanguageThingy2",
              496486: "lodash",
              667294: "React",
              577869: "HighlightJs",
              872243: "StickerSendabilityImport",
              828593: "UserSettingsActionCreators",
              923387: "GuildSettings",
              911506: "FormattingRegex",
              425916: "MaybeGuildUtils",
              783494: "StickerStuff",
              851757: "StickerUtils",
              726344: "StreamDirector",
              589261: "StreamTarget",
              645758: "TextComponent",
              19566: "ActiveJoinedThreadsStoreInstance",
              681835: "Logger",
              791548: "AlsoLogger",
              840433: "UserSettings",
            };

            const newName = module.value in moduleMap ? moduleMap[module.value] : declaration.id.name;
            rename(path.scope, declaration.id.name, newName);
          }
        }
      },

      MemberExpression(path) {
        if (
          t.isMemberExpression(path.node) &&
          t.isIdentifier(path.node.object, { name: "exports" }) &&
          t.isIdentifier(path.node.property) &&
          t.isAssignmentExpression(path.parent, { operator: "=" }) &&
          t.isIdentifier(path.parent.right) &&
          path.node.property.name !== "default"
        ) {
          rename(path.scope, path.parent.right.name, path.node.property.name);
        }
      },

      AssignmentExpression(path) {
        if (
          t.isAssignmentExpression(path.node, { operator: "=" }) &&
          t.isMemberExpression(path.node.left) &&
          t.isIdentifier(path.node.left.object) &&
          t.isIdentifier(path.node.left.property, { name: "displayName" }) &&
          t.isStringLiteral(path.node.right) &&
          /^([a-zA-Z_$][a-zA-Z\d_$]*)$/.test(path.node.right.value)
        ) {
          rename(path.scope, path.node.left.object.name, path.node.right.value);
        }
      },
    },
  };
};
