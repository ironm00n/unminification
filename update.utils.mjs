// @ts-check
import { mkdir, writeFile } from "fs/promises";
import { parse } from "node-html-parser";
import { fileURLToPath } from "url";
import { colors as c } from "./dev/colors.js";

const __dirname = fileURLToPath(new URL(".", import.meta.url));

export async function getUrls() {
  const page = await fetch("https://canary.discord.com/app").then((res) => res.text());

  const root = parse(page);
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
 * @param {number} number
 * @param {number} length
 */
function pad(number, length = 2) {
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

    const archivePath = `${__dirname}/src/${folder}`;
    await mkdir(archivePath, { recursive: true });
    await writeFile(`${archivePath}/${urlEnding.substring("/assets/".length)}`, res);
    console.log(`[${c.CYAN}archive${c.RESET}] Downloaded file: ${urlEnding}`);

    const curr = `current-${urls.indexOf(urlEnding)}.js`;

    const currentPath = `${__dirname}/src/current`;
    await mkdir(currentPath, { recursive: true });
    await writeFile(`${currentPath}/${curr}`, res);
    console.log(`[${c.BRIGHT_CYAN}current${c.RESET}] Downloaded file: ${curr}`);
  }
}
