// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename, isTrue } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _defineProperties babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    rename(path.scope.parent, path.node.id.name, "_defineProperties");
    rename(path.scope, path.node.id.name, "_defineProperties");
    rename(path.scope, path.node.params[0].name, "target");
    rename(path.scope, path.node.params[1].name, "object");
    return true;
  }
  return false;
};
