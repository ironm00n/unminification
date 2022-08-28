// @ts-check

import { mkdir, readFile, writeFile } from "fs/promises";
import { fileURLToPath } from "url";
import { colors as c } from "./dev/colors.js";
import { cmd, getNestedFiles } from "./dev/command_line_utils.js";

const zero = (await readFile("./dist/current/current-0.js")).toString().split("\n");

/**
 * @type {{name: string, file: string}[]}
 */
const files = [];

await cmd(``, "yarn", ["rimraf", "./src/other"]);

let match1 = false;
let match2 = false;
for (const line of zero) {
  if (line.match(/.\.. = \(.\) =>/)) {
    match1 = true;
  } else if (line.match(/\s*\({/) && match1) {
    match2 = true;
  } else if (line.match(/}\[e\] \+ "\.js"\);/)) {
    break;
  } else if (!(match1 && match2)) {
    match1 = match2 = false;
  }

  if (match1 && match2) {
    console.log(line);

    const regex = /.*?(\d+): "(\w+)",/;
    const match = line.match(regex);
    if (match) {
      console.dir(match);

      files.push({
        name: `${match[1]}.js`,
        file: `${match[2]}.js`,
      });
    }
  }
}
console.dir(files);

const __dirname = fileURLToPath(new URL(".", import.meta.url));

/**
 * @param {string} other
 * @param {string|null} all
 * @param {string} content
 */
async function createFile(other, all, content) {
  const archivePath = `${__dirname}/src/other`;
  await mkdir(archivePath, { recursive: true });
  await writeFile(`${archivePath}/${other}`, content);
  console.log(`[${c.CYAN}current${c.RESET}] Downloaded file: ${other}`);

  if (all === null) return;
  const allPath = `${__dirname}/src/all`;
  await mkdir(allPath, { recursive: true });
  await writeFile(`${allPath}/${all}`, content);
  console.log(`[${c.CYAN}other${c.RESET}] Downloaded file: ${all}`);
}

const all = await getNestedFiles("./dist");

for (const { file, name } of files) {
  let already = false;

  if (all.some((f) => f.includes(file))) {
    console.log(`[ ${c.CYAN}other${c.RESET} ] File already exists: ${file}`);
    already = true;
  }

  const res = await fetch(`https://canary.discord.com/assets/${file}`).then((r) => r.text());

  await createFile(name, already ? null : file, res);
}
