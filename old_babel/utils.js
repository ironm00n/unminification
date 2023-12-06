// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const t = require("@babel/types");
const { assert } = require("console");
const { log } = require(".");
const { colors: c } = require("./colors");

/**
 * Rename a variable in the scope
 * @param {import('@babel/traverse').Scope} scope
 * @param {string} oldName
 * @param {string} newName
 * @param {{block?: import('@babel/traverse').Node, duplicates?: boolean}} [options={}]
 * @returns {boolean}
 */
exports.rename = function rename(scope, oldName, newName, { block, duplicates = false } = {}) {
  if (typeof oldName !== "string" || typeof newName !== "string" || oldName === newName) return false;

  if (duplicates) {
    for (let i = 0; i < 20; i++) {
      if (scope.hasBinding(newName)) {
        newName += "_";
      } else break;
    }

    if (oldName === newName) return false;

    assert(!scope.hasBinding(newName), `${oldName} -> ${newName} is already defined`);
  }

  if (log)
    console.log(`[${c.BRIGHT_BLUE}rename${c.RESET}] ${c.GRAY}${oldName}${c.RESET} → ${c.GRAY}${newName}${c.RESET}`);
  // if (newName === "gen" || newName === "reject") console.trace(`${oldName} → ${newName}: ${scope.block.type}`);
  return block ? scope.rename(oldName, newName, block) : scope.rename(oldName, newName), true;
};

/**
 * Checks if a value is true
 * @param {import('@babel/types').Node} expression
 * @returns {expression is import('@babel/types').BooleanLiteral|import('@babel/types').UnaryExpression}
 */
exports.isTrue = function isTrue(expression) {
  return (
    t.isLiteral(expression, { value: true }) ||
    (t.isUnaryExpression(expression, { operator: "!" }) && t.isNumericLiteral(expression.argument, { value: 0 }))
  );
};

/**
 * Checks if a value is false
 * @param {import('@babel/types').Node} expression
 * @returns {expression is import('@babel/types').BooleanLiteral|import('@babel/types').UnaryExpression}
 */
exports.isFalse = function isFalse(expression) {
  return (
    t.isLiteral(expression, { value: false }) ||
    (t.isUnaryExpression(expression, { operator: "!" }) && t.isNumericLiteral(expression.argument, { value: 1 }))
  );
};

/**
 * Checks if a value is undefined
 * @param {import('@babel/types').Node} expression
 * @returns {expression is import('@babel/types').Identifier|import('@babel/types').UnaryExpression}
 */
exports.isUndefined = function isUndefined(expression) {
  return (
    t.isIdentifier(expression, { name: "undefined" }) ||
    (t.isUnaryExpression(expression, { operator: "void" }) && t.isNumericLiteral(expression.argument, { value: 0 }))
  );
};
