// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const assert = require("assert");
const { rename, isUndefined, isFalse, isTrue } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _asyncToGenerator babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 1 &&
    path.node.body.body.length === 1 &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIdentifier(path.node.id) &&
    path.node.body.body.length === 1 &&
    t.isReturnStatement(path.node.body.body[0]) &&
    t.isFunctionExpression(path.node.body.body[0].argument) &&
    path.node.body.body[0].argument.params.length === 0 &&
    path.node.body.body[0].argument.body.body.length === 2 &&
    t.isVariableDeclaration(path.node.body.body[0].argument.body.body[0]) &&
    path.node.body.body[0].argument.body.body[0].declarations.length === 2 &&
    t.isVariableDeclarator(path.node.body.body[0].argument.body.body[0].declarations[0]) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[0].declarations[0].id) &&
    t.isThisExpression(path.node.body.body[0].argument.body.body[0].declarations[0].init) &&
    t.isVariableDeclarator(path.node.body.body[0].argument.body.body[0].declarations[1]) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[0].declarations[1].id) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[0].declarations[1].init, { name: "arguments" }) &&
    t.isReturnStatement(path.node.body.body[0].argument.body.body[1]) &&
    t.isNewExpression(path.node.body.body[0].argument.body.body[1].argument) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments.length === 1 &&
    t.isFunctionExpression(path.node.body.body[0].argument.body.body[1].argument.arguments[0]) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].params.length === 2 &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].params[0]) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].params[1]) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body.length === 4 &&
    t.isVariableDeclaration(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0]) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations.length === 1 &&
    t.isVariableDeclarator(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].id
    ) &&
    t.isCallExpression(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init
    ) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init.arguments
      .length === 2 &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init.arguments[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init.arguments[1]
    ) &&
    t.isMemberExpression(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init.callee
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init.callee.object
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[0].declarations[0].init.callee
        .property,
      { name: "apply" }
    ) &&
    t.isFunctionDeclaration(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1]) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].id) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].params.length === 1 &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].params[0]) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body.length === 1 &&
    t.isExpressionStatement(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0]
    ) &&
    t.isCallExpression(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
    ) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression.arguments
      .length === 7 &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[1]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[2]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[3]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[4]
    ) &&
    t.isStringLiteral(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[5],
      { value: "next" }
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression
        .arguments[6]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[1].body.body[0].expression.callee
    ) &&
    t.isFunctionDeclaration(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2]) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].id) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].params.length === 1 &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].params[0]) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body.length === 1 &&
    t.isExpressionStatement(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0]
    ) &&
    t.isCallExpression(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
    ) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression.arguments
      .length === 7 &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[0]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[1]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[2]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[3]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[4]
    ) &&
    t.isStringLiteral(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[5],
      { value: "throw" }
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression
        .arguments[6]
    ) &&
    t.isIdentifier(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[2].body.body[0].expression.callee
    ) &&
    t.isExpressionStatement(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[3]) &&
    t.isCallExpression(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[3].expression) &&
    path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[3].expression.arguments.length === 1 &&
    isUndefined(
      path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[3].expression.arguments[0]
    ) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.arguments[0].body.body[3].expression.callee) &&
    t.isIdentifier(path.node.body.body[0].argument.body.body[1].argument.callee, { name: "Promise" })
  ) {
    rename(path.scope.parent, path.node.id.name, "_asyncToGenerator");
    rename(path.scope, path.node.id.name, "_asyncToGenerator");
    rename(path.scope, path.node.params[0].name, "fn");

    path.scope.traverse(
      path.node.body.body[0].argument,
      {
        FunctionExpression(funcPath) {
          if (funcPath.scope.hasBinding(path.node.body.body[0]["argument"].body.body[0].declarations[0].id.name))
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[0].declarations[0].id.name,
              "self",
              path.node.body.body[0]["argument"] /* .body.body[0] */
            );
          if (funcPath.scope.hasBinding(path.node.body.body[0]["argument"].body.body[0].declarations[1].id.name))
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[0].declarations[1].id.name,
              "args",
              path.node.body.body[0]["argument"] /* .body.body[0] */
            );
          if (
            funcPath.scope.hasBinding(
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].params[0].name
            )
          )
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].params[0].name,
              "resolve",
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.block
            );
          if (
            funcPath.scope.hasBinding(
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].params[1].name
            )
          )
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].params[1].name,
              "reject",
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.block
            );
          if (
            funcPath.scope.hasBinding(
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[0].declarations[0].id.name
            )
          ) {
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[0].declarations[0].id
                .name,
              "gen",
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.block
            );
          }
        },

        FunctionDeclaration(funcPath) {
          if (
            t.isIdentifier(funcPath.node.id, {
              name: path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[1].id.name,
            })
          ) {
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[1].params[0].name,
              "value"
            );
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[1].id.name,
              "_next"
            );
          } else if (
            t.isIdentifier(funcPath.node.id, {
              name: path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[2].id.name,
            })
          ) {
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[2].params[0].name,
              "err"
            );
            rename(
              funcPath.scope,
              path.node.body.body[0]["argument"].body.body[1].argument.arguments[0].body.body[2].id.name,
              "_throw"
            );
          }
        },
      },
      this
    );

    return true;
  }
  return false;
};
