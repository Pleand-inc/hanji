import { existsSync } from "node:fs";

import type { BuildFacts } from "hanji-bundle/build-facts";
import type { Command, Start } from "hanji-bundle/command";
import { placeOfAProgram, placeOfTheInformation } from "hanji-bundle/layout";
import { PROGRAMS } from "hanji-bundle/programs";
import { CODESIGN } from "hanji-bundle/signing";

export function commandsThatVerify(bundle: string) {
  const signed = [
    ...PROGRAMS.map((program) => placeOfAProgram(bundle, program)),
    bundle,
  ];
  return [
    {
      program: "/usr/bin/plutil",
      words: ["-lint", placeOfTheInformation(bundle)],
    },
    ...signed.map((place) => ({
      program: CODESIGN,
      words: ["--verify", "--strict", place],
    })),
  ] satisfies Command[];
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
