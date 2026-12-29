import assert from "node:assert/strict";
import {
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { test, type TestContext } from "node:test";

import { makeTheBundle } from "hanji-bundle/bundling";
import { outputOf } from "hanji-bundle/command";
import {
  NAME_OF_THE_BUNDLE,
  placeOfAProgram,
  placeOfTheNotices,
} from "hanji-bundle/layout";
import { noticesOfTheBundle } from "hanji-bundle/notices-of-the-bundle";
import { cargoOfRustup } from "hanji-bundle/toolchain";
import { wholeAppIn } from "hanji-bundle/whole-app-of-a-test";
import {
  ComputerOfATest,
  folderOf,
  repositoryIn,
  VERSION,
  write,
} from "hanji-bundle/world-of-a-test";
import { keptLicensesIn } from "hanji-installer/notices";
import * as z from "zod";

const REPOSITORY = resolve(import.meta.dirname, "..");

const LICENSES = join(
  REPOSITORY,
  "crates",
  "hanji-window",
  "installer",
  "licenses",
);

const LINE = "=".repeat(80);

const HEADING = new RegExp(`^${LINE}\n(.+)\n.*\n${LINE}$`, "gm");

const NAME_OF_A_TEXT = /^(?:copying|copyright|licen[cs]es?|notice|unlicense)/i;

const linkedPackages = z.object({
  packages: z.array(
    z.object({
      name: z.string(),
      version: z.string(),
      manifest_path: z.string(),
      source: z.string().nullable(),
    }),
  ),
});

const cargo = cargoOfRustup(REPOSITORY, outputOf);

function answerOfCargo(words: string[]) {
  return outputOf({ ...cargo, words, folder: REPOSITORY });
}

function listedByCargo(target: string) {
  return answerOfCargo([
    "tree",
    "--locked",
    `--target=${target}`,
    "--edges=normal,no-proc-macro",
    "--prefix=none",
    "--package=hanji-app",
    "--package=hanji-holder",
    "--format={p}",
  ])
    .split("\n")
    .filter((line) => line !== "" && !line.includes("("))
    .map((line) => line.replace(" v", " "));
}

function textsBeside(manifest: string) {
  const folder = dirname(manifest);
  return readdirSync(folder)
    .filter((name) => NAME_OF_A_TEXT.test(name))
    .map((name) => join(folder, name))
    .filter((place) => statSync(place).isFile())
    .map((place) => readFileSync(place, "utf8").trimEnd());
}

test("the file names each library that the two programs link for one of the two processors, once, with each text of its package", () => {
  const notices = noticesOfTheBundle(REPOSITORY, { cargo }, outputOf);
  const parts = notices.split(HEADING);
  const named = parts.filter((_, place) => place % 2 === 1);
  const expected = new Set(
    ["aarch64-apple-darwin", "x86_64-apple-darwin"].flatMap(listedByCargo),
  );
  assert.ok(expected.size > 0);
  assert.match(named[0] ?? "", /^standard library of Rust \d+\.\d+\.\d+$/);
  assert.deepEqual(named.slice(1), [...expected].toSorted());
  const { packages } = linkedPackages.parse(
    JSON.parse(answerOfCargo(["metadata", "--locked", "--format-version=1"])),
  );
  for (const { name, version, manifest_path } of packages) {
    const place = parts.indexOf(`${name} ${version}`);
    for (const text of place === -1 ? [] : textsBeside(manifest_path)) {
      assert.ok(parts[place + 1]?.includes(text), `${name} lacks a text`);
    }
  }
});

function worldOf(context: TestContext) {
  const folder = folderOf(context);
  const computer = new ComputerOfATest(folder);
  const order = {
    repository: repositoryIn(folder),
    into: join(folder, "into"),
  };
  const build = () => makeTheBundle(order, computer.start);
  return { computer, order, build };
}

function textsOf(place: string) {
  return readFileSync(placeOfTheNotices(place), "utf8");
}

test("the bundle of a build holds the text of a linked library", (context) => {
  const { build } = worldOf(context);
  const notices = textsOf(build().place);
  assert.match(notices, /a-library 1\.2\.3/);
  assert.match(notices, /text of the library/);
  assert.doesNotMatch(notices, /hanji-app/);
});

test("a library whose package holds no text: the kept text of that version stands under its name", (context) => {
  const { computer, build } = worldOf(context);
  computer.library = { name: "objc2-core-services", version: "0.3.2" };
  rmSync(join(computer.folderOfTheLibrary, "LICENSE"));
  const [, ofTheLibrary = ""] = textsOf(build().place).split(
    "objc2-core-services 0.3.2",
  );
  for (const name of ["LICENSE-APACHE", "LICENSE-MIT", "LICENSE-ZLIB"]) {
    const kept = join(LICENSES, "objc2-core-services-0.3.2", name);
    assert.ok(ofTheLibrary.includes(readFileSync(kept, "utf8").trimEnd()));
  }
});

for (const [condition, library] of [
  ["no text of it", { name: "a-library", version: "1.2.3" }],
  [
    "the text of another version alone",
    { name: "objc2-core-services", version: "9.9.9" },
  ],
] as const) {
  test(`nobody has the text: where the repository keeps ${condition}, the build names the library and leaves the bundle in place as it was`, (context) => {
    const { computer, order, build } = worldOf(context);
    const { place } = build();
    computer.contentOfTheBuild = "second build";
    computer.library = { ...library };
    rmSync(join(computer.folderOfTheLibrary, "LICENSE"));
    assert.throws(
      build,
      (error) =>
        error instanceof Error &&
        error.message.includes(`${library.name} ${library.version}`),
    );
    assert.equal(
      readFileSync(placeOfAProgram(place, "hanji"), "utf8"),
      "first build",
    );
    assert.deepEqual(readdirSync(order.into), [NAME_OF_THE_BUNDLE]);
  });
}

test("a kept folder that holds no file of a license is an error that names it", (context) => {
  const kept = join(folderOf(context), "a-library-1.2.3");
  write(join(kept, "README.md"), "no license");
  assert.throws(
    () => keptLicensesIn(kept),
    /\/a-library-1\.2\.3 holds no text of a license$/,
  );
  write(join(kept, "LICENSE-MIT"), "the license");
  assert.deepEqual(keptLicensesIn(kept), [join(kept, "LICENSE-MIT")]);
});

test("the signature covers the file with the licenses", (context) => {
  const app = wholeAppIn(realpathSync(folderOf(context)), VERSION);
  write(placeOfTheNotices(app), "the licensez");
  assert.throws(
    () =>
      outputOf({
        program: "/usr/bin/codesign",
        words: ["--verify", "--strict", app],
      }),
    /codesign ended with/,
  );
});
