// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _arrayLikeToArray babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 2 &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIdentifier(path.node.params[1]) &&
    t.isIdentifier(path.node.id) &&
    path.node.body.body.length === 3 &&
    t.isExpressionStatement(path.node.body.body[0]) &&
    t.isLogicalExpression(path.node.body.body[0].expression, { operator: "&&" }) &&
    t.isLogicalExpression(path.node.body.body[0].expression.left, { operator: "||" }) &&
    t.isBinaryExpression(path.node.body.body[0].expression.left.left, { operator: "==" }) &&
    t.isNullLiteral(path.node.body.body[0].expression.left.left.left) &&
    t.isIdentifier(path.node.body.body[0].expression.left.left.right, { name: path.node.params[1].name }) &&
    t.isBinaryExpression(path.node.body.body[0].expression.left.right, { operator: ">" }) &&
    t.isIdentifier(path.node.body.body[0].expression.left.right.left, { name: path.node.params[1].name }) &&
    t.isMemberExpression(path.node.body.body[0].expression.left.right.right, { computed: false }) &&
    t.isIdentifier(path.node.body.body[0].expression.left.right.right.object, { name: path.node.params[0].name }) &&
    t.isIdentifier(path.node.body.body[0].expression.left.right.right.property, { name: "length" }) &&
    t.isAssignmentExpression(path.node.body.body[0].expression.right, { operator: "=" }) &&
    t.isIdentifier(path.node.body.body[0].expression.right.left, { name: path.node.params[1].name }) &&
    t.isMemberExpression(path.node.body.body[0].expression.right.right, { computed: false }) &&
    t.isIdentifier(path.node.body.body[0].expression.right.right.object, { name: path.node.params[0].name }) &&
    t.isIdentifier(path.node.body.body[0].expression.right.right.property, { name: "length" }) &&
    t.isForStatement(path.node.body.body[1]) &&
    t.isExpressionStatement(path.node.body.body[1].body) &&
    t.isAssignmentExpression(path.node.body.body[1].body.expression, { operator: "=" }) &&
    t.isMemberExpression(path.node.body.body[1].body.expression.left, { computed: true }) &&
    t.isIdentifier(path.node.body.body[1].body.expression.left.object) &&
    t.isIdentifier(path.node.body.body[1].body.expression.left.property) &&
    t.isMemberExpression(path.node.body.body[1].body.expression.right, { computed: true }) &&
    t.isIdentifier(path.node.body.body[1].body.expression.right.object) &&
    t.isIdentifier(path.node.body.body[1].body.expression.right.property) &&
    t.isVariableDeclaration(path.node.body.body[1].init) &&
    path.node.body.body[1].init.declarations.length === 2 &&
    t.isVariableDeclarator(path.node.body.body[1].init.declarations[0]) &&
    t.isIdentifier(path.node.body.body[1].init.declarations[0].id) &&
    t.isNumericLiteral(path.node.body.body[1].init.declarations[0].init, { value: 0 }) &&
    t.isVariableDeclarator(path.node.body.body[1].init.declarations[1]) &&
    t.isIdentifier(path.node.body.body[1].init.declarations[1].id) &&
    t.isNewExpression(path.node.body.body[1].init.declarations[1].init) &&
    path.node.body.body[1].init.declarations[1].init.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[1].init.declarations[1].init.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].init.declarations[1].init.callee, { name: "Array" }) &&
    t.isBinaryExpression(path.node.body.body[1].test, { operator: "<" }) &&
    t.isIdentifier(path.node.body.body[1].test.left) &&
    t.isIdentifier(path.node.body.body[1].test.right) &&
    t.isUpdateExpression(path.node.body.body[1].update, { operator: "++" }) &&
    t.isIdentifier(path.node.body.body[1].update.argument) &&
    t.isReturnStatement(path.node.body.body[2]) &&
    t.isIdentifier(path.node.body.body[2].argument)
  ) {
    rename(path.scope.parent, path.node.id.name, "_arrayLikeToArray");
    rename(path.scope, path.node.id.name, "_arrayLikeToArray");
    rename(path.scope, path.node.params[0].name, "arr");
    rename(path.scope, path.node.params[1].name, "len");
    return true;
  }
  return false;
};
