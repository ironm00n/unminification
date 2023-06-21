// @ts-check
import { colors as c } from "./dev/colors.js";
import { cmd, getNestedFiles } from "./dev/command_line_utils.js";
import { prettierAll } from "./update.utils.mjs";

console.time("swc_test");

console.log(`${c.BRIGHT_MAGENTA} Transpiling files${c.RESET}`);
console.time("swc_test-compile");

await cmd(
  `[${c.CYAN}swc-test${c.RESET}]`,
  "yarn",
  ["swc", "src/current", "./src/current", "--out-dir", "swc_dev/test-out/"],
  // true
);
await cmd(
  `[${c.CYAN}swc-test${c.RESET}]`,
  "yarn",
  ["swc", "src/other", "./src/other", "--out-dir", "swc_dev/test-out/"],
  // true
);
console.timeEnd("swc_test-compile");

console.log(`${c.BRIGHT_MAGENTA} Formatting files${c.RESET}`);
console.time("swc_test-format");
const testOutPaths = (await getNestedFiles(`swc_dev/test-out`))
  .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))
  .sort((a, b) => (a.includes("current") ? -1 : 1));

// await prettierAll(testOutPaths);
// console.timeEnd("swc_test-format");

console.timeEnd("swc_test");
