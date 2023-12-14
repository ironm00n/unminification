// @ts-check
import { mkdir, writeFile } from "fs/promises";
import { parse } from "node-html-parser";
import PQueue from "p-queue";
import { colors as c } from "./colors.mjs";
import { cmd } from "./command_line_utils.mjs";

export const concurrency = 10;

export async function getDiscord() {
  const page = await fetch("https://canary.discord.com/app").then((res) => res.text());
  return parse(page);
}

/** @typedef {import("node-html-parser/dist/nodes/html").default} HTMLElement */

/**
 * @param {HTMLElement} root
 */
export async function getUrls(root) {
  const urls = [
    ...root
      .getElementsByTagName("script")
      .filter((link) => link.attributes.src)
      .map((script) => script.attributes.src),
    ...root
      .getElementsByTagName("link")
      .filter((link) => link.attributes.rel === "prefetch" && link.attributes.as === "script" && link.attributes.href)
      .map((link) => link.attributes.href),
  ];

  return urls.filter((url) => url.startsWith("/assets/"));
}

/**
 * @param {HTMLElement} root
 */
export async function downloadInline(root) {
  const scripts = root
    .getElementsByTagName("script")
    .filter((script) => script.innerHTML)
    .map((script) => script.innerHTML);

  const queue = new PQueue({ concurrency });

  const promises = scripts.map((script) => () => {
    const name = `inline-${scripts.indexOf(script)}.js`;

    return createFile(name, name, script);
  });

  await queue.addAll(promises);
}

/**
 * @param {number} number
 */
function pad(number) {
  return number.toString().padStart(2, "0");
}

const now = new Date();
const year = now.getFullYear();
const month = pad(now.getMonth() + 1);
const day = pad(now.getDate());
const hour = pad(now.getHours());
const minute = pad(now.getMinutes());

export const folder = `${year}/${month}-${day}_${hour}:${minute}`;

/**
 * @param {string[]} urls
 */
export async function download(urls) {
  const queue = new PQueue({ concurrency });

  const promises = urls.map((url) => async () => {
    const res = await fetch(`https://canary.discord.com${url}`).then((r) => r.text());

    const archive = url.substring("/assets/".length);
    const current = (() => {
      const first = url.split(".")[0].replace("/assets/", "");

      // console.log(first);

      if (["app", "sentry", "shared", "web"].includes(first)) return `current-${first}.js`;
      else return `current-${urls.indexOf(url)}.js`;
    })();

    await createFile(archive, current, res);
  });

  await queue.addAll(promises);
}

/**
 * @param {string} archiveName
 * @param {string} currentName
 * @param {string} content
 */
export async function createFile(archiveName, currentName, content) {
  const archivePath = `src/${folder}`;
  await mkdir(archivePath, { recursive: true });
  await writeFile(`${archivePath}/${archiveName}`, content);
  console.log(`${c.CYAN}archive ${c.GRAY}»${c.RESET} Downloaded file: ${archiveName}`);

  const currentPath = `src/current`;
  await mkdir(currentPath, { recursive: true });
  await writeFile(`${currentPath}/${currentName}`, content);
  console.log(`${c.BRIGHT_CYAN}current ${c.GRAY}»${c.RESET} Downloaded file: ${currentName}`);
}

/**
 * Transpiles all the files in the path, and formats them using a queue to make it quicker
 * @param {string[]} paths
 */
export async function transpile(...paths) {
  console.time("transpile_swc");

  // no need to queue swc, it is fast enough on its own
  await Promise.all(paths.map((path) => swc(path, "dist")));

  console.timeEnd("transpile_swc");


  console.time("format_biome")

  await biomeFormatAll(...[...paths, ...paths.map((p) => p.replace("src/", "dist/"))])

  console.timeEnd("format_biome")

  // const src_files = await getNestedFilesMulti(...paths);
  // const dist_files = await getNestedFilesMulti(...paths.map((p) => p.replace("src/", "dist/")));

  // await prettierAll([...dist_files, ...src_files]);
}

/**
 * @param {string} $in
 * @param {string} out
 */
export async function swc($in, out) {
  return cmd(`${c.CYAN}swc      ${c.GRAY}»${c.RESET} ${c.GREEN}[${$in}]${c.RESET} `, "yarn", [
    "swc",
    $in,
    "--out-dir",
    out,
  ]);
}

/**
 * @param {string} path 
 */
export async function biomeFormat(path) {
  return cmd(`${c.BRIGHT_BLUE}format   ${c.GRAY}»${c.RESET}`, "node_modules/@biomejs/cli-linux-x64/biome", [
    "format",
    "--write",
    path,
  ]);
}

/**
 * @param {string[]} paths
 */
export async function biomeFormatAll(...paths) {
  const queue = new PQueue({ concurrency });

  const promises = paths.map((path) => () => biomeFormat(path));

  await queue.addAll(promises);
}


/**
 * @param {string} path
 */
export async function prettier(path) {
  return cmd(`${c.BRIGHT_BLUE}prettier ${c.GRAY}»${c.RESET}`, "node_modules/.bin/prettier", [path, "--write"]);
}

/**
 * @param {string[]} files
 */
export async function prettierAll(files) {
  const queue = new PQueue({ concurrency });

  const promises = files.map((file) => () => prettier(file));

  await queue.addAll(promises);
}
