// @ts-check
import { spawn } from "child_process";
import { colors as c } from "./dev/colors.js";
import { download, folder, getUrls } from "./update.utils.mjs";

/**
 * @param {string} prefix
 * @param {string} command
 * @param {string[]} args
 */
function cmd(prefix, command, args) {
  return new Promise((resolve, reject) => {
    const thing = spawn(command, args, { stdio: "pipe" });

    thing.stdout.on("data", (data) => {
      process.stdout.write(`${prefix} ${data}`);
    });

    thing.stderr.on("data", (data) => {
      process.stderr.write(`${prefix} ${data}`);
    });

    thing.on("close", (code) => {
      if (code === 0) {
        resolve(code);
      } else {
        reject(code);
      }
    });

    thing.on("error", (err) => {
      reject(err);
    });
  });
}

console.time();

console.log(`${c.BRIGHT_MAGENTA} Removing old current directory...${c.RESET}`);

await Promise.all([
  cmd(`[${c.BRIGHT_RED}1${c.RESET}]`, "yarn", ["rimraf", "src/current"]),
  cmd(`[${c.BRIGHT_YELLOW}2${c.RESET}]`, "yarn", ["rimraf", "dist/current"]),
]);

console.log(`${c.BRIGHT_MAGENTA} Downloading new files...${c.RESET}`);

const urls = await getUrls();
await download(urls);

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
