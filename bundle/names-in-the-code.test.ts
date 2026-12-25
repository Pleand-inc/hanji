import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { outputOf } from "hanji-bundle/command";

const REPOSITORY = resolve(import.meta.dirname, "..");

const FILE_OF_CODE = /\.(?:rs|ts|swift|scm|qnt|lean|json|jsonc|toml|ya?ml|sh)$/;

const FILE_OF_THE_TESTS = /(?:^|\/)[Tt]ests\/|\.test\.ts$|-of-a-test\.ts$/;

const FOLDER_OF_THE_UNITS = "units/";

function filesOfCode() {
  return outputOf({
    program: "git",
    words: [
      "-C",
      REPOSITORY,
      "ls-files",
      "-z",
      "--cached",
      "--others",
      "--exclude-standard",
      "--deduplicate",
    ],
  })
    .split("\0")
    .filter(
      (file) =>
        FILE_OF_CODE.test(file) &&
        !FILE_OF_THE_TESTS.test(file) &&
        !file.startsWith(FOLDER_OF_THE_UNITS),
    );
}

test("the file of the command that compares the memory names herdr, and no other file of code does", () => {
  const files = filesOfCode();
  assert.ok(files.includes("bundle/compare-memory.ts"));
  assert.ok(files.includes("crates/hanji-app/src/main.rs"));
  assert.deepEqual(
    files.filter((file) =>
      /herdr/i.test(readFileSync(join(REPOSITORY, file), "utf8")),
    ),
    ["bundle/compared-programs.ts"],
  );
});
