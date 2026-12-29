import assert from "node:assert/strict";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { type Command, outputOf } from "hanji-bundle/command";
import { entriesIn } from "hanji-bundle/entries";
import { versionNamedBy } from "hanji-bundle/information";
import { placeOfTheInformation } from "hanji-bundle/layout";
import {
  makeTheOtherVersions,
  placesOfTheOtherVersionsIn,
} from "hanji-bundle/other-versions";
import { SECURITY } from "hanji-bundle/signing";
import { wholeAppIn } from "hanji-bundle/whole-app-of-a-test";
import {
  folderOf,
  IDENTITY,
  LISTING_WITH_ONE_CERTIFICATE,
} from "hanji-bundle/world-of-a-test";

function startWithoutACertificate(command: Command) {
  return command.program === SECURITY
    ? LISTING_WITH_ONE_CERTIFICATE
    : outputOf({
        ...command,
        words: command.words.map((word) => (word === IDENTITY ? "-" : word)),
      });
}

function pathsIn(app: string) {
  return entriesIn(app).map(({ path }) => path);
}

test("the lower and the higher version of the trial are made from the app, which stays as it was, and the lower one is packed", (context) => {
  const app = wholeAppIn(folderOf(context), "1.2.3");
  const before = entriesIn(app);
  const into = join(folderOf(context), "others");
  makeTheOtherVersions(app, into, startWithoutACertificate);
  const { lower, higher, lowerPackage } = placesOfTheOtherVersionsIn(into);
  assert.deepEqual(entriesIn(app), before);
  assert.ok(existsSync(lowerPackage));
  assert.deepEqual(
    readdirSync(into).filter((name) => name.endsWith(".pkg")),
    ["hanji-setup-0.0.1.pkg"],
  );
  assert.equal(versionNamedBy(placeOfTheInformation(lower), outputOf), "0.0.1");
  assert.equal(
    versionNamedBy(placeOfTheInformation(higher), outputOf),
    "1000.0.0",
  );
  const ofTheApp = pathsIn(app);
  assert.equal(
    pathsIn(lower).filter((path) => !ofTheApp.includes(path)).length,
    1,
  );
});
