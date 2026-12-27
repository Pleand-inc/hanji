import assert from "node:assert/strict";
import { test } from "node:test";

import { outputOf } from "hanji-bundle/command";

test("a command gives what it wrote, with the variables that were added", () => {
  assert.equal(
    outputOf({
      program: "/bin/sh",
      words: ["-c", 'printf %s "$HANJI_COMMIT"'],
      environment: { HANJI_COMMIT: "0123abc" },
    }),
    "0123abc",
  );
});

test("a command runs in the folder that it names", () => {
  assert.equal(
    outputOf({ program: "/bin/pwd", words: [], folder: "/" }),
    "/\n",
  );
});

test("a command that fails is refused with its status", () => {
  assert.throws(
    () => outputOf({ program: "/bin/sh", words: ["-c", "exit 3"] }),
    /\/bin\/sh ended with 3/,
  );
});

test("a program that is not there is named", () => {
  assert.throws(
    () => outputOf({ program: "/no/such/program", words: [] }),
    /\/no\/such\/program was not started/,
  );
});
