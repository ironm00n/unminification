// @ts-check
import { mkdir, writeFile } from "fs/promises";
import { parse } from "node-html-parser";
import { fileURLToPath } from "url";
import { colors as c } from "./dev/colors.js";

const __dirname = fileURLToPath(new URL(".", import.meta.url));

export async function getDiscord() {
  const page = await fetch("https://canary.discord.com/app").then((res) => res.text());
  return parse(page);
}

/** @typedef {import("node-html-parser/dist/nodes/html").default} HTMLElement */

/**
 * @param {HTMLElement} root
 */
export async function getUrls(root) {
  return [
    ...root
      .getElementsByTagName("script")
      .filter((link) => link.attributes.src)
      .map((script) => script.attributes.src),
    ...root
      .getElementsByTagName("link")
      .filter((link) => link.attributes.rel === "prefetch" && link.attributes.as === "script" && link.attributes.href)
      .map((link) => link.attributes.href),
  ].filter((url) => url.startsWith("/assets/"));
}

/**
 * @param {HTMLElement} root
 */
export async function downloadInline(root) {
  const scripts = root
    .getElementsByTagName("script")
    .filter((script) => script.innerHTML)
    .map((script) => script.innerHTML);

  for (const script of scripts) {
    const name = `inline-${scripts.indexOf(script)}.js`;

    await createFile(name, name, script);
  }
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
  for (const urlEnding of urls) {
    const res = await fetch(`https://canary.discord.com${urlEnding}`).then((r) => r.text());

    const archive = urlEnding.substring("/assets/".length);
    const current = `current-${urls.indexOf(urlEnding)}.js`;

    await createFile(archive, current, res);
  }
}

/**
 * @param {string} archiveName
 * @param {string} currentName
 * @param {string} content
 */
export async function createFile(archiveName, currentName, content) {
  const archivePath = `${__dirname}/src/${folder}`;
  await mkdir(archivePath, { recursive: true });
  await writeFile(`${archivePath}/${archiveName}`, content);
  console.log(`[${c.CYAN}archive${c.RESET}] Downloaded file: ${archiveName}`);

  const currentPath = `${__dirname}/src/current`;
  await mkdir(currentPath, { recursive: true });
  await writeFile(`${currentPath}/${currentName}`, content);
  console.log(`[${c.BRIGHT_CYAN}current${c.RESET}] Downloaded file: ${currentName}`);
}
