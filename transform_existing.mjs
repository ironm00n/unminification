// @ts-check
import { colors as c } from "./dev/colors.js";
import { cmd, getNestedFiles } from "./dev/command_line_utils.js";
import { transpileQueue } from "./update.utils.mjs";

console.time("transform_existing");

console.log(`${c.BRIGHT_MAGENTA} Removing old dist folder...${c.RESET}`);
await cmd(``, "yarn", ["rimraf", "dist"]);

console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting all files...${c.RESET}`);

const files = (await getNestedFiles("./src"))
  .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))
  .sort((a, b) => (a.includes("current") ? -1 : 1));

await transpileQueue(files);

console.timeEnd("transform_existing");
