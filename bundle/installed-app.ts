import { join } from "node:path";

import type { Entry } from "hanji-bundle/entries";
import { NAME_OF_THE_BUNDLE, placeOfAProgram } from "hanji-bundle/layout";
import type { Mac } from "hanji-bundle/mac";
import { PROGRAMS, PROGRAMS_IN_SWIFT } from "hanji-bundle/programs";

const ROOT = "0";

const ADMINISTRATORS = "80";

const RIGHT_OF_THE_GROUP_TO_WRITE = 0o020;

const RIGHT_OF_OTHERS_TO_WRITE = 0o002;

const RIGHT_OF_EACH_TO_READ = 0o444;

const RIGHT_OF_EACH_TO_ENTER_OR_RUN = 0o111;

const FOLDERS_OF_THE_SYSTEM = ["/usr/lib/", "/System/Library/"];

const PLACES_OF_THE_PROGRAMS = PROGRAMS.map((program) =>
  placeOfAProgram("", program),
);

function filesOf(entries: Entry[]) {
  return new Map(
    entries
      .filter(({ kind }) => kind !== "folder")
      .map(({ path, content }) => [path, content]),
  );
}

export function refuseOtherFiles(found: Entry[], expected: Entry[]) {
  const [ofTheApp, ofThePackage] = [filesOf(found), filesOf(expected)];
  const faults = [
    ...Array.from(ofThePackage.keys())
      .filter((path) => !ofTheApp.has(path))
      .map((path) => `lacks ${path}` as const),
    ...Array.from(ofTheApp.keys())
      .filter((path) => !ofThePackage.has(path))
      .map((path) => `holds ${path}, which is not in it` as const),
    ...Array.from(ofTheApp)
      .filter(
        ([path, content]) => (ofThePackage.get(path) ?? content) !== content,
      )
      .map(([path]) => `has other bytes in ${path}` as const),
  ];
  if (faults.length > 0) {
    throw new Error(
      `the installed app is not the app of the package: it ${faults.join(", ")}`,
    );
  }
}

function hasEachRight(mode: string, rights: string) {
  return (
    (Number.parseInt(mode, 8) & Number.parseInt(rights, 8)) ===
    Number.parseInt(rights, 8)
  );
}

function faultOfTheRights(
  { path, kind, owner, group, mode }: Entry,
  expectedOwner: string,
) {
  if (owner !== expectedOwner || group !== ADMINISTRATORS) {
    return `${path} belongs to ${owner} and to the group ${group}` as const;
  }
  if (
    kind !== "link" &&
    !hasEachRight(mode, RIGHT_OF_THE_GROUP_TO_WRITE.toString(8))
  ) {
    return `${path} cannot be written by an administrator: ${mode}` as const;
  }
  if ((Number.parseInt(mode, 8) & RIGHT_OF_OTHERS_TO_WRITE) !== 0) {
    return `${path} can be written by a user who is no administrator: ${mode}` as const;
  }
  if (!hasEachRight(mode, RIGHT_OF_EACH_TO_READ.toString(8))) {
    return `${path} cannot be read by each user: ${mode}` as const;
  }
  const isEnteredOrRun =
    kind === "folder" || PLACES_OF_THE_PROGRAMS.includes(path);
  if (
    isEnteredOrRun &&
    !hasEachRight(mode, RIGHT_OF_EACH_TO_ENTER_OR_RUN.toString(8))
  ) {
    return `${path} cannot be entered or run by each user: ${mode}` as const;
  }
  return undefined;
}

function refuseOtherRights(found: Entry[], owner: string) {
  for (const entry of found) {
    const fault = faultOfTheRights(entry, owner);
    if (fault !== undefined) {
      throw new Error(`in the installed app ${fault}`);
    }
  }
}

function refuseAMarkOfADownload(app: string, mac: Mac) {
  const marks = mac.marksOfADownloadIn(app);
  if (marks !== "") {
    throw new Error(`the installed app has the mark of a download: ${marks}`);
  }
}

function refuseALibraryOfOthers(app: string, mac: Mac) {
  for (const program of PROGRAMS_IN_SWIFT) {
    const libraries = mac.librariesOf(placeOfAProgram(app, program));
    const ofOthers = libraries.filter(
      (library) =>
        !FOLDERS_OF_THE_SYSTEM.some((folder) => library.startsWith(folder)),
    );
    if (libraries.length === 0 || ofOthers.length > 0) {
      throw new Error(
        `${program} links ${ofOthers.join(", ") || "no library that was read"}`,
      );
    }
  }
}

export function placeOfTheInstalledApp({ apps }: Pick<Mac, "apps">) {
  return join(apps, NAME_OF_THE_BUNDLE);
}

function refuseAnotherAppInPlace(app: string, mac: Mac, owner: string) {
  const installed = placeOfTheInstalledApp(mac);
  const found = mac.entriesIn(installed);
  refuseOtherFiles(found, mac.entriesIn(app));
  refuseOtherRights(found, owner);
  refuseAMarkOfADownload(installed, mac);
  for (const place of [
    ...PROGRAMS.map((program) => placeOfAProgram(installed, program)),
    installed,
  ]) {
    mac.verifies(place);
  }
  refuseALibraryOfOthers(installed, mac);
}

export function refuseAnotherInstalledApp(app: string, mac: Mac) {
  refuseAnotherAppInPlace(app, mac, ROOT);
}

export function refuseAnotherUpdatedApp(app: string, mac: Mac) {
  refuseAnotherAppInPlace(app, mac, mac.user);
}
