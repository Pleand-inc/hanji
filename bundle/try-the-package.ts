import { mkdtempSync } from "node:fs";
import { join, resolve } from "node:path";

import { outputOf } from "hanji-bundle/command";
import { folderOfTheRunIn } from "hanji-bundle/computer-of-github";
import { macOfThisRun } from "hanji-bundle/mac";
import { runAsAScript, wordsOfTheScript } from "hanji-bundle/script";
import { tryThePackage } from "hanji-bundle/trial";
import { whatIsTried } from "hanji-bundle/tried";

await runAsAScript(async () => {
  const folderOfTheRun = folderOfTheRunIn(process.env);
  const [app = "", folderOfThePackage = "", folderOfTheOtherVersions = ""] =
    wordsOfTheScript([
      "the app",
      "the folder of the package",
      "the folder of the other versions",
    ]).map((word) => resolve(word));
  const scratch = mkdtempSync(join(folderOfTheRun, "hanji-trial-"));
  const tried = whatIsTried(
    { app, folderOfThePackage, folderOfTheOtherVersions },
    scratch,
  );
  await tryThePackage(tried, macOfThisRun(outputOf), console.log);
});
