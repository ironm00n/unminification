// @ts-check
import { spawn } from "child_process";
import fs from "fs";
import { readdir, stat } from "fs/promises";
import path from "path";

/**
 * @typedef {Object} CommandOptions
 * @prop {string} prefix
 * @prop {string} postfix
 */

/**
 * @param {string|CommandOptions} options either a prefix or an object with a prefix and postfix
 * @param {string} command
 * @param {string[]} args
 */
export function cmd(options, command, args, ignore = false) {
  const opt = typeof options === "string" ? { prefix: options, postfix: "" } : options;

  return new Promise((resolve, reject) => {
    const childProcess = spawn(command, args, { stdio: ignore ? "ignore" : "pipe" });

    if (!ignore && childProcess.stdout && childProcess.stderr) {
      childProcess.stdout.on("data", (data) => {
        const lines = `${data}`
          .split("\n")
          .filter((line, i, arr) => i < arr.length - 1 && line.length > 0)
          .map((line) => `${opt.prefix} ${line}${opt.postfix ? ` ${opt.postfix}` : ""}\n`)
          .join("");

        process.stdout.write(lines);
      });

      childProcess.stderr.on("data", (data) => {
        const lines = `${data}`
          .split("\n")
          .filter((line, i, arr) => i < arr.length - 1 && line.length > 0)
          .map((line) => `${opt.prefix} ${line}${opt.postfix ? ` ${opt.postfix}` : ""}\n`)
          .join("");

        process.stderr.write(lines);
      });
    }

    childProcess.on("close", (code) => {
      if (code === 0) {
        resolve(code);
      } else {
        reject(code);
      }
    });

    childProcess.on("error", (err) => {
      reject(err);
    });

    childProcess.on("disconnect", () => {
      reject("disconnected");
    });

    childProcess.on("message", (msg) => {
      reject("message: " + msg);
    });
  });
}

/**
 * @param {string} message The message to log
 * @param {string} begin The begin mark
 * @param {string} [end] The end mark
 * @param {boolean} [newline] Whether to include a newline
 */
export function output_measure(message, begin, end, newline = true) {
  const { duration } = performance.measure(Symbol().toString(), begin, end);

  const seconds = (duration / 1000).toLocaleString("en-US", { maximumFractionDigits: 3 });

  process.stdout.write(`${message} ${seconds}s${newline ? "\n" : ""}`);
}

/**
 * @param {string} dir
 */
// https://stackoverflow.com/a/66083078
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

/**
 * @param {string} dir
 */
export async function getNestedFilesSorted(dir) {
  return (await getNestedFiles(dir)).sort((a, b) => b.localeCompare(a, "en-US", { numeric: true }));
}

/**
 * @param {string} dir
 * @returns {Promise<string[]>}
 */
// https://stackoverflow.com/a/63111390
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
