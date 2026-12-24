import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import { text } from "node:stream/consumers";
import { test } from "node:test";

import { makeTheBundle } from "hanji-bundle/bundling";
import { placeOfAProgram } from "hanji-bundle/layout";
import {
  ComputerOfATest,
  folderOf,
  repositoryIn,
} from "hanji-bundle/world-of-a-test";

function programThatWaitsForALine(build: string) {
  return `#!/bin/sh
echo "${build} started" >&2
read -r line
echo "$line in the ${build}"
` as const;
}

for (const program of ["hanji", "hanji-app", "hanji-holder"] as const) {
  test(`${program} goes on while a new build is put in place, and its next start is the new build`, async (context) => {
    const folder = folderOf(context);
    const computer = new ComputerOfATest(folder);
    const order = {
      repository: repositoryIn(folder),
      into: join(folder, "into"),
    };
    computer.contentOfTheBuild = programThatWaitsForALine("first build");
    const file = placeOfAProgram(
      makeTheBundle(order, computer.start).place,
      program,
    );
    const running = spawn(file);
    context.after(() => running.kill());
    await once(running.stderr, "data");

    computer.contentOfTheBuild = programThatWaitsForALine("second build");
    makeTheBundle(order, computer.start);
    assert.equal(running.exitCode, null);
    running.stdin.end("goes on\n");
    assert.equal(await text(running.stdout), "goes on in the first build\n");

    const next = spawnSync(file, { input: "begins\n", encoding: "utf8" });
    assert.equal(next.stdout, "begins in the second build\n");
  });
}
