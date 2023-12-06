// @ts-check
import { colors as c } from "../dev/colors.mjs";
import { cmd } from "../dev/command_line_utils.mjs";
import { download, downloadInline, folder, getDiscord, getUrls, transpile } from "../dev/update_utils.mjs";

console.time("update_normal");

console.log(`${c.BRIGHT_MAGENTA} Removing old current directory...${c.RESET}`);

await Promise.allSettled([
  cmd(`[${c.BRIGHT_RED}remove src/current${c.RESET}]`, "yarn", ["rimraf", "src/current"]),
  cmd(`[${c.BRIGHT_YELLOW}remove dist/current${c.RESET}]`, "yarn", ["rimraf", "dist/current"]),
]);

console.log(`${c.BRIGHT_MAGENTA} Downloading new files...${c.RESET}`);

const discord = await getDiscord();

const urls = await getUrls(discord);
await download(urls);
await downloadInline(discord);

console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting new files...${c.RESET}`);

await transpile("src/current", `src/${folder}`)

console.timeEnd("update_normal");
