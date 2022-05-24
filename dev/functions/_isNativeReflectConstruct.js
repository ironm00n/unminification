// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename, isFalse, isTrue } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _isNativeReflectConstruct babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    rename(path.scope.parent, path.node.id.name, "_isNativeReflectConstruct");
    rename(path.scope, path.node.id.name, "_isNativeReflectConstruct");
    return true;
  }
  return false;
};
