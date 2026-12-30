import assert from "node:assert/strict";
import { basename, join } from "node:path";
import { test } from "node:test";

import {
  commandsThatVerify,
  refuseProgramsForOtherProcessors,
  refuseProgramsOfAnotherBuild,
} from "hanji-bundle/checks";
import type { Command } from "hanji-bundle/command";
import { placeOfAProgram } from "hanji-bundle/layout";
import { PROGRAMS, type Program } from "hanji-bundle/programs";
import { COMMIT, folderOf, VERSION, write } from "hanji-bundle/world-of-a-test";

const facts = { version: VERSION, commit: COMMIT };

function bundleWith(programs: readonly Program[], folder: string) {
  const bundle = join(folder, "Hanji.app");
  for (const program of programs) {
    write(placeOfAProgram(bundle, program), "");
  }
  return bundle;
}

function lineOf({ program }: Command) {
  return `${basename(program)} ${VERSION} ${COMMIT}\n`;
}

test("five programs of one build pass", (context) => {
  const bundle = bundleWith(PROGRAMS, folderOf(context));
  refuseProgramsOfAnotherBuild(bundle, facts, lineOf);
});

for (const missing of PROGRAMS) {
  test(`a bundle without ${missing} is refused`, (context) => {
    const others = PROGRAMS.filter((program) => program !== missing);
    const bundle = bundleWith(others, folderOf(context));
    assert.throws(
      () => {
        refuseProgramsOfAnotherBuild(bundle, facts, lineOf);
      },
      new RegExp(`the bundle lacks ${missing}$`),
    );
  });
}

for (const [difference, line] of [
  ["version", `hanji-holder 1.0.0 ${COMMIT}`],
  ["commit", `hanji-holder ${VERSION} unbuilt`],
] as const) {
  test(`a program with another ${difference} is refused`, (context) => {
    const bundle = bundleWith(PROGRAMS, folderOf(context));
    assert.throws(() => {
      refuseProgramsOfAnotherBuild(bundle, facts, (command) =>
        command.program.endsWith("hanji-holder") ? line : lineOf(command),
      );
    }, /hanji-holder is of another build/);
  });
}

for (const found of ["arm64 x86_64", "x86_64 arm64"]) {
  test(`programs that name ${found} pass`, () => {
    refuseProgramsForOtherProcessors("/Hanji.app", () => `${found}\n`);
  });
}

for (const program of PROGRAMS) {
  for (const found of ["arm64", "x86_64", "arm64 arm64e x86_64"]) {
    test(`a program with other processors: ${program} that names ${found} is refused`, () => {
      const place = placeOfAProgram("/Hanji.app", program);
      assert.throws(
        () => {
          refuseProgramsForOtherProcessors("/Hanji.app", ({ words }) =>
            words.includes(place) ? `${found}\n` : "x86_64 arm64\n",
          );
        },
        new RegExp(`^Error: ${program} is made for .* names "${found}"`),
      );
    });
  }
}

test("the two property lists, each program and the bundle are verified", () => {
  assert.deepEqual(
    commandsThatVerify("/Hanji.app").map(({ words }) => words.join(" ")),
    [
      "-lint /Hanji.app/Contents/Info.plist /Hanji.app/Contents/Helpers/hanji-service.app/Contents/Info.plist",
      "--verify --strict --verbose /Hanji.app/Contents/MacOS/hanji",
      "--verify --strict --verbose /Hanji.app/Contents/MacOS/hanji-app",
      "--verify --strict --verbose /Hanji.app/Contents/MacOS/hanji-holder",
      "--verify --strict --verbose /Hanji.app/Contents/MacOS/hanji-enclave",
      "--verify --strict --verbose /Hanji.app/Contents/Helpers/hanji-service.app/Contents/MacOS/hanji-service",
      "--verify --strict --verbose /Hanji.app",
    ],
  );
});
