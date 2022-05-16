// @ts-check
const t = require("@babel/types");
const RESET = "\u001B[0m",
  BLACK = "\u001B[30m",
  RED = "\u001B[31m",
  GREEN = "\u001B[32m",
  YELLOW = "\u001B[33m",
  BLUE = "\u001B[34m",
  MAGENTA = "\u001B[35m",
  CYAN = "\u001B[36m",
  WHITE = "\u001B[37m",
  GRAY = "\u001B[90m",
  BRIGHT_RED = "\u001B[91m",
  BRIGHT_GREEN = "\u001B[92m",
  BRIGHT_YELLOW = "\u001B[93m",
  BRIGHT_BLUE = "\u001B[94m",
  BRIGHT_MAGENTA = "\u001B[95m",
  BRIGHT_CYAN = "\u001B[96m",
  BRIGHT_WHITE = "\u001B[97m";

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
            // console.log(`[${BRIGHT_CYAN}unbabel${RESET}] ${GRAY}!0${RESET} → ${GRAY}true${RESET}`);
            path.replaceWith(t.booleanLiteral(true));
          } else if (path.node.argument.value === 1) {
            // console.log(`[${CYAN}unbabel${RESET}] ${GRAY}!1${RESET} → ${GRAY}false${RESET}`);
            path.replaceWith(t.booleanLiteral(false));
          }
        }

        if (
          t.isUnaryExpression(path.node, { operator: "void" }) &&
          t.isNumericLiteral(path.node.argument, { value: 0 })
        ) {
          // console.log(`[${BLUE}unbabel${RESET}] ${GRAY}void 0${RESET} → ${GRAY}undefined${RESET}`);
          path.replaceWith(t.identifier("undefined"));
        }
      },

      FunctionDeclaration(path) {
        /* renames the ts generated __importDefault function */
        if (
          path.node.params.length === 1 &&
          path.node.body.body.length === 1 &&
          t.isReturnStatement(path.node.body.body[0]) &&
          t.isConditionalExpression(path.node.body.body[0].argument) &&
          t.isLogicalExpression(path.node.body.body[0].argument.test, { operator: "&&" }) &&
          t.isObjectExpression(path.node.body.body[0].argument.alternate) &&
          path.node.body.body[0].argument.alternate.properties.length === 1 &&
          t.isObjectProperty(path.node.body.body[0].argument.alternate.properties[0]) &&
          t.isIdentifier(path.node.body.body[0].argument.alternate.properties[0].key, { name: "default" }) &&
          t.isIdentifier(path.node.params[0]) &&
          t.isIdentifier(path.node.body.body[0].argument.consequent, { name: path.node.params[0].name }) &&
          t.isIdentifier(path.node.body.body[0].argument.test.left, { name: path.node.params[0].name })
        ) {
          rename(path.scope.parent, path.node.id.name, "__importDefault");
          rename(path.scope, path.node.params[0].name, "mod");
        }

        /* renames the ts generated __importStar helper function */
        if (
          path.node.body.body.length === 9 &&
          path.node.params.length === 2 &&
          t.isIdentifier(path.node.params[0]) &&
          t.isIdentifier(path.node.params[1]) &&
          t.isIfStatement(path.node.body.body[0]) &&
          t.isReturnStatement(path.node.body.body[0].consequent) &&
          t.isIdentifier(path.node.body.body[0].consequent.argument) &&
          t.isLogicalExpression(path.node.body.body[0].test, { operator: "&&" }) &&
          t.isLogicalExpression(path.node.body.body[0].test.left, { operator: "&&" }) &&
          t.isUnaryExpression(path.node.body.body[0].test.left.left, { operator: "!" }) &&
          t.isIdentifier(path.node.body.body[0].test.left.left.argument) &&
          t.isIdentifier(path.node.body.body[0].test.left.right) &&
          t.isMemberExpression(path.node.body.body[0].test.right) &&
          t.isIdentifier(path.node.body.body[0].test.right.object) &&
          t.isIdentifier(path.node.body.body[0].test.right.property, { name: "__esModule" }) &&
          t.isIfStatement(path.node.body.body[1]) &&
          t.isReturnStatement(path.node.body.body[1].consequent) &&
          t.isObjectExpression(path.node.body.body[1].consequent.argument) &&
          path.node.body.body[1].consequent.argument.properties.length === 1 &&
          t.isObjectProperty(path.node.body.body[1].consequent.argument.properties[0]) &&
          t.isIdentifier(path.node.body.body[1].consequent.argument.properties[0].key, { name: "default" }) &&
          t.isLogicalExpression(path.node.body.body[1].test, { operator: "||" }) &&
          t.isBinaryExpression(path.node.body.body[1].test.left, { operator: "===" }) &&
          t.isNullLiteral(path.node.body.body[1].test.left.left) &&
          t.isIdentifier(path.node.body.body[1].test.left.right) &&
          t.isLogicalExpression(path.node.body.body[1].test.right, { operator: "&&" }) &&
          t.isBinaryExpression(path.node.body.body[1].test.right.left, { operator: "!=" }) &&
          t.isStringLiteral(path.node.body.body[1].test.right.left.left, { value: "object" }) &&
          t.isUnaryExpression(path.node.body.body[1].test.right.left.right, { operator: "typeof" }) &&
          t.isIdentifier(path.node.body.body[1].test.right.left.right.argument) &&
          t.isVariableDeclaration(path.node.body.body[2]) &&
          t.isCallExpression(path.node.body.body[2].declarations[0].init) &&
          path.node.body.body[2].declarations[0].init.arguments.length === 1 &&
          t.isIdentifier(path.node.body.body[2].declarations[0].init.arguments[0]) &&
          t.isIdentifier(path.node.body.body[2].declarations[0].init.callee) &&
          t.isIfStatement(path.node.body.body[3]) &&
          t.isReturnStatement(path.node.body.body[3].consequent) &&
          t.isCallExpression(path.node.body.body[3].consequent.argument) &&
          path.node.body.body[3].consequent.argument.arguments.length === 1 &&
          t.isIdentifier(path.node.body.body[3].consequent.argument.arguments[0]) &&
          t.isMemberExpression(path.node.body.body[3].consequent.argument.callee) &&
          t.isIdentifier(path.node.body.body[3].consequent.argument.callee.object) &&
          t.isIdentifier(path.node.body.body[3].consequent.argument.callee.property, { name: "get" }) &&
          t.isLogicalExpression(path.node.body.body[3].test, { operator: "&&" }) &&
          t.isIdentifier(path.node.body.body[3].test.left) &&
          t.isCallExpression(path.node.body.body[3].test.right) &&
          t.isMemberExpression(path.node.body.body[3].test.right.callee) &&
          t.isIdentifier(path.node.body.body[3].test.right.callee.object) &&
          t.isIdentifier(path.node.body.body[3].test.right.callee.property, { name: "has" }) &&
          t.isVariableDeclaration(path.node.body.body[4]) &&
          path.node.body.body[4].declarations.length === 2 &&
          t.isVariableDeclarator(path.node.body.body[4].declarations[0]) &&
          t.isObjectExpression(path.node.body.body[4].declarations[0].init) &&
          t.isLogicalExpression(path.node.body.body[4].declarations[1].init, { operator: "&&" }) &&
          t.isMemberExpression(path.node.body.body[4].declarations[1].init.left) &&
          t.isIdentifier(path.node.body.body[4].declarations[1].init.left.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[4].declarations[1].init.left.property, { name: "defineProperty" }) &&
          t.isMemberExpression(path.node.body.body[4].declarations[1].init.right) &&
          t.isIdentifier(path.node.body.body[4].declarations[1].init.right.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[4].declarations[1].init.right.property, {
            name: "getOwnPropertyDescriptor",
          }) &&
          t.isForInStatement(path.node.body.body[5]) &&
          t.isIfStatement(path.node.body.body[5].body) &&
          t.isBlockStatement(path.node.body.body[5].body.consequent) &&
          path.node.body.body[5].body.consequent.body.length === 2 &&
          t.isVariableDeclaration(path.node.body.body[5].body.consequent.body[0]) &&
          t.isExpressionStatement(path.node.body.body[5].body.consequent.body[1]) &&
          t.isLogicalExpression(path.node.body.body[5].body.test, { operator: "&&" }) &&
          t.isBinaryExpression(path.node.body.body[5].body.test.left, { operator: "!==" }) &&
          t.isStringLiteral(path.node.body.body[5].body.test.left.left, { value: "default" }) &&
          t.isIdentifier(path.node.body.body[5].body.test.left.right) &&
          t.isCallExpression(path.node.body.body[5].body.test.right) &&
          path.node.body.body[5].body.test.right.arguments.length === 2 &&
          t.isIdentifier(path.node.body.body[5].body.test.right.arguments[0]) &&
          t.isIdentifier(path.node.body.body[5].body.test.right.arguments[1]) &&
          t.isMemberExpression(path.node.body.body[5].body.test.right.callee) &&
          t.isMemberExpression(path.node.body.body[5].body.test.right.callee.object) &&
          t.isMemberExpression(path.node.body.body[5].body.test.right.callee.object.object) &&
          t.isIdentifier(path.node.body.body[5].body.test.right.callee.object.object.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[5].body.test.right.callee.object.object.property, { name: "prototype" }) &&
          t.isIdentifier(path.node.body.body[5].body.test.right.callee.object.property, { name: "hasOwnProperty" }) &&
          t.isIdentifier(path.node.body.body[5].body.test.right.callee.property, { name: "call" }) &&
          t.isVariableDeclaration(path.node.body.body[5].left) &&
          path.node.body.body[5].left.declarations.length === 1 &&
          t.isIdentifier(path.node.body.body[5].right) &&
          t.isExpressionStatement(path.node.body.body[6]) &&
          t.isAssignmentExpression(path.node.body.body[6].expression, { operator: "=" }) &&
          t.isMemberExpression(path.node.body.body[6].expression.left) &&
          t.isIdentifier(path.node.body.body[6].expression.left.object) &&
          t.isIdentifier(path.node.body.body[6].expression.left.property, { name: "default" }) &&
          t.isIdentifier(path.node.body.body[6].expression.right) &&
          t.isExpressionStatement(path.node.body.body[7]) &&
          t.isLogicalExpression(path.node.body.body[7].expression, { operator: "&&" }) &&
          t.isIdentifier(path.node.body.body[7].expression.left) &&
          t.isCallExpression(path.node.body.body[7].expression.right) &&
          t.isMemberExpression(path.node.body.body[7].expression.right.callee) &&
          t.isIdentifier(path.node.body.body[7].expression.right.callee.object) &&
          t.isIdentifier(path.node.body.body[7].expression.right.callee.property, { name: "set" }) &&
          path.node.body.body[7].expression.right.arguments.length === 2 &&
          t.isIdentifier(path.node.body.body[7].expression.right.arguments[0]) &&
          t.isIdentifier(path.node.body.body[7].expression.right.arguments[1]) &&
          t.isReturnStatement(path.node.body.body[8]) &&
          t.isIdentifier(path.node.body.body[8].argument)
        ) {
          rename(path.scope, path.node.id.name, "__importStar");
          rename(path.scope, path.node.params[0].name, "mod");
          rename(path.scope, path.node.params[1].name, "idk");
        }

        /* renames the _createRawReactElement function */
        if (
          path.node.params.length === 4 &&
          t.isIdentifier(path.node.params[0]) &&
          t.isIdentifier(path.node.params[1]) &&
          t.isIdentifier(path.node.params[2]) &&
          t.isIdentifier(path.node.params[3]) &&
          path.node.body.type === "BlockStatement" &&
          path.node.body.body?.length === 5 &&
          t.isExpressionStatement(path.node.body.body[0]) &&
          t.isLogicalExpression(path.node.body.body[0].expression, { operator: "||" }) &&
          t.isIdentifier(path.node.body.body[0].expression.left) &&
          t.isVariableDeclaration(path.node.body.body[1], { kind: "var" }) &&
          path.node.body.body[1].declarations.length === 2 &&
          t.isVariableDeclarator(path.node.body.body[1].declarations[0]) &&
          t.isVariableDeclarator(path.node.body.body[1].declarations[1]) &&
          t.isIfStatement(path.node.body.body[2]) &&
          t.isSequenceExpression(path.node.body.body[2].test) &&
          path.node.body.body[2].test.expressions.length === 2 &&
          t.isLogicalExpression(path.node.body.body[2].test.expressions[0], { operator: "||" }) &&
          t.isBinaryExpression(path.node.body.body[2].test.expressions[1], { operator: "===" }) &&
          t.isIfStatement(path.node.body.body[3]) &&
          t.isLogicalExpression(path.node.body.body[3].test, { operator: "&&" }) &&
          t.isIdentifier(path.node.body.body[3].test.left) &&
          t.isIdentifier(path.node.body.body[3].test.right) &&
          t.isReturnStatement(path.node.body.body[4]) &&
          t.isObjectExpression(path.node.body.body[4].argument) &&
          t.isObjectProperty(path.node.body.body[4].argument.properties[0]) &&
          t.isIdentifier(path.node.body.body[4].argument.properties[0].key, { name: "$$typeof" }) &&
          t.isObjectProperty(path.node.body.body[4].argument.properties[1]) &&
          t.isIdentifier(path.node.body.body[4].argument.properties[1].key, { name: "type" }) &&
          t.isObjectProperty(path.node.body.body[4].argument.properties[2]) &&
          t.isIdentifier(path.node.body.body[4].argument.properties[2].key, { name: "key" }) &&
          t.isObjectProperty(path.node.body.body[4].argument.properties[3]) &&
          t.isIdentifier(path.node.body.body[4].argument.properties[3].key, { name: "ref" }) &&
          t.isObjectProperty(path.node.body.body[4].argument.properties[4]) &&
          t.isIdentifier(path.node.body.body[4].argument.properties[4].key, { name: "props" }) &&
          t.isObjectProperty(path.node.body.body[4].argument.properties[5]) &&
          t.isIdentifier(path.node.body.body[4].argument.properties[5].key, { name: "_owner" })
        ) {
          rename(path.scope, path.node.id.name, "_createRawReactElement");
          rename(path.scope, path.node.params[0].name, "type");
          rename(path.scope, path.node.params[1].name, "props");
          rename(path.scope, path.node.params[2].name, "key");
          rename(path.scope, path.node.params[3].name, "children");
          rename(path.scope, path.node.body.body[0].expression.left.name, "REACT_ELEMENT_TYPE");
        }

        /* renames the _extends babel helper function */
        if (
          t.isFunctionDeclaration(path.node) &&
          t.isBlockStatement(path.node.body) &&
          path.node.body.body.length === 2 &&
          t.isExpressionStatement(path.node.body.body[0]) &&
          t.isAssignmentExpression(path.node.body.body[0].expression, { operator: "=" }) &&
          t.isIdentifier(path.node.body.body[0].expression.left) &&
          t.isLogicalExpression(path.node.body.body[0].expression.right, { operator: "||" }) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.left) &&
          t.isIdentifier(path.node.body.body[0].expression.right.left.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[0].expression.right.left.property, { name: "assign" }) &&
          t.isFunctionExpression(path.node.body.body[0].expression.right.right) &&
          t.isBlockStatement(path.node.body.body[0].expression.right.right.body) &&
          path.node.body.body[0].expression.right.right.body.body.length === 2 &&
          t.isForStatement(path.node.body.body[0].expression.right.right.body.body[0]) &&
          t.isBlockStatement(path.node.body.body[0].expression.right.right.body.body[0].body) &&
          path.node.body.body[0].expression.right.right.body.body[0].body.body.length === 2 &&
          t.isVariableDeclaration(path.node.body.body[0].expression.right.right.body.body[0].body.body[0], {
            kind: "var",
          }) &&
          path.node.body.body[0].expression.right.right.body.body[0].body.body[0].declarations.length === 1 &&
          t.isMemberExpression(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[0].declarations[0].init
          ) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[0].declarations[0].init.object,
            { name: "arguments" }
          ) &&
          t.isForInStatement(path.node.body.body[0].expression.right.right.body.body[0].body.body[1]) &&
          t.isExpressionStatement(path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body) &&
          t.isLogicalExpression(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression,
            { operator: "&&" }
          ) &&
          t.isCallExpression(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left
          ) &&
          path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.arguments
            .length === 2 &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.arguments[0]
          ) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.arguments[1]
          ) &&
          t.isMemberExpression(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee
          ) &&
          t.isMemberExpression(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object
          ) &&
          t.isMemberExpression(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object
              .object
          ) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object
              .object.object,
            { name: "Object" }
          ) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object
              .object.property,
            { name: "prototype" }
          ) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object
              .property,
            { name: "hasOwnProperty" }
          ) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee
              .property,
            { name: "call" }
          ) &&
          t.isReturnStatement(path.node.body.body[1]) &&
          t.isCallExpression(path.node.body.body[1].argument) &&
          path.node.body.body[1].argument.arguments.length === 2 &&
          t.isThisExpression(path.node.body.body[1].argument.arguments[0]) &&
          t.isIdentifier(path.node.body.body[1].argument.arguments[1], { name: "arguments" }) &&
          t.isMemberExpression(path.node.body.body[1].argument.callee) &&
          t.isIdentifier(path.node.body.body[1].argument.callee.object, { name: path.node.id.name }) &&
          t.isIdentifier(path.node.body.body[1].argument.callee.property, { name: "apply" }) &&
          path.node.body.body[0].expression.right.right.params.length === 1 &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.params[0])
        ) {
          rename(path.scope, path.node.id.name, "_extends");
        }

        /* renames the _setPrototypeOf babel helper function */
        if (
          t.isFunctionDeclaration(path.node, { async: false, generator: false }) &&
          path.node.body.body.length === 2 &&
          t.isExpressionStatement(path.node.body.body[0]) &&
          t.isAssignmentExpression(path.node.body.body[0].expression, { operator: "=" }) &&
          t.isIdentifier(path.node.body.body[0].expression.left) &&
          t.isLogicalExpression(path.node.body.body[0].expression.right, { operator: "||" }) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.left) &&
          t.isIdentifier(path.node.body.body[0].expression.right.left.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[0].expression.right.left.property, { name: "setPrototypeOf" }) &&
          t.isFunctionExpression(path.node.body.body[0].expression.right.right) &&
          path.node.body.body[0].expression.right.right.params.length === 2 &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.params[0]) &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.params[1]) &&
          path.node.body.body[0].expression.right.right.body.body.length === 2 &&
          t.isExpressionStatement(path.node.body.body[0].expression.right.right.body.body[0]) &&
          t.isAssignmentExpression(path.node.body.body[0].expression.right.right.body.body[0].expression, {
            operator: "=",
          }) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.right.body.body[0].expression.left) &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.body.body[0].expression.left.object) &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.body.body[0].expression.left.property, {
            name: "__proto__",
          }) &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.body.body[0].expression.right) &&
          t.isReturnStatement(path.node.body.body[0].expression.right.right.body.body[1]) &&
          t.isIdentifier(path.node.body.body[0].expression.right.right.body.body[1].argument) &&
          t.isReturnStatement(path.node.body.body[1]) &&
          t.isCallExpression(path.node.body.body[1].argument) &&
          path.node.body.body[1].argument.arguments.length === 2 &&
          t.isIdentifier(path.node.body.body[1].argument.arguments[0]) &&
          t.isIdentifier(path.node.body.body[1].argument.arguments[1]) &&
          t.isIdentifier(path.node.body.body[1].argument.callee) &&
          path.node.params.length === 2 &&
          t.isIdentifier(path.node.params[0]) &&
          t.isIdentifier(path.node.params[1])
        ) {
          rename(path.scope, path.node.id.name, "_setPrototypeOf");
          rename(path.scope, path.node.params[0].name, "object");
          rename(path.scope, path.node.params[1].name, "prototype");
        }

        /* renames the _isNativeReflectConstruct babel helper function */
        if (
          t.isFunctionDeclaration(path.node, { async: false, generator: false }) &&
          path.node.body.body.length === 4 &&
          t.isIfStatement(path.node.body.body[0]) &&
          t.isLogicalExpression(path.node.body.body[0].test, { operator: "||" }) &&
          t.isBinaryExpression(path.node.body.body[0].test.left, { operator: "==" }) &&
          t.isStringLiteral(path.node.body.body[0].test.left.left, { value: "undefined" }) &&
          t.isUnaryExpression(path.node.body.body[0].test.left.right, { operator: "typeof" }) &&
          t.isUnaryExpression(path.node.body.body[0].test.right, { operator: "!" }) &&
          t.isMemberExpression(path.node.body.body[0].test.right.argument) &&
          t.isIdentifier(path.node.body.body[0].test.right.argument.object, { name: "Reflect" }) &&
          t.isIdentifier(path.node.body.body[0].test.right.argument.property, { name: "construct" }) &&
          t.isReturnStatement(path.node.body.body[0].consequent) &&
          isFalse(path.node.body.body[0].consequent.argument) &&
          t.isIfStatement(path.node.body.body[1]) &&
          t.isMemberExpression(path.node.body.body[1].test) &&
          t.isMemberExpression(path.node.body.body[1].test.object) &&
          t.isIdentifier(path.node.body.body[1].test.object.object, { name: "Reflect" }) &&
          t.isIdentifier(path.node.body.body[1].test.object.property, { name: "construct" }) &&
          t.isIdentifier(path.node.body.body[1].test.property, { name: "sham" }) &&
          t.isReturnStatement(path.node.body.body[1].consequent) &&
          isFalse(path.node.body.body[1].consequent.argument) &&
          t.isIfStatement(path.node.body.body[2]) &&
          t.isBinaryExpression(path.node.body.body[2].test, { operator: "==" }) &&
          t.isStringLiteral(path.node.body.body[2].test.left, { value: "function" }) &&
          t.isUnaryExpression(path.node.body.body[2].test.right, { operator: "typeof" }) &&
          t.isIdentifier(path.node.body.body[2].test.right.argument, { name: "Proxy" }) &&
          t.isReturnStatement(path.node.body.body[2].consequent) &&
          isTrue(path.node.body.body[2].consequent.argument) &&
          t.isTryStatement(path.node.body.body[3]) &&
          t.isCatchClause(path.node.body.body[3].handler) &&
          path.node.body.body[3].handler.body.body.length === 1 &&
          t.isReturnStatement(path.node.body.body[3].handler.body.body[0]) &&
          isFalse(path.node.body.body[3].handler.body.body[0].argument) &&
          t.isBlockStatement(path.node.body.body[3].block) &&
          path.node.body.body[3].block.body.length === 2 &&
          t.isExpressionStatement(path.node.body.body[3].block.body[0]) &&
          t.isCallExpression(path.node.body.body[3].block.body[0].expression) &&
          path.node.body.body[3].block.body[0].expression.arguments.length === 1 &&
          t.isCallExpression(path.node.body.body[3].block.body[0].expression.arguments[0]) &&
          path.node.body.body[3].block.body[0].expression.arguments[0].arguments.length === 3 &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.arguments[0].arguments[0], {
            name: "Boolean",
          }) &&
          t.isArrayExpression(path.node.body.body[3].block.body[0].expression.arguments[0].arguments[1]) &&
          t.isFunctionExpression(path.node.body.body[3].block.body[0].expression.arguments[0].arguments[2], {
            async: false,
            generator: false,
          }) &&
          path.node.body.body[3].block.body[0].expression.arguments[0].arguments[2].body.body.length === 0 &&
          path.node.body.body[3].block.body[0].expression.arguments[0].arguments[2].params.length === 0 &&
          t.isMemberExpression(path.node.body.body[3].block.body[0].expression.arguments[0].callee) &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.arguments[0].callee.object, {
            name: "Reflect",
          }) &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.arguments[0].callee.property, {
            name: "construct",
          }) &&
          t.isMemberExpression(path.node.body.body[3].block.body[0].expression.callee) &&
          t.isMemberExpression(path.node.body.body[3].block.body[0].expression.callee.object) &&
          t.isMemberExpression(path.node.body.body[3].block.body[0].expression.callee.object.object) &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.callee.object.object.object, {
            name: "Boolean",
          }) &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.callee.object.object.property, {
            name: "prototype",
          }) &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.callee.object.property, { name: "valueOf" }) &&
          t.isIdentifier(path.node.body.body[3].block.body[0].expression.callee.property, { name: "call" }) &&
          t.isReturnStatement(path.node.body.body[3].block.body[1]) &&
          isTrue(path.node.body.body[3].block.body[1].argument)
        ) {
          rename(path.scope, path.node.id.name, "_isNativeReflectConstruct");
        }

        /* renames the _getPrototypeOf babel helper function */
        if (
          path.node.params.length === 1 &&
          t.isIdentifier(path.node.params[0]) &&
          path.node.body.body.length === 2 &&
          t.isExpressionStatement(path.node.body.body[0]) &&
          t.isAssignmentExpression(path.node.body.body[0].expression, { operator: "=" }) &&
          t.isIdentifier(path.node.body.body[0].expression.left) &&
          t.isConditionalExpression(path.node.body.body[0].expression.right) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.test) &&
          t.isIdentifier(path.node.body.body[0].expression.right.test.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[0].expression.right.test.property, { name: "setPrototypeOf" }) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.consequent) &&
          t.isIdentifier(path.node.body.body[0].expression.right.consequent.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[0].expression.right.consequent.property, { name: "getPrototypeOf" }) &&
          t.isFunctionExpression(path.node.body.body[0].expression.right.alternate) &&
          path.node.body.body[0].expression.right.alternate.params.length === 1 &&
          path.node.body.body[0].expression.right.alternate.body.body.length === 1 &&
          t.isReturnStatement(path.node.body.body[0].expression.right.alternate.body.body[0]) &&
          t.isLogicalExpression(path.node.body.body[0].expression.right.alternate.body.body[0].argument, {
            operator: "||",
          }) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.alternate.body.body[0].argument.left) &&
          t.isIdentifier(path.node.body.body[0].expression.right.alternate.body.body[0].argument.left.object) &&
          t.isIdentifier(path.node.body.body[0].expression.right.alternate.body.body[0].argument.left.property, {
            name: "__proto__",
          }) &&
          t.isCallExpression(path.node.body.body[0].expression.right.alternate.body.body[0].argument.right) &&
          path.node.body.body[0].expression.right.alternate.body.body[0].argument.right.arguments.length === 1 &&
          t.isIdentifier(path.node.body.body[0].expression.right.alternate.body.body[0].argument.right.arguments[0]) &&
          t.isMemberExpression(path.node.body.body[0].expression.right.alternate.body.body[0].argument.right.callee) &&
          t.isIdentifier(path.node.body.body[0].expression.right.alternate.body.body[0].argument.right.callee.object, {
            name: "Object",
          }) &&
          t.isIdentifier(
            path.node.body.body[0].expression.right.alternate.body.body[0].argument.right.callee.property,
            { name: "getPrototypeOf" }
          ) &&
          t.isReturnStatement(path.node.body.body[1]) &&
          t.isCallExpression(path.node.body.body[1].argument) &&
          path.node.body.body[1].argument.arguments.length === 1 &&
          t.isIdentifier(path.node.body.body[1].argument.arguments[0]) &&
          t.isIdentifier(path.node.body.body[1].argument.callee)
        ) {
          rename(path.scope, path.node.id.name, "_getPrototypeOf");
          rename(path.scope, path.node.params[0].name, "object");
        }

        /* renames the _defineProperties babel helper function */
        if (
          path.node.params.length === 2 &&
          t.isIdentifier(path.node.params[0]) &&
          t.isIdentifier(path.node.params[1]) &&
          path.node.body.body.length === 1 &&
          t.isForStatement(path.node.body.body[0]) &&
          t.isBlockStatement(path.node.body.body[0].body) &&
          path.node.body.body[0].body.body.length === 5 &&
          t.isVariableDeclaration(path.node.body.body[0].body.body[0]) &&
          path.node.body.body[0].body.body[0].declarations.length === 1 &&
          t.isVariableDeclarator(path.node.body.body[0].body.body[0].declarations[0]) &&
          t.isMemberExpression(path.node.body.body[0].body.body[0].declarations[0].init) &&
          t.isIdentifier(path.node.body.body[0].body.body[0].declarations[0].init.object) &&
          t.isIdentifier(path.node.body.body[0].body.body[0].declarations[0].init.property) &&
          t.isExpressionStatement(path.node.body.body[0].body.body[1]) &&
          t.isAssignmentExpression(path.node.body.body[0].body.body[1].expression, { operator: "=" }) &&
          t.isMemberExpression(path.node.body.body[0].body.body[1].expression.left) &&
          t.isIdentifier(path.node.body.body[0].body.body[1].expression.left.object) &&
          t.isIdentifier(path.node.body.body[0].body.body[1].expression.left.property, { name: "enumerable" }) &&
          t.isExpressionStatement(path.node.body.body[0].body.body[2]) &&
          t.isAssignmentExpression(path.node.body.body[0].body.body[2].expression, { operator: "=" }) &&
          t.isMemberExpression(path.node.body.body[0].body.body[2].expression.left) &&
          t.isIdentifier(path.node.body.body[0].body.body[2].expression.left.object) &&
          t.isIdentifier(path.node.body.body[0].body.body[2].expression.left.property, { name: "configurable" }) &&
          isTrue(path.node.body.body[0].body.body[2].expression.right) &&
          t.isExpressionStatement(path.node.body.body[0].body.body[3]) &&
          t.isLogicalExpression(path.node.body.body[0].body.body[3].expression, { operator: "&&" }) &&
          t.isBinaryExpression(path.node.body.body[0].body.body[3].expression.left, { operator: "in" }) &&
          t.isStringLiteral(path.node.body.body[0].body.body[3].expression.left.left, { value: "value" }) &&
          t.isIdentifier(path.node.body.body[0].body.body[3].expression.left.right) &&
          t.isExpressionStatement(path.node.body.body[0].body.body[4]) &&
          t.isCallExpression(path.node.body.body[0].body.body[4].expression) &&
          path.node.body.body[0].body.body[4].expression.arguments.length === 3 &&
          t.isIdentifier(path.node.body.body[0].body.body[4].expression.arguments[0]) &&
          t.isMemberExpression(path.node.body.body[0].body.body[4].expression.arguments[1]) &&
          t.isIdentifier(path.node.body.body[0].body.body[4].expression.arguments[1].object) &&
          t.isIdentifier(path.node.body.body[0].body.body[4].expression.arguments[1].property, { name: "key" }) &&
          t.isIdentifier(path.node.body.body[0].body.body[4].expression.arguments[2]) &&
          t.isMemberExpression(path.node.body.body[0].body.body[4].expression.callee) &&
          t.isIdentifier(path.node.body.body[0].body.body[4].expression.callee.object, { name: "Object" }) &&
          t.isIdentifier(path.node.body.body[0].body.body[4].expression.callee.property, { name: "defineProperty" }) &&
          t.isVariableDeclaration(path.node.body.body[0].init) &&
          path.node.body.body[0].init.declarations.length === 1 &&
          t.isVariableDeclarator(path.node.body.body[0].init.declarations[0]) &&
          t.isNumericLiteral(path.node.body.body[0].init.declarations[0].init, { value: 0 }) &&
          t.isBinaryExpression(path.node.body.body[0].test, { operator: "<" }) &&
          t.isIdentifier(path.node.body.body[0].test.left) &&
          t.isMemberExpression(path.node.body.body[0].test.right) &&
          t.isIdentifier(path.node.body.body[0].test.right.object) &&
          t.isIdentifier(path.node.body.body[0].test.right.property, { name: "length" }) &&
          t.isUpdateExpression(path.node.body.body[0].update, { operator: "++" }) &&
          t.isIdentifier(path.node.body.body[0].update.argument)
        ) {
          rename(path.scope, path.node.id.name, "_defineProperties");
          rename(path.scope, path.node.params[0].name, "target");
          rename(path.scope, path.node.params[1].name, "object");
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
            const newName = (() => {
              switch (i) {
                case 0:
                  return "module";
                case 1:
                  return "exports";
                case 2:
                  return "require";
                default:
                  return param.name;
              }
            })();

            rename(path.scope, param.name, newName);
          }
        }
      },

      VariableDeclaration(path) {
        // console.dir(path);
        for (const declaration of path.node.declarations) {
          if (!t.isIdentifier(declaration.id)) continue;

          if (
            (t.isCallExpression(declaration.init) &&
              (t.isIdentifier(declaration.init.callee /* { name: "__importDefault" } */) ||
                t.isFunctionExpression(declaration.init.callee)) &&
              t.isCallExpression(declaration.init.arguments[0]) &&
              t.isIdentifier(declaration.init.arguments[0].callee, { name: "require" })) ||
            (t.isCallExpression(declaration.init) && t.isIdentifier(declaration.init.callee, { name: "require" })) /* ||
            (t.isIdentifier(declaration.id) &&
              declaration.init === null &&
              t.isBlockStatement(path.parent) &&
              path.parent.body.find(
                (node) =>
                  t.isExpressionStatement(node) &&
                  t.isAssignmentExpression(node.expression, { operator: "=" }) &&
                  node.expression
              )) */
          ) {
            const module =
              t.isCallExpression(declaration.init) &&
              t.isIdentifier(declaration.init.callee /* { name: "__importDefault" } */) &&
              t.isCallExpression(declaration.init.arguments[0]) &&
              t.isIdentifier(declaration.init.arguments[0].callee, { name: "require" })
                ? declaration.init.arguments[0]["arguments"][0]
                : declaration.init.arguments[0];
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

/**
 * Rename a variable in the scope
 * @param {import('@babel/traverse').Scope} scope
 * @param {string} oldName
 * @param {string} newName
 * @param {import('@babel/traverse').Node} [block]
 */
function rename(scope, oldName, newName, block) {
  if (oldName === newName) return;
  while (newName in scope.bindings) {
    newName += "_";
  }
  // console.log(`[${BRIGHT_BLUE}rename${RESET}] ${GRAY}${oldName}${RESET} → ${GRAY}${newName}${RESET}`);
  if (block) scope.rename(oldName, newName, block);
  else scope.rename(oldName, newName);
}

/**
 * Checks if a value is false
 * @param {t.Expression} expression
 * @returns {expression is t.BooleanLiteral|t.UnaryExpression}
 */
function isFalse(expression) {
  return (
    t.isLiteral(expression, { value: false }) ||
    (t.isUnaryExpression(expression, { operator: "!" }) && t.isNumericLiteral(expression.argument, { value: 1 }))
  );
}

/**
 * Checks if a value is true
 * @param {t.Expression} expression
 * @returns {expression is t.BooleanLiteral|t.UnaryExpression}
 */
function isTrue(expression) {
  return (
    t.isLiteral(expression, { value: true }) ||
    (t.isUnaryExpression(expression, { operator: "!" }) && t.isNumericLiteral(expression.argument, { value: 0 }))
  );
}
