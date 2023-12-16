// @ts-check
const fs = require("fs");
const json = require("./emojis.json");

const names = Object.values(json)
  .flat()
  .flatMap((emoji) => {
    const ret = [...emoji.names];
    if ("diversityChildren" in emoji) {
      ret.push(...emoji.diversityChildren.flatMap((e) => e.names).flat());
    }
    return ret;
  });

fs.writeFileSync('emojiNames.json', JSON.stringify(names, null, 2));