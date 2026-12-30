import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { outputOf } from "hanji-bundle/command";
import {
  commandThatBuilds,
  commandThatJoins,
  textOfTheFileOfTheBuild,
} from "hanji-bundle/compiling";
import { PROCESSORS, type Program, PROGRAMS } from "hanji-bundle/programs";
import {
  CARGO_OF_RUSTUP,
  COMMIT,
  folderOf,
  repositoryIn,
  VERSION,
} from "hanji-bundle/world-of-a-test";

const REPOSITORY = resolve(import.meta.dirname, "..");
const IMPORTS = /^.*\bimport\b.*$/gm;

const facts = {
  version: VERSION,
  commit: COMMIT,
  target: "/target",
  cargo: CARGO_OF_RUSTUP,
};

for (const program of ["hanji-app", "hanji-holder"] as const) {
  for (const [processor, target] of [
    ["arm64", "aarch64-apple-darwin"],
    ["x86_64", "x86_64-apple-darwin"],
  ] as const) {
    test(`the tools of a build: the cargo of rustup builds the program ${program} alone for ${target} and the oldest macOS, with the compiler beside it and the commit`, () => {
      assert.deepEqual(
        commandThatBuilds({ program, processor }, "/hanji", facts),
        {
          program: "/tools/bin/cargo",
          words: [
            "build",
            "--release",
            "--locked",
            "--manifest-path",
            "/hanji/Cargo.toml",
            "--target",
            target,
            "-p",
            program,
            "--bin",
            program,
          ],
          environment: {
            RUSTC: "/tools/bin/rustc",
            HANJI_COMMIT: COMMIT,
            MACOSX_DEPLOYMENT_TARGET: "14.0",
          },
        },
      );
    });
  }
}

for (const processor of ["arm64", "x86_64"] as const) {
  test(`swiftc builds the program of the window from its sources for ${processor} and the oldest macOS`, (context) => {
    const repository = repositoryIn(folderOf(context));
    const { program, words } = commandThatBuilds(
      { program: "hanji", processor },
      repository,
      facts,
    );
    assert.equal(program, "swiftc");
    assert.deepEqual(words.slice(words.indexOf("-target")), [
      "-target",
      `${processor}-apple-macos14.0`,
      "-o",
      `/target/swift/${processor}/hanji`,
      join(repository, "swift", "hanji", "Sources", "main.swift"),
    ]);
  });
}

for (const [program, sources] of [
  ["hanji-enclave", ["Enclave.swift", "main.swift"]],
  ["hanji-service", ["main.swift"]],
] as const) {
  test(`swiftc builds ${program} with the written file of the build in place of the tracked one`, (context) => {
    const repository = repositoryIn(folderOf(context));
    const { words } = commandThatBuilds(
      { program, processor: "arm64" },
      repository,
      facts,
    );
    assert.deepEqual(words.slice(words.indexOf("-o") + 1), [
      `/target/swift/arm64/${program}`,
      "/target/swift/Build.swift",
      ...sources.map((source) =>
        join(repository, "swift", program, "Sources", source),
      ),
    ]);
  });
}

for (const [program, files] of [
  [
    "hanji-app",
    [
      "/target/aarch64-apple-darwin/release/hanji-app",
      "/target/x86_64-apple-darwin/release/hanji-app",
    ],
  ],
  ["hanji", ["/target/swift/arm64/hanji", "/target/swift/x86_64/hanji"]],
] as const) {
  test(`lipo joins the two files of ${program}`, () => {
    assert.deepEqual(commandThatJoins(program, "/target"), {
      program: "/usr/bin/lipo",
      words: ["-create", "-output", `/target/joined/${program}`, ...files],
    });
  });
}

function versionOfRustIn(fileOfTheTools: string) {
  return /^channel = "([^"]+)"$/m.exec(fileOfTheTools)?.[1];
}

test("the file of the tools names the version of Rust that the file of the web names, and both targets", () => {
  const [bundle = "", web = ""] = ["bundle", "web"].map((folder) =>
    readFileSync(join(REPOSITORY, folder, "rust-toolchain.toml"), "utf8"),
  );
  assert.notEqual(versionOfRustIn(web), undefined);
  assert.equal(versionOfRustIn(bundle), versionOfRustIn(web));
  assert.match(
    bundle,
    /^targets = \["aarch64-apple-darwin", "x86_64-apple-darwin"\]$/m,
  );
});

function cratesThatCargoBuildsWith(words: string[]) {
  return outputOf({
    program: "cargo",
    words: [
      "tree",
      ...words.slice(words.indexOf("--locked"), words.indexOf("--bin")),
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
  return PROCESSORS.map((processor) => {
    const { program: builder, words } = commandThatBuilds(
      { program, processor },
      REPOSITORY,
      facts,
    );
    return builder === CARGO_OF_RUSTUP.program
      ? cratesThatCargoBuildsWith(words)
      : [...words, ...importsOfTheSourcesIn(words)].join("\n");
  }).join("\n");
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

function filesOfTheRepositoryIn(list: string) {
  const crates = foldersOfTheCratesIn(list);
  return crates.length > 0
    ? [...crates, join(REPOSITORY, "configuration")].flatMap(filesBelow)
    : list
        .split("\n")
        .filter(
          (line) => line.startsWith(REPOSITORY) && line.endsWith(".swift"),
        );
}

for (const program of PROGRAMS) {
  test(`${program} is built from no crate and no file that names herdr`, () => {
    const list = whatIsBuiltInto(program);
    const files = filesOfTheRepositoryIn(list);
    assert.ok(files.length > 0);
    assert.doesNotMatch(list, /herdr/i);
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
