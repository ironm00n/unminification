// @ts-check
import { colors as c } from "../dev/colors.mjs";
import { cmd } from "../dev/command_line_utils.mjs";
import { transpile } from '../dev/update_utils.mjs';

console.time("transpile_existing");

console.log(`${c.BRIGHT_MAGENTA} Removing old dist folder...${c.RESET}`);

await cmd(``, "yarn", ["rimraf", "dist"]);

console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting all files...${c.RESET}`);

await transpile("./src/current", "./src/other")

console.timeEnd("transpile_existing");
