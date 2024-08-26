// @ts-check
import * as foo from "./foo.mjs";
import { getThis } from "./foo.mjs";

console.log(foo.getThis()); // [Module: null prototype] { getThis: [Function: getThis] }
console.log(getThis()); // undefined
console.log((0, foo.getThis)()); // undefined
