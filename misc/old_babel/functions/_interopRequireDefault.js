// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { rename } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _interopRequireDefault babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 1 &&
    path.node.body.body.length === 1 &&
    t.isReturnStatement(path.node.body.body[0]) &&
    t.isConditionalExpression(path.node.body.body[0].argument) &&
    t.isLogicalExpression(path.node.body.body[0].argument.test, { operator: "&&" }) &&
    t.isObjectExpression(path.node.body.body[0].argument.alternate) &&
    path.node.body.body[0].argument.alternate.properties.length === 1 &&
    t.isObjectProperty(path.node.body.body[0].argument.alternate.properties[0]) &&
    t.isIdentifier(path.node.body.body[0].argument.alternate.properties[0].key, { name: "default" }) &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIdentifier(path.node.body.body[0].argument.consequent, { name: path.node.params[0].name }) &&
    t.isIdentifier(path.node.body.body[0].argument.test.left, { name: path.node.params[0].name })
  ) {
    rename(path.scope.parent, path.node.id.name, "_interopRequireDefault");
    rename(path.scope, path.node.id.name, "_interopRequireDefault");
    rename(path.scope, path.node.params[0].name, "obj");
    return true;
  }
  return false;
};
