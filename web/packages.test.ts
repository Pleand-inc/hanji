import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { FOLDER_OF_THE_WEB, REPOSITORY } from "hanji-web/folders";

const FILE_THAT_CAN_NAME_A_TARGET =
  /(?:^|\/)(?:Cargo\.toml|rust-toolchain(?:\.toml)?|\.cargo\/.*)$/u;

function packagesLockedIn(folder: string) {
  const text = readFileSync(join(folder, "Cargo.lock"), "utf8");
  return new Set(
    [...text.matchAll(/^name = "(?<name>[^"]+)"$/gmu)].flatMap(
      ({ groups }) => groups?.name ?? [],
    ),
  );
}

function filesOfTheRepository() {
  const { status, stdout } = spawnSync(
    "git",
    ["ls-files", "-z", "--cached", "--others", "--exclude-standard"],
    { cwd: REPOSITORY, encoding: "utf8" },
  );
  assert.equal(status, 0);
  return stdout.split("\0").filter((file) => file !== "");
}

test("the lock file of the web holds the packages that only the build for the web takes, and that of the app none", () => {
  const ofTheWeb = packagesLockedIn(FOLDER_OF_THE_WEB);
  const ofTheApp = packagesLockedIn(REPOSITORY);
  assert.ok(ofTheWeb.has("wasm-bindgen"));
  assert.ok(ofTheWeb.has("wasm-bindgen-cli-support"));
  assert.ok(ofTheApp.has("hanji-configuration"));
  assert.deepEqual(
    [...ofTheApp].filter((name) =>
      /^(?:hanji-web|wasm|walrus|js-sys|web-sys)/u.test(name),
    ),
    [],
  );
});

test("no file outside the folder of the web asks for a target for the web, and the app's workspace leaves that folder out", () => {
  const files = filesOfTheRepository().filter((file) =>
    FILE_THAT_CAN_NAME_A_TARGET.test(file),
  );
  const outside = files.filter((file) => !file.startsWith("web/"));
  assert.ok(files.includes("web/rust-toolchain.toml"));
  assert.ok(outside.includes("Cargo.toml"));
  assert.deepEqual(
    outside.filter((file) =>
      /wasm/iu.test(readFileSync(join(REPOSITORY, file), "utf8")),
    ),
    [],
  );
  const workspace = readFileSync(join(REPOSITORY, "Cargo.toml"), "utf8");
  assert.match(workspace, /^members = \["crates\/\*"\]$/mu);
  assert.match(workspace, /^exclude = \[.*"web".*\]$/mu);
});
