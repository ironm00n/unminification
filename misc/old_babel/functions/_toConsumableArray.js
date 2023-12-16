// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const assert = require("assert");
const { rename, isUndefined, isFalse, isTrue } = require("../utils");

/** @typedef {import('@babel/core')} babel */
/**
 * renames the _toConsumableArray babel helper function
 * @param {babel.NodePath<t.FunctionDeclaration>} path
 */
module.exports = function (path) {
  if (
    path.node.params.length === 1 &&
    path.node.body.body.length === 1 &&
    t.isIdentifier(path.node.params[0]) &&
    t.isIdentifier(path.node.id) &&
    path.node.id.name &&
    t.isReturnStatement(path.node.body.body[0]) &&
    t.isLogicalExpression(path.node.body.body[0].argument, { operator: "||" }) &&
    t.isLogicalExpression(path.node.body.body[0].argument.left, { operator: "||" }) &&
    t.isLogicalExpression(path.node.body.body[0].argument.left.left, { operator: "||" }) &&
    t.isCallExpression(path.node.body.body[0].argument.left.left.left) &&
    is_arrayWithoutHoles(path.node.body.body[0].argument.left.left.left) &&
    t.isCallExpression(path.node.body.body[0].argument.left.left.right) &&
    is_iterableToArray(path.node.body.body[0].argument.left.left.right) &&
    t.isCallExpression(path.node.body.body[0].argument.left.right) &&
    is_unsupportedIterableToArray(path.node.body.body[0].argument.left.right) &&
    t.isCallExpression(path.node.body.body[0].argument.right) &&
    is_nonIterableSpread(path.node.body.body[0].argument.right)
  ) {
    console.dir(path.node);
    return true;
  }
  return false;
};

/**
 * Checks if a function matches the babel _arrayWithoutHoles helper function
 * @param {t.CallExpression} path
 * @returns {boolean}
 */
function is_arrayWithoutHoles(path) {
  return (
    path.arguments.length === 1 &&
    t.isIdentifier(path.arguments[0]) &&
    t.isFunctionExpression(path.callee) &&
    path.callee.body.body.length === 1 &&
    t.isIfStatement(path.callee.body.body[0]) &&
    t.isReturnStatement(path.callee.body.body[0].consequent) &&
    t.isCallExpression(path.callee.body.body[0].consequent.argument) &&
    path.callee.body.body[0].consequent.argument.arguments.length === 1 &&
    t.isIdentifier(path.callee.body.body[0].consequent.argument.arguments[0]) &&
    t.isIdentifier(path.callee.body.body[0].consequent.argument.callee) &&
    t.isCallExpression(path.callee.body.body[0].test) &&
    path.callee.body.body[0].test.arguments.length === 1 &&
    t.isIdentifier(path.callee.body.body[0].test.arguments[0]) &&
    t.isMemberExpression(path.callee.body.body[0].test.callee) &&
    t.isIdentifier(path.callee.body.body[0].test.callee.object, { name: "Array" }) &&
    t.isIdentifier(path.callee.body.body[0].test.callee.property, { name: "isArray" }) &&
    path.callee.params.length === 1 &&
    t.isIdentifier(path.callee.params[0])
  );
}

/**
 * Checks if a function matches the babel _iterableToArray helper function
 * @param {t.CallExpression} path
 * @returns {boolean}
 */
function is_iterableToArray(path) {
  return (
    path.arguments.length === 1 &&
    t.isIdentifier(path.arguments[0]) &&
    t.isFunctionExpression(path.callee) &&
    path.callee.body.body.length === 1 &&
    t.isIfStatement(path.callee.body.body[0]) &&
    t.isReturnStatement(path.callee.body.body[0].consequent) &&
    t.isCallExpression(path.callee.body.body[0].consequent.argument) &&
    path.callee.body.body[0].consequent.argument.arguments.length === 1 &&
    t.isIdentifier(path.callee.body.body[0].consequent.argument.arguments[0]) &&
    t.isMemberExpression(path.callee.body.body[0].consequent.argument.callee) &&
    t.isIdentifier(path.callee.body.body[0].consequent.argument.callee.object, { name: "Array" }) &&
    t.isIdentifier(path.callee.body.body[0].consequent.argument.callee.property, { name: "from" }) &&
    t.isLogicalExpression(path.callee.body.body[0].test, { operator: "||" }) &&
    t.isLogicalExpression(path.callee.body.body[0].test.left, { operator: "&&" }) &&
    t.isBinaryExpression(path.callee.body.body[0].test.left.left, { operator: "!=" }) &&
    t.isStringLiteral(path.callee.body.body[0].test.left.left.left, { value: "undefined" }) &&
    t.isUnaryExpression(path.callee.body.body[0].test.left.left.right, { operator: "typeof" }) &&
    t.isBinaryExpression(path.callee.body.body[0].test.left.right, { operator: "!=" }) &&
    t.isNullLiteral(path.callee.body.body[0].test.left.right.left) &&
    t.isMemberExpression(path.callee.body.body[0].test.left.right.right) &&
    t.isIdentifier(path.callee.body.body[0].test.left.right.right.object) &&
    t.isMemberExpression(path.callee.body.body[0].test.left.right.right.property) &&
    t.isIdentifier(path.callee.body.body[0].test.left.right.right.property.object, { name: "Symbol" }) &&
    t.isIdentifier(path.callee.body.body[0].test.left.right.right.property.property, { name: "iterator" }) &&
    t.isBinaryExpression(path.callee.body.body[0].test.right, { operator: "!=" }) &&
    t.isNullLiteral(path.callee.body.body[0].test.right.left) &&
    t.isMemberExpression(path.callee.body.body[0].test.right.right) &&
    t.isIdentifier(path.callee.body.body[0].test.right.right.object) &&
    t.isStringLiteral(path.callee.body.body[0].test.right.right.property, { value: "@@iterator" }) &&
    path.callee.params.length === 1 &&
    t.isIdentifier(path.callee.params[0])
  );
}

/**
 * Checks if a function matches the babel _unsupportedIterableToArray helper function
 * @param {t.CallExpression} path
 * @returns {boolean}
 */
function is_unsupportedIterableToArray(path) {
  return (
    path.arguments.length === 1 &&
    t.isIdentifier(path.arguments[0]) &&
    t.isFunctionExpression(path.callee) &&
    path.callee.body.body.length === 6 &&
    t.isIfStatement(path.callee.body.body[0]) &&
    t.isReturnStatement(path.callee.body.body[0].consequent) &&
    path.callee.body.body[0].consequent.argument === null &&
    false
    /*  */
  );
}

/**
 * Checks if a function matches the babel _nonIterableSpread helper function
 * @param {t.CallExpression} path
 * @returns {boolean}
 */
function is_nonIterableSpread(path) {
  return false;
}
