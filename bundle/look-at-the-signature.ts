import { tmpdir } from "node:os";
import { resolve } from "node:path";

import { outputOf } from "hanji-bundle/command";
import { folderOfTheRunIn } from "hanji-bundle/computer-of-github";
import { lookAtTheSignatureOf } from "hanji-bundle/keychain-of-the-run";
import { runAsAScript, wordsOfTheScript } from "hanji-bundle/script";

await runAsAScript(() => {
  const [app = ""] = wordsOfTheScript(["the app"]);
  const folders = {
    folderOfTheRun: folderOfTheRunIn(process.env),
    temporary: tmpdir(),
  };
  const fingerprint = lookAtTheSignatureOf(resolve(app), folders, outputOf);
  console.log(`the five programs are signed with ${fingerprint}`);
});
