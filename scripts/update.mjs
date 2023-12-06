// @ts-check
import { colors as c } from "../dev/colors.js";
import { cmd, getNestedFiles } from "../dev/command_line_utils.js";
import { download, downloadInline, folder, getDiscord, getUrls, prettierAll, transpileQueue } from "./update.utils.mjs";

console.time("update_normal");

console.log(`${c.BRIGHT_MAGENTA} Removing old current directory...${c.RESET}`);

await Promise.allSettled([
  cmd(`[${c.BRIGHT_RED}remove src/current${c.RESET}]`, "yarn", ["rimraf", "src/current"]),
  cmd(`[${c.BRIGHT_YELLOW}remove dist/current${c.RESET}]`, "yarn", ["rimraf", "dist/current"]),
]);

console.log(`${c.BRIGHT_MAGENTA} Downloading new files...${c.RESET}`);

const discord = await getDiscord();

// console.dir(discord)

const urls = await getUrls(discord);
await download(urls);
await downloadInline(discord);

/*
console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting new files...${c.RESET}`);

const srcCurrentPath = await getNestedFiles("src/current");
const srcArchivePaths = await getNestedFiles(`src/${folder}`);

const currentBabel = transpileQueue(srcCurrentPath);
const currentSrcPrettier = prettierAll(srcCurrentPath);
const archiveSrcPrettier = prettierAll(srcArchivePaths);

await Promise.all([currentBabel, currentSrcPrettier, archiveSrcPrettier]);
*/

console.timeEnd("update_normal");
