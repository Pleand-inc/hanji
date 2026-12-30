import { copyFileSync } from "node:fs";
import { join } from "node:path";

import { commandsThatVerify } from "hanji-bundle/checks";
import { outputOf } from "hanji-bundle/command";
import {
  informationOf,
  informationOfTheService,
  propertyListOf,
} from "hanji-bundle/information";
import {
  NAME_OF_THE_BUNDLE,
  placeOfAProgram,
  placeOfTheIcon,
  placeOfTheInformation,
  placeOfTheNotices,
  placeOfTheService,
} from "hanji-bundle/layout";
import { PROGRAMS } from "hanji-bundle/programs";
import { commandsThatSign } from "hanji-bundle/signing";
import { COMMIT, write } from "hanji-bundle/world-of-a-test";

const PROGRAM_OF_MACOS = "/usr/bin/true";

const IDENTITY_WITHOUT_A_CERTIFICATE = "-";

export function wholeAppIn(folder: string, version: string) {
  const app = join(folder, NAME_OF_THE_BUNDLE);
  write(
    placeOfTheInformation(app),
    propertyListOf(informationOf({ version, commit: COMMIT })),
  );
  write(
    placeOfTheInformation(placeOfTheService(app)),
    propertyListOf(informationOfTheService({ version, commit: COMMIT })),
  );
  write(placeOfTheIcon(app), "the icon");
  write(placeOfTheNotices(app), "the licenses");
  for (const program of PROGRAMS) {
    const place = placeOfAProgram(app, program);
    write(place, "");
    copyFileSync(PROGRAM_OF_MACOS, place);
  }
  for (const command of [
    ...commandsThatSign(app, IDENTITY_WITHOUT_A_CERTIFICATE),
    ...commandsThatVerify(app),
  ]) {
    outputOf(command);
  }
  return app;
}
