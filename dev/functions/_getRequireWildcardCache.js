// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _getRequireWildcardCache babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 1 &&
    path.node.body.body.length === 3 &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIfStatement(path.node.body.body[0]) &&
    t.isReturnStatement(path.node.body.body[0].consequent) &&
    t.isNullLiteral(path.node.body.body[0].consequent.argument) &&
    t.isBinaryExpression(path.node.body.body[0].test, { operator: "!=" }) &&
    t.isStringLiteral(path.node.body.body[0].test.left, { value: "function" }) &&
    t.isUnaryExpression(path.node.body.body[0].test.right, { operator: "typeof" }) &&
    t.isIdentifier(path.node.body.body[0].test.right.argument, { name: "WeakMap" }) &&
    t.isVariableDeclaration(path.node.body.body[1]) &&
    path.node.body.body[1].declarations.length === 2 &&
    t.isVariableDeclarator(path.node.body.body[1].declarations[0]) &&
    t.isIdentifier(path.node.body.body[1].declarations[0].id) &&
    t.isNewExpression(path.node.body.body[1].declarations[0].init) &&
    t.isIdentifier(path.node.body.body[1].declarations[0].init.callee, { name: "WeakMap" }) &&
    path.node.body.body[1].declarations[0].init.arguments.length === 0 &&
    t.isVariableDeclarator(path.node.body.body[1].declarations[1]) &&
    t.isIdentifier(path.node.body.body[1].declarations[1].id) &&
    t.isNewExpression(path.node.body.body[1].declarations[1].init) &&
    t.isIdentifier(path.node.body.body[1].declarations[1].init.callee, { name: "WeakMap" }) &&
    t.isReturnStatement(path.node.body.body[2]) &&
    t.isCallExpression(path.node.body.body[2].argument) &&
    path.node.body.body[2].argument.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[2].argument.arguments[0]) &&
    t.isAssignmentExpression(path.node.body.body[2].argument.callee, { operator: "=" }) &&
    t.isIdentifier(path.node.body.body[2].argument.callee.left) &&
    t.isFunctionExpression(path.node.body.body[2].argument.callee.right) &&
    path.node.body.body[2].argument.callee.right.params.length === 1 &&
    t.isIdentifier(path.node.body.body[2].argument.callee.right.params[0]) &&
    path.node.body.body[2].argument.callee.right.body.body.length === 1 &&
    t.isReturnStatement(path.node.body.body[2].argument.callee.right.body.body[0]) &&
    t.isConditionalExpression(path.node.body.body[2].argument.callee.right.body.body[0].argument) &&
    t.isIdentifier(path.node.body.body[2].argument.callee.right.body.body[0].argument.test) &&
    t.isIdentifier(path.node.body.body[2].argument.callee.right.body.body[0].argument.consequent) &&
    t.isIdentifier(path.node.body.body[2].argument.callee.right.body.body[0].argument.alternate)
  ) {
    rename(path.scope.parent, path.node.id.name, "_getRequireWildcardCache");
    rename(path.scope, path.node.id.name, "_getRequireWildcardCache");
    rename(path.scope, path.node.params[0].name, "nodeInterop");
    rename(path.scope, path.node.body.body[1].declarations[0].id.name, "cacheBabelInterop");
    rename(path.scope, path.node.body.body[1].declarations[1].id.name, "cacheNodeInterop");

    path.scope.traverse(
      path.node.body.body[2].argument.callee,
      {
        FunctionExpression(path2) {
          if (
            path2.node.params.length === 1 &&
            t.isIdentifier(path2.node.params[0]) &&
            path.node.body.body[2]["argument"].callee.right.params[0].name === path2.node.params[0].name
          ) {
            rename(path2.scope, path.node.body.body[2]["argument"].callee.right.params[0].name, "nodeInterop");
          }
        },
      },
      this
    );

    return true;
  }
  return false;
};
