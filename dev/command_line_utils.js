// @ts-check
"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const { spawn } = require("child_process");

/**
 * @param {string} prefix
 * @param {string} command
 * @param {string[]} args
 */
exports.cmd = function cmd(prefix, command, args, ignore = false) {
  return new Promise((resolve, reject) => {
    const thing = spawn(command, args, { stdio: ignore ? "ignore" : "pipe" });

    if (!ignore && thing.stdout && thing.stderr) {
      thing.stdout.on("data", (data) => {
        const tmp = `${data}`;
        const lines = tmp.endsWith("\n") ? tmp.slice(0, -1).split("\n") : tmp.split("\n");
        process.stdout.write(`${lines.map((line) => `${prefix} ${line}`).join("\n")}\n`);
      });

      thing.stderr.on("data", (data) => {
        const tmp = `${data}`;
        const lines = tmp.endsWith("\n") ? tmp.slice(0, -1).split("\n") : tmp.split("\n");
        process.stderr.write(`${lines.map((line) => `${prefix} ${line}`).join("\n")}\n`);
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
};

const fs = require("fs");
const { readdir, stat } = require("fs/promises");
const path = require("path");

/**
 * @param {string} dir
 */
//https://stackoverflow.com/a/66083078/16940811
exports.walkSync = function* walkSync(dir) {
  const files = fs.readdirSync(dir, { withFileTypes: true });
  for (const file of files) {
    if (file.isDirectory()) {
      yield* walkSync(path.join(dir, file.name));
    } else {
      yield path.join(dir, file.name);
    }
  }
};

/**
 * 
 * @param {...string} dirs 
 * @returns {Promise<string[]>}
 */
exports.getNestedFilesMulti = async function getNestedFilesMulti(...dirs) {
  return (await Promise.all(dirs.map(d => exports.getNestedFiles(d)))).flat()
}

/**
 * @param {string} dir
 * @returns {Promise<string[]>}
 */
//https://stackoverflow.com/a/63111390/16940811
exports.getNestedFiles = async function getAllFiles(dir) {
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
};
