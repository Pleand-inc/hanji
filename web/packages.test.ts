import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { FOLDER_OF_THE_WEB, REPOSITORY } from "hanji-web/folders";
import { outputOfCargo } from "hanji-web/toolchain";

const FILES_THAT_ASK_FOR_NO_TARGET = [
  ".github/workflows",
  "*.md",
  "*Cargo.lock",
  "pnpm-lock.yaml",
] as const;
const PACKAGE_FOR_THE_WEB = /^(?:hanji-web|wasm|walrus|js-sys|web-sys)/u;
const TARGETS_OF_THE_APP = [
  "aarch64-apple-darwin",
  "x86_64-apple-darwin",
  "x86_64-pc-windows-msvc",
] as const;

function packagesLockedForTheWeb() {
  const text = readFileSync(join(FOLDER_OF_THE_WEB, "Cargo.lock"), "utf8");
  return new Set(
    [...text.matchAll(/^name = "(?<name>[^"]+)"$/gmu)].flatMap(
      ({ groups }) => groups?.name ?? [],
    ),
  );
}

function packagesOfTheApp(target: (typeof TARGETS_OF_THE_APP)[number]) {
  const lines = outputOfCargo([
    "tree",
    "--locked",
    "--workspace",
    "--manifest-path",
    join(REPOSITORY, "Cargo.toml"),
    "--target",
    target,
    "--edges",
    "normal,build,dev",
    "--prefix",
    "none",
  ]).split("\n");
  return new Set(lines.map((line) => line.replace(/ .*$/u, "")));
}

function filesThatNameATargetForTheWeb() {
  const { status, stdout } = spawnSync(
    "git",
    [
      "grep",
      "--untracked",
      "--files-with-matches",
      "--extended-regexp",
      "wasm(32|64)",
      "--",
      ".",
      ...FILES_THAT_ASK_FOR_NO_TARGET.map((files) => `:!${files}` as const),
    ],
    { cwd: REPOSITORY, encoding: "utf8" },
  );
  assert.equal(status, 0);
  return stdout.split("\n").filter((file) => file !== "");
}

test("the lock file of the web holds the packages that the build for the web takes", () => {
  const locked = packagesLockedForTheWeb();
  assert.ok(locked.has("wasm-bindgen"));
  assert.ok(locked.has("wasm-bindgen-cli-support"));
});

for (const target of TARGETS_OF_THE_APP) {
  test(`the app and its tests take no package for the web on ${target}`, () => {
    const packages = packagesOfTheApp(target);
    assert.ok(packages.has("hanji-configuration"));
    assert.deepEqual(
      [...packages].filter((name) => PACKAGE_FOR_THE_WEB.test(name)),
      [],
    );
  });
}

test("no file outside the folder of the web asks for a target for the web, and the app's workspace leaves that folder out", () => {
  const naming = filesThatNameATargetForTheWeb();
  assert.ok(naming.includes("web/rust-toolchain.toml"));
  assert.deepEqual(
    naming.filter((file) => !file.startsWith("web/")),
    [],
  );
  const workspace = readFileSync(join(REPOSITORY, "Cargo.toml"), "utf8");
  assert.match(workspace, /^members = \["crates\/\*"\]$/mu);
  assert.match(workspace, /^exclude = \[.*"web".*\]$/mu);
});
