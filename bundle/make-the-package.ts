import { resolve } from "node:path";

import { outputOf } from "hanji-bundle/command";
import { makeThePackage } from "hanji-bundle/package";
import { runAsAScript, wordsOfTheScript } from "hanji-bundle/script";

await runAsAScript(() => {
  const [app = "", into = ""] = wordsOfTheScript([
    "the app",
    "the folder of the package",
  ]);
  console.log(makeThePackage(resolve(app), resolve(into), outputOf));
});
