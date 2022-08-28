// @ts-check
import { colors as c } from "./dev/colors.js";
import { cmd } from "./dev/command_line_utils.js";
import { download, downloadInline, folder, getDiscord, getUrls } from "./update.utils.mjs";

console.time();

console.log(`${c.BRIGHT_MAGENTA} Removing old current directory...${c.RESET}`);

await Promise.all([
  cmd(`[${c.BRIGHT_RED}1${c.RESET}]`, "yarn", ["rimraf", "src/current"]),
  cmd(`[${c.BRIGHT_YELLOW}2${c.RESET}]`, "yarn", ["rimraf", "dist/current"]),
]);

console.log(`${c.BRIGHT_MAGENTA} Downloading new files...${c.RESET}`);

const discord = await getDiscord();

const urls = await getUrls(discord);
await download(urls);
await downloadInline(discord);

console.log(`${c.BRIGHT_MAGENTA} Transpiling new files...${c.RESET}`);

await Promise.all([
  cmd(`[${c.BRIGHT_RED}1${c.RESET}]`, "node_modules/.bin/babel", ["src/current", "--out-dir", "dist/current"]),
  cmd(`[${c.BRIGHT_YELLOW}2${c.RESET}]`, "node_modules/.bin/babel", [`src/${folder}`, "--out-dir", `dist/${folder}`]),
]);

console.log(`${c.BRIGHT_MAGENTA} Formatting new files...${c.RESET}`);

await Promise.all([
  cmd(`[${c.BRIGHT_RED}1${c.RESET}]`, "yarn", ["prettier", "src/current", "--write"]),
  cmd(`[${c.YELLOW}2${c.RESET}]`, `yarn`, ["prettier", `src/${folder}`, "--write"]),
  cmd(`[${c.GREEN}3${c.RESET}]`, `yarn`, ["prettier", "dist/current", "--write"]),
  cmd(`[${c.BRIGHT_BLUE}4${c.RESET}]`, `yarn`, ["prettier", `dist/${folder}`, "--write"]),
]);

console.timeEnd();
