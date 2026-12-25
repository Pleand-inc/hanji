import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { outputOf } from "hanji-bundle/command";
import {
  commandThatBuilds,
  textOfTheFileOfTheBuild,
} from "hanji-bundle/compiling";
import { type Program, PROGRAMS } from "hanji-bundle/programs";
import {
  COMMIT,
  folderOf,
  repositoryIn,
  VERSION,
} from "hanji-bundle/world-of-a-test";

const REPOSITORY = resolve(import.meta.dirname, "..");
const IMPORTS = /^.*\bimport\b.*$/gm;

const facts = { version: VERSION, commit: COMMIT, target: "/target" };

for (const program of ["hanji-app", "hanji-holder"] as const) {
  test(`cargo builds ${program} for the oldest macOS with the commit`, () => {
    assert.deepEqual(commandThatBuilds(program, "/hanji", facts), {
      program: "cargo",
      words: [
        "build",
        "--release",
        "--locked",
        "--manifest-path",
        "/hanji/Cargo.toml",
        "-p",
        program,
      ],
      environment: { HANJI_COMMIT: COMMIT, MACOSX_DEPLOYMENT_TARGET: "14.0" },
    });
  });
}

test("swiftc builds the program of the window from its sources for the oldest macOS", (context) => {
  const repository = repositoryIn(folderOf(context));
  const { program, words } = commandThatBuilds("hanji", repository, facts);
  assert.equal(program, "swiftc");
  assert.match(
    words[words.indexOf("-target") + 1] ?? "",
    /^(arm64|x86_64)-apple-macos14\.0$/,
  );
  assert.deepEqual(words.slice(words.indexOf("-o") + 1), [
    "/target/swift/hanji",
    join(repository, "swift", "hanji", "Sources", "main.swift"),
  ]);
});

test("swiftc builds the program of the enclave with the written file of the build in place of the tracked one", (context) => {
  const repository = repositoryIn(folderOf(context));
  const sources = join(repository, "swift", "hanji-enclave", "Sources");
  const { words } = commandThatBuilds("hanji-enclave", repository, facts);
  assert.deepEqual(words.slice(words.indexOf("-o") + 1), [
    "/target/swift/hanji-enclave",
    "/target/swift/Build.swift",
    join(sources, "Enclave.swift"),
    join(sources, "main.swift"),
  ]);
});

function cratesThatCargoBuildsWith(words: string[]) {
  return outputOf({
    program: "cargo",
    words: [
      "tree",
      ...words.slice(words.indexOf("--locked")),
      "--edges",
      "normal,build",
      "--prefix",
      "none",
      "--format",
      "{p}",
    ],
  });
}

function importsOfTheSourcesIn(words: string[]) {
  return words
    .filter((word) => word.startsWith(REPOSITORY) && word.endsWith(".swift"))
    .flatMap((source) => readFileSync(source, "utf8").match(IMPORTS) ?? []);
}

function whatIsBuiltInto(program: Program) {
  const { program: builder, words } = commandThatBuilds(
    program,
    REPOSITORY,
    facts,
  );
  return builder === "cargo"
    ? cratesThatCargoBuildsWith(words)
    : [...words, ...importsOfTheSourcesIn(words)].join("\n");
}

for (const program of PROGRAMS) {
  test(`${program} is built from neither libghostty-vt nor the crate that compares with it`, () => {
    const list = whatIsBuiltInto(program);
    assert.ok(list.includes(program));
    assert.doesNotMatch(list, /ghostty|hanji-engine-reference/i);
  });
}

function foldersOfTheCratesIn(list: string) {
  return Array.from(list.matchAll(/ \((\/[^)]+)\)$/gm), ([, folder = ""]) =>
    join(folder, "src"),
  );
}

function filesBelow(folder: string) {
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
}

function filesOfTheRepositoryIn(program: Program) {
  const { program: builder, words } = commandThatBuilds(
    program,
    REPOSITORY,
    facts,
  );
  return builder === "cargo"
    ? [
        ...foldersOfTheCratesIn(cratesThatCargoBuildsWith(words)),
        join(REPOSITORY, "configuration"),
      ].flatMap(filesBelow)
    : words.filter(
        (word) => word.startsWith(REPOSITORY) && word.endsWith(".swift"),
      );
}

for (const program of PROGRAMS) {
  test(`${program} is built from no crate and no file that names herdr`, () => {
    const files = filesOfTheRepositoryIn(program);
    assert.ok(files.length > 0);
    assert.doesNotMatch(whatIsBuiltInto(program), /herdr/i);
    for (const file of files) {
      assert.doesNotMatch(readFileSync(file, "utf8"), /herdr/i, file);
    }
  });
}

test("the written file of the build holds the version and the commit", () => {
  assert.equal(
    textOfTheFileOfTheBuild(facts),
    `enum Build {\n  static let version = "${VERSION}"\n  static let commit = "${COMMIT}"\n}\n`,
  );
});
