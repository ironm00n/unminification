// individual = 2:10.118 (m:ss.mmm)
// all        = 8:59.032 (m:ss.mmm)
// individual = 2:25.521 (m:ss.mmm)

// @ts-check
import { colors as c } from "./dev/colors.js";
import { cmd, getNestedFiles } from "./dev/command_line_utils.js";

console.time();

console.log(`${c.BRIGHT_MAGENTA} Removing old dist folder...${c.RESET}`);

await cmd(``, "yarn", ["rimraf", "dist"]);

if (true) {
  console.log(`${c.BRIGHT_MAGENTA} Transpiling all files...${c.RESET}`);

  const files = await getNestedFiles("./src");

  await Promise.all(
    files.map((path) =>
      cmd(``, "node_modules/.bin/babel", [
        path,
        "--out-dir",
        `dist${path.substring("src".length, path.lastIndexOf("/"))}`,
      ])
    )
  );

  console.log(`${c.BRIGHT_MAGENTA} Formatting all transpiled files...${c.RESET}`);

  await Promise.all(
    files.map((path) => cmd(``, "yarn", ["prettier", `dist${path.substring("src".length)}`, "--write"]))
  );
} else {
  console.log(`${c.BRIGHT_MAGENTA} Transpiling all files...${c.RESET}`);

  await cmd(``, "node_modules/.bin/babel", ["src", "--out-dir", `dist`]);

  console.log(`${c.BRIGHT_MAGENTA} Formatting all transpiled files...${c.RESET}`);

  await cmd(``, "yarn", ["prettier", "dist", "--write"]);
}

console.timeEnd();
