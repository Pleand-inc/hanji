import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";

import { type BuildFacts, factsOfTheBuild } from "hanji-bundle/build-facts";
import {
  commandsThatVerify,
  refuseProgramsForOtherProcessors,
  refuseProgramsOfAnotherBuild,
} from "hanji-bundle/checks";
import type { Start } from "hanji-bundle/command";
import { buildThePrograms, joinedFileOf } from "hanji-bundle/compiling";
import { makeTheIcon, pictureOfTheRepository } from "hanji-bundle/icon";
import {
  informationOf,
  informationOfTheService,
} from "hanji-bundle/information";
import {
  assemble,
  NAME_OF_THE_BUNDLE,
  type Parts,
  putInPlace,
} from "hanji-bundle/layout";
import { noticesOfTheBundle } from "hanji-bundle/notices-of-the-bundle";
import {
  certificateThatSigned,
  commandsThatSign,
  identityThatSigns,
} from "hanji-bundle/signing";

export type Order = { repository: string; into: string };

function signAndCheck(bundle: string, identity: string, start: Start) {
  for (const command of [
    ...commandsThatSign(bundle, identity),
    ...commandsThatVerify(bundle),
  ]) {
    start(command);
  }
}

function assembleFrom(
  facts: BuildFacts,
  made: Pick<Parts, "icon" | "notices">,
  bundle: string,
) {
  assemble(bundle, {
    ...made,
    builtFileOf: (program) => joinedFileOf(program, facts.target),
    information: informationOf(facts),
    informationOfTheService: informationOfTheService(facts),
  });
}

export function makeTheBundle({ repository, into }: Order, start: Start) {
  const picture = pictureOfTheRepository(repository);
  const identity = identityThatSigns(start);
  const facts = factsOfTheBuild(repository, start);
  const notices = noticesOfTheBundle(repository, facts, start);
  buildThePrograms(repository, facts, start);
  mkdirSync(into, { recursive: true });
  const scratch = mkdtempSync(join(into, ".hanji-bundle-"));
  try {
    const finished = join(scratch, NAME_OF_THE_BUNDLE);
    const icon = makeTheIcon(picture, scratch, start);
    assembleFrom(facts, { icon, notices }, finished);
    signAndCheck(finished, identity, start);
    refuseProgramsForOtherProcessors(finished, start);
    refuseProgramsOfAnotherBuild(finished, facts, start);
    const { fingerprint256 } = certificateThatSigned(finished, scratch, start);
    const place = join(into, NAME_OF_THE_BUNDLE);
    putInPlace(finished, place, join(scratch, "replaced.app"));
    return {
      place,
      version: facts.version,
      commit: facts.commit,
      certificate: fingerprint256,
    };
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
