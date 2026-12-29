import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { placesOfTheOtherVersionsIn } from "hanji-bundle/other-versions";

export type Say = (sentence: string) => void;

export type Given = {
  app: string;
  folderOfThePackage: string;
  folderOfTheOtherVersions: string;
};

function theOnePackageIn(folder: string) {
  const names = readdirSync(folder);
  const [name] = names;
  if (name === undefined || names.length > 1 || !name.endsWith(".pkg")) {
    throw new Error(
      `${folder} does not hold one package alone: ${names.join(", ")}`,
    );
  }
  return join(folder, name);
}

export function whatIsTried(given: Given, scratch: string) {
  const others = placesOfTheOtherVersionsIn(given.folderOfTheOtherVersions);
  for (const place of Object.values(others)) {
    if (!existsSync(place)) {
      throw new Error(`the trial needs ${place}, which is missing`);
    }
  }
  return {
    app: given.app,
    file: theOnePackageIn(given.folderOfThePackage),
    others,
    scratch,
  };
}

export type Tried = ReturnType<typeof whatIsTried>;
