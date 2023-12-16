// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const assert = require("assert");
const { rename, isUndefined, isFalse, isTrue } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _wrapNativeSuper babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 1 &&
    path.node.body.body.length === 3 &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIdentifier(path.node.id) &&
    t.isVariableDeclaration(path.node.body.body[0]) &&
    path.node.body.body[0].declarations.length === 1 &&
    t.isVariableDeclarator(path.node.body.body[0].declarations[0]) &&
    t.isConditionalExpression(path.node.body.body[0].declarations[0].init) &&
    t.isIdentifier(path.node.body.body[0].declarations[0].id) &&
    isUndefined(path.node.body.body[0].declarations[0].init.alternate) &&
    t.isNewExpression(path.node.body.body[0].declarations[0].init.consequent) &&
    t.isIdentifier(path.node.body.body[0].declarations[0].init.consequent.callee, { name: "Map" }) &&
    t.isBinaryExpression(path.node.body.body[0].declarations[0].init.test, { operator: "==" }) &&
    t.isStringLiteral(path.node.body.body[0].declarations[0].init.test.left, { value: "function" }) &&
    t.isUnaryExpression(path.node.body.body[0].declarations[0].init.test.right, { operator: "typeof" }) &&
    t.isIdentifier(path.node.body.body[0].declarations[0].init.test.right.argument, { name: "Map" }) &&
    t.isExpressionStatement(path.node.body.body[1]) &&
    t.isAssignmentExpression(path.node.body.body[1].expression, { operator: "=" }) &&
    t.isIdentifier(path.node.body.body[1].expression.left, { name: path.node.id.name }) &&
    t.isFunctionExpression(path.node.body.body[1].expression.right) &&
    path.node.body.body[1].expression.right.body.body.length === 7 &&
    t.isIfStatement(path.node.body.body[1].expression.right.body.body[0]) &&
    t.isReturnStatement(path.node.body.body[1].expression.right.body.body[0].consequent) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[0].consequent.argument) &&
    t.isLogicalExpression(path.node.body.body[1].expression.right.body.body[0].test, { operator: "||" }) &&
    t.isBinaryExpression(path.node.body.body[1].expression.right.body.body[0].test.left, { operator: "===" }) &&
    t.isNullLiteral(path.node.body.body[1].expression.right.body.body[0].test.left.left) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[0].test.left.right) &&
    t.isUnaryExpression(path.node.body.body[1].expression.right.body.body[0].test.right, { operator: "!" }) &&
    t.isSequenceExpression(path.node.body.body[1].expression.right.body.body[0].test.right.argument) &&
    path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions.length === 2 &&
    t.isAssignmentExpression(path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[0], {
      operator: "=",
    }) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[0].left) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[0].right) &&
    t.isBinaryExpression(path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1], {
      operator: "!==",
    }) &&
    t.isUnaryExpression(path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].left, {
      operator: "-",
    }) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right) &&
    path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.arguments.length ===
      1 &&
    t.isStringLiteral(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.arguments[0],
      { value: "[native code]" }
    ) &&
    t.isMemberExpression(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee
    ) &&
    t.isCallExpression(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object
    ) &&
    path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object
      .arguments.length === 1 &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object
        .arguments[0]
    ) &&
    t.isMemberExpression(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object.callee
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object.callee
        .property,
      { name: "call" }
    ) &&
    t.isMemberExpression(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object.callee
        .object
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object.callee
        .object.property,
      { name: "toString" }
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.object.callee
        .object.object,
      { name: "Function" }
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[0].test.right.argument.expressions[1].right.callee.property,
      { name: "indexOf" }
    ) &&
    t.isVariableDeclaration(path.node.body.body[1].expression.right.body.body[1]) &&
    path.node.body.body[1].expression.right.body.body[1].declarations.length === 1 &&
    path.node.body.body[1].expression.right.body.body[1].declarations[0].init === null &&
    t.isIfStatement(path.node.body.body[1].expression.right.body.body[2]) &&
    t.isThrowStatement(path.node.body.body[1].expression.right.body.body[2].consequent) &&
    t.isNewExpression(path.node.body.body[1].expression.right.body.body[2].consequent.argument) &&
    path.node.body.body[1].expression.right.body.body[2].consequent.argument.arguments.length === 1 &&
    t.isStringLiteral(path.node.body.body[1].expression.right.body.body[2].consequent.argument.arguments[0], {
      value: "Super expression must either be null or a function",
    }) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[2].consequent.argument.callee, {
      name: "TypeError",
    }) &&
    t.isBinaryExpression(path.node.body.body[1].expression.right.body.body[2].test, { operator: "!=" }) &&
    t.isStringLiteral(path.node.body.body[1].expression.right.body.body[2].test.left, { value: "function" }) &&
    t.isUnaryExpression(path.node.body.body[1].expression.right.body.body[2].test.right, { operator: "typeof" }) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[2].test.right.argument) &&
    t.isIfStatement(path.node.body.body[1].expression.right.body.body[3]) &&
    t.isBlockStatement(path.node.body.body[1].expression.right.body.body[3].consequent) &&
    path.node.body.body[1].expression.right.body.body[3].consequent.body.length === 2 &&
    t.isIfStatement(path.node.body.body[1].expression.right.body.body[3].consequent.body[0]) &&
    t.isReturnStatement(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent.argument) &&
    path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent.argument.arguments.length ===
      1 &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent.argument.arguments[0]
    ) &&
    t.isMemberExpression(
      path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent.argument.callee
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent.argument.callee.object
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[3].consequent.body[0].consequent.argument.callee.property,
      { name: "get" }
    ) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].test) &&
    path.node.body.body[1].expression.right.body.body[3].consequent.body[0].test.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].test.arguments[0]) &&
    t.isMemberExpression(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].test.callee) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].test.callee.object) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[0].test.callee.property, {
      name: "has",
    }) &&
    t.isExpressionStatement(path.node.body.body[1].expression.right.body.body[3].consequent.body[1]) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression) &&
    path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression.arguments.length === 2 &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression.arguments[1]) &&
    t.isMemberExpression(path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression.callee) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression.callee.object) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].consequent.body[1].expression.callee.property, {
      name: "set",
    }) &&
    t.isBinaryExpression(path.node.body.body[1].expression.right.body.body[3].test, { operator: "!==" }) &&
    isUndefined(path.node.body.body[1].expression.right.body.body[3].test.left) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[3].test.right) &&
    t.isFunctionDeclaration(path.node.body.body[1].expression.right.body.body[4]) &&
    t.isBlockStatement(path.node.body.body[1].expression.right.body.body[4].body) &&
    path.node.body.body[1].expression.right.body.body[4].body.body.length === 1 &&
    t.isReturnStatement(path.node.body.body[1].expression.right.body.body[4].body.body[0]) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[4].body.body[0].argument) &&
    path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments.length === 3 &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[1]) &&
    t.isMemberExpression(path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[2]) &&
    t.isCallExpression(
      path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[2].object
    ) &&
    path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[2].object.arguments.length ===
      1 &&
    t.isThisExpression(
      path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[2].object.arguments[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[2].object.callee
    ) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.arguments[2].property, {
      name: "constructor",
    }) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[4].body.body[0].argument.callee) &&
    path.node.body.body[1].expression.right.body.body[4].params.length === 0 &&
    t.isExpressionStatement(path.node.body.body[1].expression.right.body.body[5]) &&
    t.isAssignmentExpression(path.node.body.body[1].expression.right.body.body[5].expression, { operator: "=" }) &&
    t.isMemberExpression(path.node.body.body[1].expression.right.body.body[5].expression.left) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[5].expression.left.object) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[5].expression.left.property, {
      name: "prototype",
    }) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[5].expression.right) &&
    path.node.body.body[1].expression.right.body.body[5].expression.right.arguments.length === 2 &&
    t.isMemberExpression(path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[0].object) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[0].property, {
      name: "prototype",
    }) &&
    t.isObjectExpression(path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1]) &&
    path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties.length === 1 &&
    t.isObjectProperty(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].key,
      { name: "constructor" }
    ) &&
    t.isObjectExpression(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
    ) &&
    path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value.properties
      .length === 4 &&
    t.isObjectProperty(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[0].key,
      { name: "value" }
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[0].value
    ) &&
    t.isObjectProperty(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[1]
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[1].key,
      { name: "enumerable" }
    ) &&
    isFalse(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[1].value
    ) &&
    t.isObjectProperty(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[2]
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[2].key,
      { name: "writable" }
    ) &&
    isTrue(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[2].value
    ) &&
    t.isObjectProperty(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[3]
    ) &&
    t.isIdentifier(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[3].key,
      { name: "configurable" }
    ) &&
    isTrue(
      path.node.body.body[1].expression.right.body.body[5].expression.right.arguments[1].properties[0].value
        .properties[3].value
    ) &&
    t.isMemberExpression(path.node.body.body[1].expression.right.body.body[5].expression.right.callee) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[5].expression.right.callee.object, {
      name: "Object",
    }) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[5].expression.right.callee.property, {
      name: "create",
    }) &&
    t.isReturnStatement(path.node.body.body[1].expression.right.body.body[6]) &&
    t.isCallExpression(path.node.body.body[1].expression.right.body.body[6].argument) &&
    path.node.body.body[1].expression.right.body.body[6].argument.arguments.length === 2 &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[6].argument.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[6].argument.arguments[1]) &&
    t.isIdentifier(path.node.body.body[1].expression.right.body.body[6].argument.callee) &&
    path.node.body.body[1].expression.right.params.length === 1 &&
    t.isIdentifier(path.node.body.body[1].expression.right.params[0]) &&
    t.isReturnStatement(path.node.body.body[2]) &&
    t.isCallExpression(path.node.body.body[2].argument) &&
    path.node.body.body[2].argument.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[2].argument.arguments[0]) &&
    t.isIdentifier(path.node.body.body[2].argument.callee)
  ) {
    rename(path.scope.parent, path.node.id.name, "_wrapNativeSuper");
    rename(path.scope, path.node.id.name, "_wrapNativeSuper");
    rename(path.scope, path.node.params[0].name, "Class");
    rename(path.scope, path.node.body.body[0].declarations[0].id.name, "_cache");

    path.scope.traverse(
      path.node.body.body[1].expression,
      {
        FunctionExpression(path) {
          if (
            !path.node.id?.name &&
            t.isFunctionExpression(path.node) &&
            path.node.params.length === 1 &&
            t.isIdentifier(path.node.params[0]) &&
            t.isFunctionDeclaration(path.node.body.body[4])
          ) {
            rename(path.scope, path.node.params[0].name, "Class");
            rename(path.scope, path.node.body.body[4].id.name, "Wrapper");
          }
        },
      },
      this
    );
    return true;
  }
  return false;
};
