import { resolve } from "node:path";

import { outputOf } from "hanji-bundle/command";
import { compareWithTheReleaseBefore } from "hanji-bundle/release-before";
import { runAsAScript, wordsOfTheScript } from "hanji-bundle/script";
import * as z from "zod";

const variables = z.object({
  GITHUB_REPOSITORY: z.string().min(1),
  GH_TOKEN: z.string().min(1),
});

await runAsAScript(async () => {
  const [app = ""] = wordsOfTheScript(["the app"]);
  const { GITHUB_REPOSITORY, GH_TOKEN } = variables.parse(process.env);
  console.log(
    await compareWithTheReleaseBefore(
      resolve(app),
      { repository: GITHUB_REPOSITORY, token: GH_TOKEN, fetchOf: fetch },
      outputOf,
    ),
  );
});
