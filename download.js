// @ts-check
const fs = require("fs");
const https = require("https");

const urls = [
  "/assets/5bc0441162efc0e37482.js",
  "/assets/b4499d2a6b9046b1b402.js",
  "/assets/4b58fa778cc38e586a72.js",
  "/assets/a387a668719fe5afd991.js",
  "/assets/2a6b8d1c4c54837fbc1c.js",
  "/assets/d1f0cf626e23e394a3bf.js",
  "/assets/89c07f6464c4df65e564.js",
  "/assets/4246c68ec807e086f261.js",
  "/assets/4d4c20f249b3c986f813.js",
  "/assets/6304db13325905150eca.js",
  "/assets/a42bdc4109679954570a.js",
  "/assets/6a78bff2e66561b9641a.js",
  "/assets/956755362906ceca73bd.js",
  "/assets/2b89c2312a3be93b6ed2.js",
  "/assets/3b3a72d1c00dcd1aeb2f.js",
  "/assets/a856c1c8e460e50a07ae.js",
  "/assets/2d40e2033b89eabf07b0.js",
  "/assets/47adb3d62b4b5c519660.js",
  "/assets/9756aa2091cd9d57bba1.js",
  "/assets/5f2877a04c09055095f0.js",
  "/assets/81ecf93702373ff18b4a.js",
  "/assets/d781fd4837c1f48e691a.js",
  "/assets/7cd422700a7884a58c0f.js",
  "/assets/e48f425709a9a43ca8c0.js",
  "/assets/dc7a85060c7bdf47eeb6.js",
  "/assets/be06e19e7d5c44fd24bb.js",
  "/assets/9b160dbf090bcd431313.js",
  "/assets/1468f945218456de4fb7.js",
  "/assets/5e3ab2e2f9b79b993359.js",
  "/assets/b5b14713cca659e297c4.js",
  "/assets/de6abd08d97659bf5766.js",
  "/assets/d91a92e2600de840b19a.js",
  "/assets/f857b608f2b2f5d74d79.js",
  "/assets/dbc25c04b4c7808d4d3d.js",
  "/assets/7ef2f4c93864ff2bd3fd.js",
  "/assets/8b2bf88f7fcc617f66c0.js",
  "/assets/8188f0b12d610190ca18.js",
  "/assets/111946f8f26246f82952.js",
  "/assets/8b8385413326af9d1fe9.js",
  "/assets/581e61b1328c4b7ffeb6.js",
  "/assets/f9e7e7f21fab1741c4b7.js",
  "/assets/5bc0441162efc0e37482.js",
  "/assets/3f123ee6c58400efd444.js",
  "/assets/60b24b233a8ee89279d0.js",
];

for (const urlEnding of urls) {
  https.get(`https://canary.discord.com${urlEnding}`, (res) => {
    const path = `${__dirname}/src/${new Date().getFullYear()}/${
      new Date().getMonth() + 1
    }-${new Date().getDate()}_${new Date().getHours()}-${new Date().getMinutes()}`;
    fs.mkdirSync(path, { recursive: true });
    const filePath = fs.createWriteStream(`${path}/${urlEnding.substring(8)}`);
    res.pipe(filePath);
    filePath.on("finish", () => {
      filePath.close();
      console.log("Download Completed");
    });
  });
}
