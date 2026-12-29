import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Start } from "hanji-bundle/command";
import { KEYS_OF_THE_VERSION, PLUTIL } from "hanji-bundle/information";
import { NAME_OF_THE_BUNDLE, placeOfTheInformation } from "hanji-bundle/layout";
import { DITTO, makeThePackage, nameOfThePackage } from "hanji-bundle/package";
import { commandsThatSign, identityThatSigns } from "hanji-bundle/signing";

export const LOWER_VERSION = "0.0.1";

export const HIGHER_VERSION = "1000.0.0";

const FILE_OF_THE_OTHER_VERSIONS = "OF-ANOTHER-VERSION.txt";

export function placesOfTheOtherVersionsIn(folder: string) {
  return {
    lower: join(folder, LOWER_VERSION, NAME_OF_THE_BUNDLE),
    higher: join(folder, HIGHER_VERSION, NAME_OF_THE_BUNDLE),
    lowerPackage: join(folder, nameOfThePackage(LOWER_VERSION)),
  };
}

function giveTheVersion(app: string, version: string, start: Start) {
  for (const key of KEYS_OF_THE_VERSION) {
    start({
      program: PLUTIL,
      words: ["-replace", key, "-string", version, placeOfTheInformation(app)],
    });
  }
  writeFileSync(
    join(app, "Contents", "Resources", FILE_OF_THE_OTHER_VERSIONS),
    `${version}\n`,
  );
}

export function makeTheOtherVersions(app: string, into: string, start: Start) {
  const places = placesOfTheOtherVersionsIn(into);
  const identity = identityThatSigns(start);
  mkdirSync(into, { recursive: true });
  for (const [place, version] of [
    [places.lower, LOWER_VERSION],
    [places.higher, HIGHER_VERSION],
  ] as const) {
    start({ program: DITTO, words: [app, place] });
    giveTheVersion(place, version, start);
    for (const command of commandsThatSign(place, identity)) {
      start(command);
    }
  }
  return makeThePackage(places.lower, into, start);
}
