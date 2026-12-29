import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, before, test, type TestContext } from "node:test";

import { outputOf } from "hanji-bundle/command";
import {
  commandThatBuilds,
  fileOfTheSlice,
  type Slice,
} from "hanji-bundle/compiling";
import { PROGRAM_OF_THE_WINDOW } from "hanji-bundle/programs";
import {
  CARGO_OF_RUSTUP,
  COMMIT,
  folderOf,
  VERSION,
  write,
  writeAProgram,
} from "hanji-bundle/world-of-a-test";

const REPOSITORY = resolve(import.meta.dirname, "..");

const MILLISECONDS_FOR_A_COMMAND = 60_000;

const ONE_LINE_THAT_NAMES_THE_APP = /^[^\n]*hanji-app[^\n]*\n$/;

const APP_THAT_TELLS_ITS_WORDS = `#!/bin/sh
printf '%s\\0' "$@"
`;

const APP_THAT_ANSWERS_WITH_ITS_INPUT = `#!/bin/sh
cat
echo "my.lisp has a fault" >&2
exit 3
`;

const APP_THAT_ENDS_ITSELF_WITH_A_SIGNAL = `#!/bin/sh
kill -9 $$
`;

const target = mkdtempSync(join(tmpdir(), "hanji-window-of-a-test-"));

const slice = {
  program: PROGRAM_OF_THE_WINDOW,
  processor: process.arch === "arm64" ? "arm64" : "x86_64",
} as const satisfies Slice;

const built = fileOfTheSlice(slice, target);

before(() => {
  mkdirSync(dirname(built), { recursive: true });
  outputOf(
    commandThatBuilds(slice, REPOSITORY, {
      version: VERSION,
      commit: COMMIT,
      target,
      cargo: CARGO_OF_RUSTUP,
    }),
  );
});

after(() => {
  rmSync(target, { recursive: true, force: true });
});

function placesIn(context: TestContext) {
  const folder = folderOf(context);
  const hanji = join(folder, "hanji");
  copyFileSync(built, hanji);
  return { hanji, app: join(folder, "hanji-app") };
}

function answerOf(hanji: string, words: string[], input = "") {
  const { status, stdout, stderr } = spawnSync(hanji, words, {
    encoding: "utf8",
    input,
    timeout: MILLISECONDS_FOR_A_COMMAND,
  });
  return { status, stdout, stderr };
}

function assertThatNoAppAnswered({
  status,
  stdout,
  stderr,
}: ReturnType<typeof answerOf>) {
  assert.equal(stdout, "");
  assert.match(stderr, ONE_LINE_THAT_NAMES_THE_APP);
  assert.equal(status, 1);
}

for (const [scenario, words] of [
  ["a Korean name in composed letters", ["draw", "창/탭 여럿"]],
  [
    "a word whose letters were given taken apart",
    ["draw", "\u1112\u1161\u11AB"],
  ],
  [
    "words with signs that a shell reads",
    ["check", "my file", "", "$(id)", `'"`, String.raw`%s\101`, "*", "end\n"],
  ],
] as const) {
  test(`hanji-app gets ${scenario} with the code points that hanji was given`, (context) => {
    const { hanji, app } = placesIn(context);
    writeAProgram(app, APP_THAT_TELLS_ITS_WORDS);
    assert.deepEqual(answerOf(hanji, [...words]), {
      status: 0,
      stdout: words.map((word) => `${word}\0` as const).join(""),
      stderr: "",
    });
  });
}

test("words that a start cannot carry start no hanji-app", (context) => {
  const { hanji, app } = placesIn(context);
  writeAProgram(app, APP_THAT_ANSWERS_WITH_ITS_INPUT);
  assertThatNoAppAnswered(answerOf(hanji, ["check", "a".repeat(300_000)]));
});

test("hanji-app reads the input of a command and gives its outputs and its status", (context) => {
  const { hanji, app } = placesIn(context);
  writeAProgram(app, APP_THAT_ANSWERS_WITH_ITS_INPUT);
  assert.deepEqual(answerOf(hanji, ["format"], "(tab\n  '창)\n"), {
    status: 3,
    stdout: "(tab\n  '창)\n",
    stderr: "my.lisp has a fault\n",
  });
});

test("a signal that ended hanji-app is told as 128 and its number", (context) => {
  const { hanji, app } = placesIn(context);
  writeAProgram(app, APP_THAT_ENDS_ITSELF_WITH_A_SIGNAL);
  assert.equal(answerOf(hanji, ["format"]).status, 137);
});

test("a hanji-app that may not be run is told in one line", (context) => {
  const { hanji, app } = placesIn(context);
  write(app, APP_THAT_TELLS_ITS_WORDS);
  assertThatNoAppAnswered(answerOf(hanji, ["draw", "--list"]));
});

test("a hanji-app that is not there is told in one line", (context) => {
  assertThatNoAppAnswered(
    answerOf(placesIn(context).hanji, ["draw", "--list"]),
  );
});
