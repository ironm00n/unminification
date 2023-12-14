// @ts-check
import { spawn } from "child_process";
import fs from "fs";
import { readdir, stat } from "fs/promises";
import path from "path";

/**
 * @param {string} prefix
 * @param {string} command
 * @param {string[]} args
 */
export function cmd(prefix, command, args, ignore = false) {
  return new Promise((resolve, reject) => {
    const thing = spawn(command, args, { stdio: ignore ? "ignore" : "pipe" });

    if (!ignore && thing.stdout && thing.stderr) {
      let stdoutUsed = false,
        stderrUsed = false;

      thing.stdout.on("data", (data) => {
        console.dir(data);

        const tmp = `${data}`;

        stdoutUsed = tmp.endsWith("\n");

        const lines = tmp.split("\n");
        process.stdout.write(`${lines.map((line) => (`${prefix} ${line}`)).join("\n")}`);
      });

      thing.stderr.on("data", (data) => {
        console.dir(data);

        const tmp = `${data}`;

        console.dir(tmp.endsWith("\n"));

        const lines = tmp.endsWith("\n") ? tmp.slice(0, -1).split("\n") : tmp.split("\n");
        process.stderr.write(`${lines.map((line) => `${prefix} ${line}`).join("\n")}\n`);
      });

      thing.stdout.on("end", () => {
        process.stdout.write("stdout end\n");
      });

      thing.stderr.on("end", () => {
        process.stdout.write("stderr end\n");
      });
    }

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

/**
 * @param {string} dir
 */
//https://stackoverflow.com/a/66083078
export function* walkSync(dir) {
  const files = fs.readdirSync(dir, { withFileTypes: true });
  for (const file of files) {
    if (file.isDirectory()) {
      yield* walkSync(path.join(dir, file.name));
    } else {
      yield path.join(dir, file.name);
    }
  }
}

/**
 * @param {...string} dirs
 * @returns {Promise<string[]>}
 */
export async function getNestedFilesMulti(...dirs) {
  return (await Promise.all(dirs.map((d) => getNestedFilesSorted(d)))).flat();
}

export async function getNestedFilesSorted(dir) {
  return (await getNestedFiles(dir)).sort((a, b) => b.localeCompare(a, "en-US", { numeric: true }));
}

/**
 * @param {string} dir
 * @returns {Promise<string[]>}
 */
//https://stackoverflow.com/a/63111390
export async function getNestedFiles(dir) {
  const files = [];

  async function _getNestedFiles(/** @type {string} */ dir) {
    for (const file of await readdir(dir)) {
      const absolute = path.join(dir, file);

      if ((await stat(absolute)).isDirectory()) {
        await _getNestedFiles(absolute);
      } else {
        files.push(absolute);
      }
    }
  }

  await _getNestedFiles(dir);

  return files;
}
