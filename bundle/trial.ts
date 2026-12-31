import { createHash } from "node:crypto";
import {
  copyFileSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { isDeepStrictEqual } from "node:util";

import { entryAt, marksOfTheNamesIn } from "hanji-bundle/entries";
import {
  placeOfTheInstalledApp,
  refuseAnotherInstalledApp,
  refuseAnotherUpdatedApp,
} from "hanji-bundle/installed-app";
import {
  NAME_OF_THE_BUNDLE,
  placeOfAProgram,
  placeOfTheNotices,
} from "hanji-bundle/layout";
import {
  isAProgramOfHanji,
  type Mac,
  namesTheProgram,
  type Process,
} from "hanji-bundle/mac";
import { PROGRAMS } from "hanji-bundle/programs";
import { NEWEST_PACKAGE } from "hanji-bundle/release-before";
import { tryAnUpdateWhileHanjiRuns } from "hanji-bundle/trial-of-an-update";
import type { Say, Tried } from "hanji-bundle/tried";

function refuseAChange(what: string, before: unknown, after: unknown) {
  if (!isDeepStrictEqual(before, after)) {
    throw new Error(
      `the installation changed ${what}: ${JSON.stringify(before)} became ${JSON.stringify(after)}`,
    );
  }
}

function writeAnotherAppIn(apps: string) {
  const app = join(apps, "Beside hanji.app");
  mkdirSync(join(app, "Contents"), { recursive: true });
  writeFileSync(join(app, "Contents", "Info.plist"), "another app");
  return app;
}

function whatStandsOutside(anotherApp: string, mac: Mac) {
  const { owner, group, mode } = entryAt(mac.apps, "");
  const folders = [
    "/Library/LaunchAgents",
    "/Library/LaunchDaemons",
    "/usr/local/bin",
    join(mac.home, "Library", "LaunchAgents"),
  ];
  return new Map<string, unknown>([
    [anotherApp, mac.entriesIn(anotherApp)],
    [mac.apps, { owner, group, mode }],
    ...folders.map((folder) => [folder, marksOfTheNamesIn(folder)] as const),
  ]);
}

function refuseAFileOutsideTheApp(mac: Mac) {
  const files = mac.filesOfTheRecord();
  const outside = files.filter(
    (file) =>
      file !== NAME_OF_THE_BUNDLE && !file.startsWith(`${NAME_OF_THE_BUNDLE}/`),
  );
  if (files.length === 0 || outside.length > 0) {
    throw new Error(
      `the record of the installation names ${outside.join(", ") || "no file"}`,
    );
  }
}

function refuseAProgramOfHanji(mac: Mac) {
  const running = mac.processes().filter(isAProgramOfHanji);
  if (running.length > 0) {
    throw new Error(
      `${running.map(({ name }) => name).join(", ")} runs after the installation`,
    );
  }
}

function tryAFirstInstallation({ app, file, scratch }: Tried, mac: Mac) {
  mac.takesAway(placeOfTheInstalledApp(mac));
  const downloaded = join(scratch, NEWEST_PACKAGE);
  copyFileSync(file, downloaded);
  mac.marksAsDownloaded(downloaded);
  const anotherApp = writeAnotherAppIn(mac.apps);
  const before = whatStandsOutside(anotherApp, mac);
  mac.installs(downloaded);
  refuseAnotherInstalledApp(app, mac);
  refuseAFileOutsideTheApp(mac);
  refuseAProgramOfHanji(mac);
  const after = whatStandsOutside(anotherApp, mac);
  for (const [what, held] of before) {
    refuseAChange(what, held, after.get(what));
  }
  rmSync(anotherApp, { recursive: true });
}

function tryBesideABuildInAnotherFolder(
  { app, file, others, scratch }: Tried,
  mac: Mac,
) {
  for (const [build, folder] of [
    [others.lower, join(scratch, "one", "target", "bundle")],
    [others.higher, join(scratch, "two", "target", "bundle")],
    [app, join(mac.home, "Applications")],
  ] as const) {
    const place = join(folder, NAME_OF_THE_BUNDLE);
    mac.takesAway(placeOfTheInstalledApp(mac));
    mac.copies(build, place);
    const before = mac.entriesIn(place);
    mac.installs(file);
    refuseAChange(place, before, mac.entriesIn(place));
    refuseAnotherInstalledApp(app, mac);
    mac.takesAway(place);
  }
}

function tryOverAnAppThatLacksFiles({ app, file }: Tried, mac: Mac) {
  const installed = placeOfTheInstalledApp(mac);
  for (const lacking of [
    [placeOfAProgram(installed, "hanji-app"), placeOfTheNotices(installed)],
    [installed],
  ]) {
    for (const place of lacking) {
      mac.takesAway(place);
    }
    mac.installs(file);
    refuseAnotherInstalledApp(app, mac);
  }
}

function tryOverTheAppOfAPerson({ app, file }: Tried, mac: Mac) {
  const installed = placeOfTheInstalledApp(mac);
  mac.takesAway(installed);
  mac.copies(app, installed);
  mac.installs(file);
  refuseAnotherInstalledApp(app, mac);
}

function tryOverAnAppThatRootAloneCanWrite({ app, file }: Tried, mac: Mac) {
  mac.leavesToRootAlone(placeOfTheInstalledApp(mac));
  mac.installs(file);
  refuseAnotherInstalledApp(app, mac);
}

function refuseAnotherAppForMacOS({ others }: Tried, mac: Mac) {
  const installed = placeOfTheInstalledApp(mac);
  for (const program of PROGRAMS) {
    const place = placeOfAProgram(installed, program);
    const ofBefore = mac.requirementOf(placeOfAProgram(others.lower, program));
    const ofThePackage = mac.requirementOf(place);
    if (ofBefore !== ofThePackage || !namesTheProgram(ofThePackage, program)) {
      throw new Error(
        `macOS knows ${program} by "${ofBefore}" and then by "${ofThePackage}"`,
      );
    }
    mac.meets(place, ofBefore);
  }
}

function tryALowerVersion({ others }: Tried, mac: Mac) {
  mac.installs(others.lowerPackage);
  refuseAnotherInstalledApp(others.lower, mac);
}

function aReleaseWith(file: string, scratch: string) {
  const release = join(scratch, "release");
  mkdirSync(release);
  copyFileSync(file, join(release, basename(file)));
  const checksum = createHash("sha256").update(readFileSync(file));
  writeFileSync(
    join(release, "SHA256SUMS"),
    `${checksum.digest("hex")}  ${basename(file)}\n`,
  );
  return release;
}

function tryTheCommandThatUpdates(
  { app, file, scratch }: Tried,
  mac: Mac,
  shell: Process,
) {
  const release = aReleaseWith(file, scratch);
  const before = mac.namesOfTheApps();
  const whatGoesOn = () =>
    mac
      .processes()
      .filter(
        (process) => isAProgramOfHanji(process) || process.id === shell.id,
      );
  const running = whatGoesOn();
  for (let updates = 0; updates < 2; updates += 1) {
    mac.updatesFrom(release);
    refuseAnotherUpdatedApp(app, mac);
    refuseAChange(mac.apps, before, mac.namesOfTheApps());
    refuseAChange("the programs of hanji", running, whatGoesOn());
  }
}

export async function tryThePackage(tried: Tried, mac: Mac, say: Say) {
  tryAFirstInstallation(tried, mac);
  say(
    `${basename(tried.file)} puts its app on a Mac without hanji, and nothing beside it`,
  );
  tryBesideABuildInAnotherFolder(tried, mac);
  say("a lower build, a higher one and a moved app stay in their folders");
  tryOverAnAppThatLacksFiles(tried, mac);
  say("an app that lacks files, and one that is gone, are whole again");
  tryOverTheAppOfAPerson(tried, mac);
  say("an app that a person put there is replaced and belongs to root");
  tryOverAnAppThatRootAloneCanWrite(tried, mac);
  say("an administrator can write an app that root alone could write before");
  refuseAnotherAppForMacOS(tried, mac);
  say("macOS knows each program of both versions by one requirement");
  const shell = await tryAnUpdateWhileHanjiRuns(tried, mac, say);
  tryALowerVersion(tried, mac);
  say("the lower version takes the place of the higher one");
  tryTheCommandThatUpdates(tried, mac, shell);
  say("the command exchanges the app of a package, and then its own");
}
