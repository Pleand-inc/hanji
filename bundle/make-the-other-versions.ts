import { resolve } from "node:path";

import { outputOf } from "hanji-bundle/command";
import { makeTheOtherVersions } from "hanji-bundle/other-versions";
import { runAsAScript, wordsOfTheScript } from "hanji-bundle/script";

await runAsAScript(() => {
  const [app = "", into = ""] = wordsOfTheScript([
    "the app",
    "the folder of the other versions",
  ]);
  console.log(makeTheOtherVersions(resolve(app), resolve(into), outputOf));
});
