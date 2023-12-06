// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _extends babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    t.isLogicalExpression(path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression, {
      operator: "&&",
    }) &&
    t.isCallExpression(path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left) &&
    path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.arguments.length ===
      2 &&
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
      path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object.object
    ) &&
    t.isIdentifier(
      path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object.object
        .object,
      { name: "Object" }
    ) &&
    t.isIdentifier(
      path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object.object
        .property,
      { name: "prototype" }
    ) &&
    t.isIdentifier(
      path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.object
        .property,
      { name: "hasOwnProperty" }
    ) &&
    t.isIdentifier(
      path.node.body.body[0].expression.right.right.body.body[0].body.body[1].body.expression.left.callee.property,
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
    // rename(path.scope.parent, path.node.id.name, "_extends");
    rename(path.scope, path.node.id.name, "_extends");
    return true;
  }
  return false;
};
