// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _getPrototypeOf babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    t.isIdentifier(path.node.body.body[0].expression.right.alternate.body.body[0].argument.right.callee.property, {
      name: "getPrototypeOf",
    }) &&
    t.isReturnStatement(path.node.body.body[1]) &&
    t.isCallExpression(path.node.body.body[1].argument) &&
    path.node.body.body[1].argument.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[1].argument.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].argument.callee)
  ) {
    rename(path.scope.parent, path.node.id.name, "_getPrototypeOf");
    rename(path.scope, path.node.id.name, "_getPrototypeOf");
    rename(path.scope, path.node.params[0].name, "object");
    return true;
  }
  return false;
};
