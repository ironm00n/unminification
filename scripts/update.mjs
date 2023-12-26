// @ts-check
import { colors as c } from "./util/colors.mjs";
import { cmd, output_measure } from "./util/command_line_utils.mjs";
import {
  biomeFormatAll,
  download,
  downloadInline,
  folder,
  getDiscord,
  getUrls,
  transpile,
} from "./util/update_utils.mjs";

performance.mark("update_normal");

process.stdout.write(`${c.BRIGHT_MAGENTA} Removing old current directory...${c.RESET}`);

await Promise.allSettled([
  cmd(`[${c.BRIGHT_RED}remove src/current${c.RESET}]`, "yarn", ["rimraf", "src/current"]),
  cmd(`[${c.BRIGHT_YELLOW}remove dist/current${c.RESET}]`, "yarn", ["rimraf", "dist/current"]),
]);

performance.mark("removed_old");

output_measure(" [took ", "update_normal", "removed_old", false);
process.stdout.write("]\n");

console.log(`${c.BRIGHT_MAGENTA} Downloading new files...${c.RESET}`);

const discord = await getDiscord();

const urls = await getUrls(discord);
await download(urls);
await downloadInline(discord);

performance.mark("downloaded");
output_measure("download:", "removed_old", "downloaded");

console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting new files...${c.RESET}`);

await transpile("src/current", `src/${folder}`);
await biomeFormatAll("src/current", `src/${folder}`); // hack: formatting is different second time onwards?

output_measure("total:", "update_normal");
