// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const assert = require("assert");
const { rename, isUndefined, isFalse, isTrue } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the asyncGeneratorStep babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 7 &&
    path.node.body.body.length === 2 &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIdentifier(path.node.params[1]) &&
    t.isIdentifier(path.node.params[2]) &&
    t.isIdentifier(path.node.params[3]) &&
    t.isIdentifier(path.node.params[4]) &&
    t.isIdentifier(path.node.params[5]) &&
    t.isIdentifier(path.node.params[6]) &&
    t.isTryStatement(path.node.body.body[0]) &&
    path.node.body.body[0].block.body.length === 1 &&
    t.isVariableDeclaration(path.node.body.body[0].block.body[0]) &&
    path.node.body.body[0].block.body[0].declarations.length === 2 &&
    t.isVariableDeclarator(path.node.body.body[0].block.body[0].declarations[0]) &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[0].id) &&
    t.isCallExpression(path.node.body.body[0].block.body[0].declarations[0].init) &&
    path.node.body.body[0].block.body[0].declarations[0].init.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[0].init.arguments[0]) &&
    t.isMemberExpression(path.node.body.body[0].block.body[0].declarations[0].init.callee) &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[0].init.callee.object) &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[0].init.callee.property) &&
    t.isVariableDeclarator(path.node.body.body[0].block.body[0].declarations[1]) &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[1].id) &&
    t.isMemberExpression(path.node.body.body[0].block.body[0].declarations[1].init) &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[1].init.object) &&
    t.isIdentifier(path.node.body.body[0].block.body[0].declarations[1].init.property, { name: "value" }) &&
    t.isCatchClause(path.node.body.body[0].handler) &&
    path.node.body.body[0].handler.body.body.length === 2 &&
    t.isExpressionStatement(path.node.body.body[0].handler.body.body[0]) &&
    t.isCallExpression(path.node.body.body[0].handler.body.body[0].expression) &&
    path.node.body.body[0].handler.body.body[0].expression.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[0].handler.body.body[0].expression.arguments[0]) &&
    t.isIdentifier(path.node.body.body[0].handler.body.body[0].expression.callee) &&
    t.isReturnStatement(path.node.body.body[0].handler.body.body[1], { argument: null }) &&
    t.isIdentifier(path.node.body.body[0].handler.param) &&
    t.isExpressionStatement(path.node.body.body[1]) &&
    t.isConditionalExpression(path.node.body.body[1].expression) &&
    t.isCallExpression(path.node.body.body[1].expression.alternate) &&
    path.node.body.body[1].expression.alternate.arguments.length === 2 &&
    t.isIdentifier(path.node.body.body[1].expression.alternate.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].expression.alternate.arguments[1]) &&
    t.isMemberExpression(path.node.body.body[1].expression.alternate.callee) &&
    t.isCallExpression(path.node.body.body[1].expression.alternate.callee.object) &&
    path.node.body.body[1].expression.alternate.callee.object.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[1].expression.alternate.callee.object.arguments[0]) &&
    t.isMemberExpression(path.node.body.body[1].expression.alternate.callee.object.callee) &&
    t.isIdentifier(path.node.body.body[1].expression.alternate.callee.object.callee.object, { name: "Promise" }) &&
    t.isIdentifier(path.node.body.body[1].expression.alternate.callee.object.callee.property, { name: "resolve" }) &&
    t.isIdentifier(path.node.body.body[1].expression.alternate.callee.property, { name: "then" }) &&
    t.isCallExpression(path.node.body.body[1].expression.consequent) &&
    path.node.body.body[1].expression.consequent.arguments.length === 1 &&
    t.isIdentifier(path.node.body.body[1].expression.consequent.arguments[0]) &&
    t.isIdentifier(path.node.body.body[1].expression.consequent.callee) &&
    t.isMemberExpression(path.node.body.body[1].expression.test) &&
    t.isIdentifier(path.node.body.body[1].expression.test.object) &&
    t.isIdentifier(path.node.body.body[1].expression.test.property, { name: "done" }) &&
    t.isIdentifier(path.node.id)
  ) {
    rename(path.scope.parent, path.node.id.name, "asyncGeneratorStep");
    rename(path.scope, path.node.id.name, "asyncGeneratorStep");
    rename(path.scope, path.node.params[0].name, "gen");
    rename(path.scope, path.node.params[1].name, "resolve");
    rename(path.scope, path.node.params[2].name, "reject");
    rename(path.scope, path.node.params[3].name, "_next");
    rename(path.scope, path.node.params[4].name, "_throw");
    rename(path.scope, path.node.params[5].name, "key");
    rename(path.scope, path.node.params[6].name, "arg");
    rename(path.scope, path.node.body.body[0]["block"].body[0].declarations[0].id.name, "info");
    rename(path.scope, path.node.body.body[0]["block"].body[0].declarations[1].id.name, "value");

    path.scope.traverse(
      path.node.body.body[0],
      {
        CatchClause(catchPath) {
          rename(catchPath.scope, path.node.body.body[0]["handler"].param.name, "error");
        },
      },
      this
    );

    return true;
  }
  return false;
};
