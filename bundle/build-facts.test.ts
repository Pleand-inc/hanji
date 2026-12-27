import assert from "node:assert/strict";
import { test } from "node:test";

import { factsOfTheBuild } from "hanji-bundle/build-facts";
import type { Command } from "hanji-bundle/command";
import { CARGO_OF_RUSTUP, COMMIT, VERSION } from "hanji-bundle/world-of-a-test";

function computerWith(versions: string[], commit: string) {
  return ({ program }: Command) => {
    switch (program) {
      case "rustup":
        return `${CARGO_OF_RUSTUP.program}\n`;
      case "git":
        return `${commit}\n`;
      default:
        return JSON.stringify({
          target_directory: "/target",
          packages: versions.map((version) => ({ name: "crate", version })),
        });
    }
  };
}

test("the build has the version of the crates, the commit, the folder of cargo and the cargo of rustup", () => {
  assert.deepEqual(
    factsOfTheBuild("/hanji", computerWith([VERSION, VERSION], COMMIT)),
    {
      version: VERSION,
      commit: COMMIT,
      target: "/target",
      cargo: CARGO_OF_RUSTUP,
    },
  );
});

test("the tools of a build: rustup is asked in the folder bundle, and its cargo describes the workspace with the compiler beside it", () => {
  const started = new Array<Command>();
  const answerTo = computerWith([VERSION], COMMIT);
  factsOfTheBuild("/hanji", (command) => {
    started.push(command);
    return answerTo(command);
  });
  assert.deepEqual(started[0], {
    program: "rustup",
    words: ["which", "cargo"],
    folder: "/hanji/bundle",
  });
  assert.partialDeepStrictEqual(started[1], {
    ...CARGO_OF_RUSTUP,
    words: ["metadata"],
  });
});

test("a rustup that names no place of a cargo is refused", () => {
  assert.throws(
    () => factsOfTheBuild("/hanji", () => "\n"),
    /^Error: rustup gave no cargo/,
  );
});

test("a build of a changed checkout says so in its commit", () => {
  const start = computerWith([VERSION], `${COMMIT}-dirty`);
  assert.equal(factsOfTheBuild("/hanji", start).commit, `${COMMIT}-dirty`);
});

test("crates of two versions are refused", () => {
  assert.throws(
    () => factsOfTheBuild("/hanji", computerWith([VERSION, "1.0.0"], COMMIT)),
    /the crates have not one version: 7\.8\.9, 1\.0\.0/,
  );
});

test("a workspace without a crate is refused", () => {
  assert.throws(
    () => factsOfTheBuild("/hanji", computerWith([], COMMIT)),
    /the crates have not one version/,
  );
});

test("a version and a commit that a Swift string would not hold as they are are refused", () => {
  assert.throws(() =>
    factsOfTheBuild("/hanji", computerWith(['1.0.0"'], COMMIT)),
  );
  assert.throws(() =>
    factsOfTheBuild("/hanji", computerWith([VERSION], `${COMMIT}"`)),
  );
});
