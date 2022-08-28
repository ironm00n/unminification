// individual = 2:10.118 (m:ss.mmm)
// all        = 8:59.032 (m:ss.mmm)
// individual = 2:25.521 (m:ss.mmm)

// @ts-check
import PQueue from "p-queue";
import { colors as c } from "./dev/colors.js";
import { cmd, getNestedFiles } from "./dev/command_line_utils.js";

const USE_QUEUE = true;

console.time();

const files = (await getNestedFiles("./src"))
  .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))
  .sort((a, b) => (a.includes("current") ? -1 : 1));

console.log(`${c.BRIGHT_MAGENTA} Removing old dist folder...${c.RESET}`);
await cmd(``, "yarn", ["rimraf", "dist"]);

if (USE_QUEUE) {
  // console.log(`${c.BRIGHT_MAGENTA} Transpiling all files...${c.RESET}`);
  console.log(`${c.BRIGHT_MAGENTA} Transpiling and formatting all files...${c.RESET}`);

  const files = (await getNestedFiles("./src")).sort((a, b) => (a.includes("current") ? -1 : 1));

  {
    const queue = new PQueue({ concurrency: 14 });

    const promises = files.map(
      (path) => () =>
        cmd(``, "node_modules/.bin/babel", [
          path,
          "--out-dir",
          `dist${path.substring("src".length, path.lastIndexOf("/"))}`,
        ]).then(() => cmd(``, "yarn", ["prettier", `dist${path.substring("src".length)}`, "--write"]))
    );

    await queue.addAll(promises);
  }

  // console.log(`${c.BRIGHT_MAGENTA} Formatting all transpiled files...${c.RESET}`);

  // {
  //   const queue = new PQueue({ concurrency: 14 });

  //   const promises = files.map(
  //     (path) => () => cmd(``, "yarn", ["prettier", `dist${path.substring("src".length)}`, "--write"])
  //   );

  //   await queue.addAll(promises);
  // }
} else {
  console.log(`${c.BRIGHT_MAGENTA} Transpiling all files...${c.RESET}`);

  await cmd(``, "node_modules/.bin/babel", ["src", "--out-dir", `dist`]);

  console.log(`${c.BRIGHT_MAGENTA} Formatting all transpiled files...${c.RESET}`);

  await cmd(``, "yarn", ["prettier", "dist", "--write"]);
}

console.timeEnd();
