import {
  copyFileSync,
  existsSync,
  mkdirSync,
  renameSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";

import { NAME_OF_THE_ICON } from "hanji-bundle/icon";
import { type Information, propertyListOf } from "hanji-bundle/information";
import {
  PROGRAM_OF_THE_SERVICE,
  PROGRAMS,
  type Program,
} from "hanji-bundle/programs";
import { NAME_OF_THE_NOTICES } from "hanji-installer/notices";

export const NAME_OF_THE_BUNDLE = "Hanji.app";

export type Parts = {
  builtFileOf: (program: Program) => string;
  icon: string;
  information: Information;
  informationOfTheService: Information;
  notices: string;
};

export function placeOfTheService(bundle: string) {
  return join(bundle, "Contents", "Helpers", `${PROGRAM_OF_THE_SERVICE}.app`);
}

export function placeOfAProgram(bundle: string, program: Program) {
  const app =
    program === PROGRAM_OF_THE_SERVICE ? placeOfTheService(bundle) : bundle;
  return join(app, "Contents", "MacOS", program);
}

export function placeOfTheInformation(bundle: string) {
  return join(bundle, "Contents", "Info.plist");
}

export function placeOfTheIcon(bundle: string) {
  return join(bundle, "Contents", "Resources", NAME_OF_THE_ICON);
}

export function placeOfTheNotices(bundle: string) {
  return join(bundle, "Contents", "Resources", NAME_OF_THE_NOTICES);
}

function copyTheProgram(program: Program, builtFile: string, bundle: string) {
  if (!existsSync(builtFile)) {
    throw new Error(`the build made no ${program}: ${builtFile} was not found`);
  }
  const place = placeOfAProgram(bundle, program);
  mkdirSync(dirname(place), { recursive: true });
  copyFileSync(builtFile, place);
}

export function assemble(bundle: string, parts: Parts) {
  for (const program of PROGRAMS) {
    copyTheProgram(program, parts.builtFileOf(program), bundle);
  }
  mkdirSync(join(bundle, "Contents", "Resources"));
  copyFileSync(parts.icon, placeOfTheIcon(bundle));
  writeFileSync(placeOfTheNotices(bundle), parts.notices);
  writeFileSync(
    placeOfTheInformation(bundle),
    propertyListOf(parts.information),
  );
  writeFileSync(
    placeOfTheInformation(placeOfTheService(bundle)),
    propertyListOf(parts.informationOfTheService),
  );
}

export function putInPlace(finished: string, place: string, aside: string) {
  const isReplacing = existsSync(place);
  if (isReplacing) {
    renameSync(place, aside);
  }
  try {
    renameSync(finished, place);
  } catch (error) {
    if (isReplacing) {
      renameSync(aside, place);
    }
    throw error;
  }
}
