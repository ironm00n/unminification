// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _createRawReactElement function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    rename(path.scope.parent, path.node.id.name, "_createRawReactElement");
    rename(path.scope, path.node.id.name, "_createRawReactElement");
    rename(path.scope, path.node.params[0].name, "type");
    rename(path.scope, path.node.params[1].name, "props");
    rename(path.scope, path.node.params[2].name, "key");
    rename(path.scope, path.node.params[3].name, "children");
    rename(path.scope, path.node.body.body[0].expression.left.name, "REACT_ELEMENT_TYPE");
    return true;
  }
  return false;
};
