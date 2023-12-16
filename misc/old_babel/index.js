// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });

Error.stackTraceLimit = 10000000;

const { colors: c } = require("./colors.js");

const log = false;
exports.log = log;

const t = require("@babel/types");
const helperFunctions = require("./functions/index.js");
const { rename } = require("./utils.js");

const reserved = [
  "abstract",
  "arguments",
  "await",
  "boolean",
  "break",
  "byte",
  "case",
  "catch",
  "char",
  "class",
  "const",
  "continue",
  "debugger",
  "default",
  "delete",
  "do",
  "double",
  "else",
  "enum",
  "eval",
  "export",
  "extends",
  "false",
  "final",
  "finally",
  "float",
  "for",
  "function",
  "goto",
  "if",
  "implements",
  "import",
  "in",
  "instanceof",
  "int",
  "interface",
  "let",
  "long",
  "native",
  "new",
  "null",
  "package",
  "private",
  "protected",
  "public",
  "return",
  "short",
  "static",
  "super",
  "switch",
  "synchronized",
  "this",
  "throw",
  "throws",
  "transient",
  "true",
  "try",
  "typeof",
  "var",
  "void",
  "volatile",
  "while",
  "with",
  "yield",
];

exports.default = function myCustomPlugin() {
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
        for (const func of Object.values(helperFunctions)) {
          if (typeof func !== "function") continue;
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

          /* destructured vars */
          if (
            t.isMemberExpression(declaration.init) &&
            t.isIdentifier(declaration.init.object) &&
            t.isIdentifier(declaration.init.property) &&
            !declaration.init.computed &&
            !t.isForStatement(path.parent)
          ) {
            // console.dir(path);

            let newName = declaration.init.property.name;

            if (reserved.includes(newName)) {
              newName = `$${newName}`;
            }

            rename(path.scope, declaration.id.name, newName, { duplicates: true });
          }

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
              /* 723360: "MessageTypesConstants",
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
              198756: "GuildStageConstants",
              413577: "ExperimentUtils",
              86298: "ExperimentStoreImport",
              686524: "ExperimentsImport",
              398521: "ExperimentConstants",
              423046: "AuthenticationStoreInstance",
              441365: "BatchedStoreListener",
              // 479219: '',
              // 136166: '',
              56596: "Store",
              728429: "UserStoreInstance",
              71246: "Compare",
              530250: "Flex",
              211136: "SelectedChannelStoreInstance",
              864489: "Platform",
              772575: "Heading",
              308920: "Spyware",
              194322: "ModalManager",
              118915: "REST",
              956704: "LegacyExperimentStore",
              536211: "ActionsListenersStoresAndStates",
              294184: "__spread",
              956117: "ButtonUtils",
              60022: "Sentry",
              644263: "ChannelStoreInstance", */
              667294: "React",
              959797: "Language",
              791462: "Constants",
            };

            const newName = module.value in moduleMap ? moduleMap[module.value] : declaration.id.name;
            rename(path.scope, declaration.id.name, newName, { duplicates: true });
          }
        }
      },

      MemberExpression(path) {
        if (
          t.isMemberExpression(path.node) &&
          t.isIdentifier(path.node.object, { name: "exports" }) &&
          t.isIdentifier(path.node.property) &&
          t.isAssignmentExpression(path.parent, { operator: "=" }) &&
          t.isIdentifier(path.parent.right)
        ) {
          const newName = path.node.property.name === "default" ? "defaultExport" : path.node.property.name;

          rename(path.scope, path.parent.right.name, newName, { duplicates: true });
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

// (function wait() {
//   setTimeout(wait, 1000);
// })();
