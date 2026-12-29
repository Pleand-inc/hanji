import {
  copyFileSync,
  existsSync,
  mkdirSync,
  renameSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";

import { NAME_OF_THE_ICON } from "hanji-bundle/icon";
import { type Information, propertyListOf } from "hanji-bundle/information";
import { PROGRAMS, type Program } from "hanji-bundle/programs";
import { NAME_OF_THE_NOTICES } from "hanji-installer/notices";

export const NAME_OF_THE_BUNDLE = "Hanji.app";

export type Parts = {
  builtFileOf: (program: Program) => string;
  icon: string;
  information: Information;
  notices: string;
};

export function placeOfAProgram(bundle: string, program: Program) {
  return join(bundle, "Contents", "MacOS", program);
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
  copyFileSync(builtFile, placeOfAProgram(bundle, program));
}

export function assemble(bundle: string, parts: Parts) {
  mkdirSync(join(bundle, "Contents", "MacOS"), { recursive: true });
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
