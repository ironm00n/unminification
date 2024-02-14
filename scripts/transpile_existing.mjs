// @ts-check
import { colors as c } from "./util/colors.mjs";
import { cmd, output_measure } from "./util/command_line_utils.mjs";
import { transpile } from "./util/update_utils.mjs";

const ALL = process.argv.includes("--all"),
  CURRENT = process.argv.includes("--current");

performance.mark("transpile_existing");

console.log(`${c.BRIGHT_MAGENTA}Removing old dist folder...${c.RESET}`);

try {
  if (ALL) {
    await cmd(`${c.BRIGHT_RED}remove dist${c.RESET}`, "yarn", ["rimraf", "dist"]);
  } else if (CURRENT) {
    await cmd(`[${c.BRIGHT_RED}remove dist/current${c.RESET}]`, "yarn", ["rimraf", "dist/current"]);
  } else {
    await Promise.allSettled([
      cmd(`[${c.BRIGHT_RED}remove dist/current${c.RESET}]`, "yarn", ["rimraf", "dist/current"]),
      cmd(`[${c.BRIGHT_RED}remove dist/other${c.RESET}]`, "yarn", ["rimraf", "dist/other"]),
    ]);
  }
} catch (e) {
  console.error("Error removing old files: ", e);
}

console.log(`${c.BRIGHT_MAGENTA}Transpiling and formatting all files...${c.RESET}`);

if (ALL) {
  await transpile("./src/");
} else if (CURRENT) {
  await transpile("./src/current");
} else {
  await transpile("./src/current", "./src/other");
}

console.log("done")

output_measure("total:", "transpile_existing");
