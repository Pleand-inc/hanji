import assert from "node:assert/strict";
import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import {
  assemble,
  placeOfAProgram,
  placeOfTheIcon,
  placeOfTheInformation,
  placeOfTheService,
  putInPlace,
} from "hanji-bundle/layout";
import { PROGRAMS } from "hanji-bundle/programs";
import { folderOf, write } from "hanji-bundle/world-of-a-test";

function partsIn(folder: string) {
  return {
    builtFileOf: (program: string) => join(folder, "built", program),
    icon: join(folder, "made", "icon"),
    information: { CFBundleName: "hanji" },
    informationOfTheService: { CFBundleName: "hanji-service" },
    notices: "the licenses",
  };
}

test("the bundle holds the five programs, the icon, the licenses and the two property lists", (context) => {
  const folder = folderOf(context);
  const bundle = join(folder, "Hanji.app");
  const parts = partsIn(folder);
  write(parts.icon, "made icon");
  for (const program of PROGRAMS) {
    write(parts.builtFileOf(program), `built ${program}`);
  }
  assemble(bundle, parts);
  for (const program of PROGRAMS) {
    assert.equal(
      readFileSync(placeOfAProgram(bundle, program), "utf8"),
      `built ${program}`,
    );
  }
  assert.equal(readFileSync(placeOfTheIcon(bundle), "utf8"), "made icon");
  assert.equal(
    readFileSync(
      join(bundle, "Contents", "Resources", "THIRD-PARTY-NOTICES.txt"),
      "utf8",
    ),
    "the licenses",
  );
  for (const [app, name] of [
    [bundle, "hanji"],
    [placeOfTheService(bundle), "hanji-service"],
  ] as const) {
    assert.match(
      readFileSync(placeOfTheInformation(app), "utf8"),
      new RegExp(`<key>CFBundleName</key>\\s*<string>${name}</string>`),
    );
  }
});

test("the program of the service stands in an app of its own inside the bundle, and the others beside each other", () => {
  assert.deepEqual(
    PROGRAMS.map((program) => placeOfAProgram("/Hanji.app", program)),
    [
      "/Hanji.app/Contents/MacOS/hanji",
      "/Hanji.app/Contents/MacOS/hanji-app",
      "/Hanji.app/Contents/MacOS/hanji-holder",
      "/Hanji.app/Contents/MacOS/hanji-enclave",
      "/Hanji.app/Contents/Helpers/hanji-service.app/Contents/MacOS/hanji-service",
    ],
  );
});

test("a program that the build did not make is named", (context) => {
  const folder = folderOf(context);
  const parts = partsIn(folder);
  write(parts.builtFileOf("hanji"), "");
  write(parts.builtFileOf("hanji-app"), "");
  assert.throws(() => {
    assemble(join(folder, "Hanji.app"), parts);
  }, /the build made no hanji-holder/);
});

function bundlesIn(folder: string) {
  const bundles = {
    finished: join(folder, "finished"),
    place: join(folder, "Hanji.app"),
    aside: join(folder, "aside"),
  };
  write(join(bundles.finished, "build"), "new");
  write(join(bundles.place, "build"), "old");
  return bundles;
}

test("a bundle goes to a place that holds none", (context) => {
  const { finished, place, aside } = bundlesIn(folderOf(context));
  rmSync(place, { recursive: true });
  putInPlace(finished, place, aside);
  assert.equal(readFileSync(join(place, "build"), "utf8"), "new");
});

test("a bundle that is replaced is moved aside whole", (context) => {
  const { finished, place, aside } = bundlesIn(folderOf(context));
  putInPlace(finished, place, aside);
  assert.equal(readFileSync(join(place, "build"), "utf8"), "new");
  assert.equal(readFileSync(join(aside, "build"), "utf8"), "old");
});

test("the old bundle comes back when the new one cannot take its place", (context) => {
  const folder = folderOf(context);
  const { place, aside } = bundlesIn(folder);
  mkdirSync(join(folder, "empty"));
  assert.throws(() => {
    putInPlace(join(folder, "empty", "nothing"), place, aside);
  });
  assert.equal(readFileSync(join(place, "build"), "utf8"), "old");
});
