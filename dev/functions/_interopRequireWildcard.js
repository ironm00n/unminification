// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the babel _interopRequireWildcard helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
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
    t.isIdentifier(path.node.body.body[2].declarations[0].id) &&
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
    t.isIdentifier(path.node.body.body[4].declarations[0].id) &&
    t.isLogicalExpression(path.node.body.body[4].declarations[1].init, { operator: "&&" }) &&
    t.isMemberExpression(path.node.body.body[4].declarations[1].init.left) &&
    t.isIdentifier(path.node.body.body[4].declarations[1].init.left.object, { name: "Object" }) &&
    t.isIdentifier(path.node.body.body[4].declarations[1].init.left.property, { name: "defineProperty" }) &&
    t.isMemberExpression(path.node.body.body[4].declarations[1].init.right) &&
    t.isIdentifier(path.node.body.body[4].declarations[1].init.right.object, { name: "Object" }) &&
    t.isIdentifier(path.node.body.body[4].declarations[1].init.right.property, {
      name: "getOwnPropertyDescriptor",
    }) &&
    t.isIdentifier(path.node.body.body[4].declarations[1].id) &&
    t.isForInStatement(path.node.body.body[5]) &&
    t.isIfStatement(path.node.body.body[5].body) &&
    t.isBlockStatement(path.node.body.body[5].body.consequent) &&
    path.node.body.body[5].body.consequent.body.length === 2 &&
    t.isVariableDeclaration(path.node.body.body[5].body.consequent.body[0]) &&
    t.isIdentifier(path.node.body.body[5].body.consequent.body[0].declarations[0].id) &&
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
    t.isIdentifier(path.node.body.body[5].left.declarations[0].id) &&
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
    rename(path.scope.parent, path.node.id.name, "_interopRequireWildcard");
    rename(path.scope, path.node.id.name, "_interopRequireWildcard");
    rename(path.scope, path.node.params[0].name, "obj");
    rename(path.scope, path.node.params[1].name, "nodeInterop");
    rename(path.scope, path.node.body.body[2].declarations[0].id.name, "cache");
    rename(path.scope, path.node.body.body[4].declarations[0].id.name, "newObj");
    rename(path.scope, path.node.body.body[4].declarations[1].id.name, "hasPropertyDescriptor");
    path.scope.traverse(path.node.body.body[5].left, {
      VariableDeclarator: (path) => {
        if (t.isIdentifier(path.node.id)) rename(path.scope, path.node.id.name, "key");
      },
    });
    path.scope.traverse(path.node.body.body[5].body, {
      VariableDeclarator: (path) => {
        if (t.isIdentifier(path.node.id)) rename(path.scope, path.node.id.name, "desc");
      },
    });
    return true;
  }
  return false;
};
