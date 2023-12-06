// @ts-check

console.time("update_other");

import { mkdir, readFile, writeFile } from "fs/promises";
import PQueue from "p-queue";
import { colors as c } from "../dev/colors.mjs";
import { cmd, getNestedFiles } from "../dev/command_line_utils.mjs";
import { concurrency, transpile } from "../dev/update_utils.mjs";

const currentWeb = (await readFile("./dist/current/current-web.js")).toString().split("\n");

console.log(currentWeb.length);

/**
 * @type {{name: string, file: string}[]}
 */
const otherFiles = [];

try {
  await cmd(``, "yarn", ["rimraf", "./src/other"]);
} catch (error) {
  console.log(`Couldn't delete old ./src/other ${error}`);
}

let match1 = false;
let match2 = false;
for (const line of currentWeb) {
  if (line.match(/\s*.\.u = function \(e\) \{/)) {
    match1 = true;
    console.log("match1");
  } else if (line.match(/return {/) && match1) {
    match2 = true;
    console.log("match2");
  } else if (line.match(/}\[e\];/)) {
    console.log("end");
    break;
  } else if (!(match1 && match2)) {
    // console.log("match-reset");
    match1 = match2 = false;
  }

  if (match1 && match2) {
    console.log("match1 && match2");
    const regex = /.*?(\d+): "(.*)\.js",/;
    const match = line.match(regex);
    if (match) {
      otherFiles.push({
        name: `${match[1]}.js`,
        file: `${match[2]}.js`,
      });
    }
  }
}

console.log(otherFiles.length);

if (otherFiles.length === 0) {
  console.error("No files found to download");
  process.exit(1);
}

/**
 * @param {string} other
 * @param {string|null} all
 * @param {string} content
 */
async function createFile(other, all, content) {
  const otherPath = `src/other`;
  await mkdir(otherPath, { recursive: true });
  await writeFile(`${otherPath}/${other}`, content);
  console.log(`${c.CYAN}other    ${c.GRAY}»${c.RESET} Downloaded file: ${other}`);

  if (all === null) return;
  const allPath = `src/all`;
  await mkdir(allPath, { recursive: true });
  await writeFile(`${allPath}/${all}`, content);
  console.log(`${c.CYAN}all      ${c.GRAY}»${c.RESET} Downloaded file: ${all}`);
}

const allDist = await getNestedFiles("./dist/all");

const queue = new PQueue({ concurrency });

const promises = otherFiles.map(({ file: all, name: other }) => async () => {
  let already = false;

  if (allDist.some((f) => f.includes(all))) {
    console.log(`${c.CYAN}all      ${c.GRAY}»${c.RESET} File already exists: ${all}`);
    already = true;
  }

  const res = await fetch(`https://canary.discord.com/assets/${all}`).then((r) => r.text());

  await createFile(other, already ? null : all, res);
});

await queue.addAll(promises);

console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting all files...${c.RESET}`);

if (process.argv.includes("--all")) {
  await transpile("src/other", "src/all");
} else {
  await transpile("src/other");
}

console.timeEnd("update_other");
