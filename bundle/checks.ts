import { existsSync } from "node:fs";

import type { BuildFacts } from "hanji-bundle/build-facts";
import type { Command, Start } from "hanji-bundle/command";
import { LIPO } from "hanji-bundle/compiling";
import { PLUTIL } from "hanji-bundle/information";
import {
  placeOfAProgram,
  placeOfTheInformation,
  placeOfTheService,
} from "hanji-bundle/layout";
import { PROCESSORS, PROGRAMS } from "hanji-bundle/programs";
import { CODESIGN } from "hanji-bundle/signing";

export function commandsThatVerify(bundle: string) {
  const signed = [
    ...PROGRAMS.map((program) => placeOfAProgram(bundle, program)),
    bundle,
  ];
  return [
    {
      program: PLUTIL,
      words: [
        "-lint",
        placeOfTheInformation(bundle),
        placeOfTheInformation(placeOfTheService(bundle)),
      ],
    },
    ...signed.map((place) => ({
      program: CODESIGN,
      words: ["--verify", "--strict", "--verbose", place],
    })),
  ] satisfies Command[];
}

function processorsOf(place: string, start: Start) {
  return start({ program: LIPO, words: ["-archs", place] })
    .trim()
    .split(/\s+/)
    .toSorted()
    .join(" ");
}

export function refuseProgramsForOtherProcessors(bundle: string, start: Start) {
  const expected = PROCESSORS.toSorted().join(" ");
  for (const program of PROGRAMS) {
    const found = processorsOf(placeOfAProgram(bundle, program), start);
    if (found !== expected) {
      throw new Error(
        `${program} is made for other processors: it names "${found}" and not "${expected}"`,
      );
    }
  }
}

export function refuseProgramsOfAnotherBuild(
  bundle: string,
  { version, commit }: Pick<BuildFacts, "version" | "commit">,
  start: Start,
) {
  for (const program of PROGRAMS) {
    const place = placeOfAProgram(bundle, program);
    if (!existsSync(place)) {
      throw new Error(`the bundle lacks ${program}`);
    }
    const line = start({ program: place, words: ["--version"] }).trimEnd();
    const expected = `${program} ${version} ${commit}` as const;
    if (line !== expected) {
      throw new Error(
        `${program} is of another build: it printed "${line}" and not "${expected}"`,
      );
    }
  }
}
