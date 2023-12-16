// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _setPrototypeOf babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    rename(path.scope.parent, path.node.id.name, "_setPrototypeOf");
    rename(path.scope, path.node.id.name, "_setPrototypeOf");
    rename(path.scope, path.node.params[0].name, "object");
    rename(path.scope, path.node.params[1].name, "prototype");
    return true;
  }
  return false;
};
