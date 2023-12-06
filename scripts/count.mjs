// @ts-check
import fs from "fs/promises";
import { getNestedFilesMulti } from "../dev/command_line_utils.mjs";

const files = await getNestedFilesMulti("./dist/current/", "./dist/other/");

/** @type {Record<number, number>} */
const modules = {};

const regex = /require1?\("?(\d+)"?\)/g;

for (const file of files) {
  const contents = (await fs.readFile(file)).toString();

  /** @type {RegExpExecArray | null} */
  let match = null;
  while ((match = regex.exec(contents)) !== null) {
    const module = match[1];
    if (!modules[module]) {
      modules[module] = 0;
    }
    modules[module]++;
  }
}

const modulesArray = Object.entries(modules).sort((a, b) => b[1] - a[1]);

console.dir(modulesArray, { maxArrayLength: 200 });
