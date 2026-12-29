import assert from "node:assert/strict";
import {
  closeSync,
  openSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { basename, join } from "node:path";
import { test, type TestContext } from "node:test";

import { makeTheBundle } from "hanji-bundle/bundling";
import { type Command, outputOf } from "hanji-bundle/command";
import { LIPO } from "hanji-bundle/compiling";
import { placeOfAProgram, placeOfTheInformation } from "hanji-bundle/layout";
import {
  picturesIn,
  tenPicturesOf,
  writeAPicture,
} from "hanji-bundle/pictures-of-a-test";
import { PROGRAMS } from "hanji-bundle/programs";
import {
  COMMIT,
  ComputerOfATest,
  folderOf,
  repositoryIn,
  VERSION,
} from "hanji-bundle/world-of-a-test";

function worldOf(context: TestContext) {
  const folder = folderOf(context);
  const computer = new ComputerOfATest(folder);
  const order = {
    repository: repositoryIn(folder),
    into: join(folder, "into"),
  };
  return { computer, order, place: join(order.into, "Hanji.app") };
}

function programOfTheWindowIn(bundle: string) {
  return readFileSync(placeOfAProgram(bundle, "hanji"), "utf8");
}

test("a build puts one signed bundle in place and leaves nothing beside it", (context) => {
  const { computer, order, place } = worldOf(context);
  assert.deepEqual(makeTheBundle(order, computer.start), {
    place,
    version: VERSION,
    commit: COMMIT,
    certificate: computer.certificate.fingerprint256,
  });
  assert.deepEqual(readdirSync(order.into), ["Hanji.app"]);
  assert.equal(programOfTheWindowIn(place), "first build");
});

test("two builds name the same certificate", (context) => {
  const { computer, order } = worldOf(context);
  assert.equal(
    makeTheBundle(order, computer.start).certificate,
    makeTheBundle(order, computer.start).certificate,
  );
});

test("a new build changes no file of the build that is in use", (context) => {
  const { computer, order, place } = worldOf(context);
  makeTheBundle(order, computer.start);
  const inUse = openSync(placeOfAProgram(place, "hanji"), "r");
  computer.contentOfTheBuild = "second build";
  makeTheBundle(order, computer.start);
  const read = readFileSync(inUse, "utf8");
  closeSync(inUse);
  assert.equal(read, "first build");
  assert.equal(programOfTheWindowIn(place), "second build");
});

test("a build that fails its check leaves the bundle in place as it was", (context) => {
  const { computer, order, place } = worldOf(context);
  makeTheBundle(order, computer.start);
  computer.contentOfTheBuild = "second build";
  computer.failsAt = ({ words }) => words.includes("--verify");
  assert.throws(() => makeTheBundle(order, computer.start));
  assert.equal(programOfTheWindowIn(place), "first build");
  assert.deepEqual(readdirSync(order.into), ["Hanji.app"]);
});

function iconNamedIn(bundle: string) {
  const name = outputOf({
    program: "/usr/bin/plutil",
    words: [
      "-extract",
      "CFBundleIconFile",
      "raw",
      placeOfTheInformation(bundle),
    ],
  });
  return join(bundle, "Contents", "Resources", name.trimEnd());
}

test("the property list names the icon, which shows the picture that the repository holds at the build", (context) => {
  const { computer, order, place } = worldOf(context);
  const picture = join(order.repository, "bundle", "icon.png");
  for (const colour of ["red", "green"] as const) {
    writeAPicture(picture, colour);
    makeTheBundle(order, computer.start);
    assert.deepEqual(
      picturesIn(iconNamedIn(place), folderOf(context)),
      tenPicturesOf(colour),
    );
  }
});

test("a build without the picture of the icon names the file and leaves the bundle in place as it was", (context) => {
  const { computer, order, place } = worldOf(context);
  makeTheBundle(order, computer.start);
  computer.contentOfTheBuild = "second build";
  const picture = join(order.repository, "bundle", "icon.png");
  rmSync(picture);
  assert.throws(
    () => makeTheBundle(order, computer.start),
    (error) => error instanceof Error && error.message.includes(picture),
  );
  assert.equal(programOfTheWindowIn(place), "first build");
  assert.deepEqual(readdirSync(order.into), ["Hanji.app"]);
});

test("the programs of a build: the two files of each program are joined, and the processors of each are read in the finished bundle", (context) => {
  const { computer, order, place } = worldOf(context);
  makeTheBundle(order, computer.start);
  const lipo = computer.started.filter(({ program }) => program === LIPO);
  const read = lipo.filter(({ words }) => words.includes("-archs"));
  assert.equal(lipo.length - read.length, PROGRAMS.length);
  assert.deepEqual(
    read.map(({ words }) => basename(words.at(-1) ?? "")),
    PROGRAMS,
  );
  for (const program of PROGRAMS) {
    assert.equal(
      readFileSync(placeOfAProgram(place, program), "utf8"),
      "first build",
    );
  }
});

test("a path without cargo: a build with the cargo of rustup alone ends without an error", (context) => {
  const { computer, order } = worldOf(context);
  computer.failsAt = ({ program }) => program === "cargo";
  makeTheBundle(order, computer.start);
});

test("a library is missing: rustup is asked in the folder bundle before a cargo needs the library", (context) => {
  const { computer, order } = worldOf(context);
  const folder = join(order.repository, "bundle");
  const hasTheLibrary = () =>
    computer.started.some(
      (command) => command.program === "rustup" && command.folder === folder,
    );
  computer.failsAt = ({ words }) =>
    words.includes("x86_64-apple-darwin") && !hasTheLibrary();
  makeTheBundle(order, computer.start);
});

for (const [condition, standIn] of [
  ["no rustup is found", { program: "/no/such/rustup", words: [] }],
  ["rustup ends with an error", { program: "/usr/bin/false", words: [] }],
] satisfies [string, Command][]) {
  test(`rustup gives no cargo: when ${condition}, the build names rustup and leaves the bundle in place as it was`, (context) => {
    const { computer, order, place } = worldOf(context);
    makeTheBundle(order, computer.start);
    computer.contentOfTheBuild = "second build";
    assert.throws(
      () =>
        makeTheBundle(order, (command) =>
          command.program === "rustup"
            ? outputOf(standIn)
            : computer.start(command),
        ),
      /^Error: rustup gave no cargo.* needs rustup/,
    );
    assert.equal(programOfTheWindowIn(place), "first build");
    assert.deepEqual(readdirSync(order.into), ["Hanji.app"]);
  });
}

test("a program with other processors: the build names it and leaves the bundle in place as it was", (context) => {
  const { computer, order, place } = worldOf(context);
  makeTheBundle(order, computer.start);
  computer.contentOfTheBuild = "second build";
  computer.processorsNamedBy = (program) =>
    program === "hanji-holder" ? "arm64" : "x86_64 arm64";
  assert.throws(
    () => makeTheBundle(order, computer.start),
    /hanji-holder is made for other processors: it names "arm64"/,
  );
  assert.equal(programOfTheWindowIn(place), "first build");
  assert.deepEqual(readdirSync(order.into), ["Hanji.app"]);
});

test("a program for one processor is told by its processors, also where its version cannot be asked", (context) => {
  const { computer, order } = worldOf(context);
  computer.processorsNamedBy = () => "x86_64";
  computer.failsAt = ({ program }) => program.includes("Hanji.app");
  assert.throws(
    () => makeTheBundle(order, computer.start),
    /hanji is made for other processors: it names "x86_64"/,
  );
});

test("nothing is built while the keychain holds no certificate of hanji", (context) => {
  const { computer, order } = worldOf(context);
  computer.listing = "     0 valid identities found\n";
  assert.throws(
    () => makeTheBundle(order, computer.start),
    /holds no certificate/,
  );
  assert.equal(computer.started.length, 1);
});
