// @ts-check

const ALL = process.argv.includes("--all");

import { mkdir, readFile, writeFile } from "fs/promises";
import PQueue from "p-queue";
import { colors as c } from "./util/colors.mjs";
import { cmd, getNestedFiles, output_measure } from "./util/command_line_utils.mjs";
import { CONCURRENCY, biomeFormatAll, transpile } from "./util/update_utils.mjs";
import assert from "assert";

performance.mark("update_other");

const currentWeb = (await readFile("./dist/current/current-web.js")).toString().split("\n");

console.log(`current-web.js has ${currentWeb.length.toLocaleString()} lines`);

/**
 * @type {{name: string, file: string}[]}
 */
const otherFiles = [];

try {
  await cmd(``, "yarn", ["rimraf", "./src/other"]);
} catch (error) {
  console.log(`Couldn't delete old ./src/other ${error}`);
}

performance.mark("removed_old");
output_measure("remove:", "update_other", "removed_old");

/* let match1 = false;
let match2 = false;
for (const line of currentWeb) {
  if (line.match(/\s*.\.u = function \(e\) \{/)) {
    match1 = true;
  } else if (line.match(/return {/) && match1) {
    match2 = true;
  } else if (line.match(/}\[e\];/)) {
    break;
  } else if (!(match1 && match2)) {
    match1 = match2 = false;
  }

  if (match1 && match2) {
    const regex = /.*?(\d+): "(.*)\.js",/;
    const match = line.match(regex);
    if (match) {
      otherFiles.push({
        name: `${match[1]}.js`,
        file: `${match[2]}.js`,
      });
    }
  }
} */

let match1 = false,
  match2 = false,
  match3 = false,
  match4 = false;

let lastNum = null;

for (let line of currentWeb) {
  if (line.match(/\s*.\.u = function \(e\) \{/)) {
    match1 = true;
    continue;
  }

  if (match1 && !match2) {
    if (line.match(/return e === /)) {
      match2 = true;
      line = line.replace("return", ":");
    } else {
      throw new Error("Expected return, got: " + line);
    }
  }

  if (match1 && match2 && !match3) {
    if (line.match(/: "" \+(?:\s*)?$/)) {
      match3 = true;
      continue;
    } else if (lastNum == null) {
      const regex = /\s*?: e === "(\d+)"/;
      const match = line.match(regex);
      assert(match);
      lastNum = match[1];
    } else {
      const regex = /\s*?\? "" \+ e \+ "\.(.*).js"/;
      let match = line.match(regex);
      // assert(match)

      if (!match) {
        const regex = /\s*?\? "\d+\.(.*).js"/;
        match = line.match(regex);
      }

      if (!match) {
        throw new Error("Cannot match: " + line);
      }

      otherFiles.push({
        name: `${lastNum}.js`,
        file: `${lastNum}.${match[1]}.js`,
      });

      lastNum = null;
    }
  }

  if (match1 && match2 && match3 && !match4) {
    if (line.match(/\{(?:\s*)?$/)) {
      match4 = true;
    } else {
      throw new Error('Expected "{", found: ' + line);
    }
  }

  if (match1 && match2 && match3 && match4) {
    if (line.match(/\}\[e\] \+/)) {
      break;
    } else {
      const regex = /\s*?(\d+): "(.*)",/;
      const match = line.match(regex);
      if (match) {
        otherFiles.push({
          name: `${match[1]}.js`,
          file: `${match[2]}.js`,
        });
      }
    }
  }
}

console.log(otherFiles.length);

if (otherFiles.length === 0) {
  console.error("No files found to download");
  console.dir([match1, match2, match3, match4]);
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

const queue = new PQueue({ concurrency: CONCURRENCY });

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

performance.mark("downloaded");
output_measure("download:", "removed_old", "downloaded");

console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting all files...${c.RESET}`);

if (ALL) {
  await transpile("src/other", "src/all");
  await biomeFormatAll("src/other", "src/all"); // hack: formatting is different second time onwards?
} else {
  await transpile("src/other");
  await biomeFormatAll("src/other"); // hack: formatting is different second time onwards?
}

output_measure("total:", "update_other");
