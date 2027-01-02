import { closeSync, openSync, readFileSync } from "node:fs";

import type { Entry } from "hanji-bundle/entries";
import {
  placeOfTheInstalledApp,
  refuseAnotherInstalledApp,
} from "hanji-bundle/installed-app";
import { placeOfAProgram, placeOfTheNotices } from "hanji-bundle/layout";
import { whatTheListingsShow } from "hanji-bundle/listings";
import {
  isAProgramOfHanji,
  isTheWindow,
  type Mac,
  type Process,
  writeTheConfigurationOfTheTrialIn,
} from "hanji-bundle/mac";
import type { Say, Tried } from "hanji-bundle/tried";

const TIMES_TO_ASK = 120;

const PROGRAMS_OF_AN_OPEN_WINDOW = ["hanji", "hanji-app", "hanji-holder"];

const PROGRAMS_THAT_END_WITH_THE_WINDOW = ["hanji", "hanji-app"] as const;

type Running = { window: Process; processes: Process[]; shell: Process };

function answerOrRefusal<Found>(ask: () => Found | undefined) {
  try {
    return { found: ask(), refusal: "" };
  } catch (error) {
    return { refusal: error instanceof Error ? error.message : String(error) };
  }
}

async function until<Found>(
  what: string,
  ask: () => Found | undefined,
  mac: Pick<Mac, "waits">,
) {
  let last = "";
  for (let asked = 0; asked < TIMES_TO_ASK; asked += 1) {
    const { found, refusal } = answerOrRefusal(ask);
    if (found !== undefined) {
      return found;
    }
    last = refusal;
    await mac.waits();
  }
  throw new Error(`the trial waited in vain for ${what}. ${last}`);
}

function whatRuns(mac: Mac) {
  const window = mac.processes().find(isTheWindow);
  const id = window && mac.shellInTheWindowOf(window);
  const behindTheWindow = mac.processes();
  const shell = behindTheWindow.find((process) => process.id === id);
  if (window === undefined || shell === undefined) {
    return undefined;
  }
  return {
    window,
    shell,
    processes: behindTheWindow.filter(isAProgramOfHanji),
  } satisfies Running;
}

function namesOf(processes: Process[]) {
  return processes.map(({ name }) => name).toSorted();
}

function markOf({ name, id, begun }: Process) {
  return `${name} ${id} of ${begun}` as const;
}

async function openHanji(mac: Mac) {
  mac.opensHanji(placeOfTheInstalledApp(mac));
  const running = await until(
    "a window that shows the shell of its tab",
    () => whatRuns(mac),
    mac,
  );
  const names = namesOf(running.processes).join(", ");
  if (names !== PROGRAMS_OF_AN_OPEN_WINDOW.join(", ")) {
    throw new Error(`the opened hanji runs ${names}`);
  }
  return running;
}

function refuseTheEndOfAProcess({ processes, shell }: Running, mac: Mac) {
  const now = new Set(mac.processes().map(markOf));
  const ended = [...processes, shell]
    .map(markOf)
    .filter((process) => !now.has(process));
  if (ended.length > 0) {
    throw new Error(`the installation ended ${ended.join(", ")}`);
  }
}

function refuseAnEntryFromBefore(before: Entry[], after: Entry[]) {
  const nodes = new Map(before.map(({ path, node }) => [path, node]));
  const kept = after.filter(
    ({ path, kind, node }) =>
      (path === "" || kind !== "folder") && nodes.get(path) === node,
  );
  if (kept.length > 0) {
    throw new Error(
      `the installation kept ${kept.map(({ path }) => path || "the folder of the app").join(", ")} from before`,
    );
  }
}

function filesWithTheirNodes(entries: Entry[]) {
  return Object.fromEntries(
    entries
      .filter(({ kind }) => kind !== "folder")
      .map(({ path, node }) => [path, node]),
  );
}

function installWhileAFileIsOpen(file: string, mac: Mac) {
  const opened = placeOfTheNotices(placeOfTheInstalledApp(mac));
  const bytes = readFileSync(opened);
  const descriptor = openSync(opened, "r");
  try {
    mac.installs(file);
    if (!readFileSync(descriptor).equals(bytes)) {
      throw new Error("the installation wrote into a file that was open");
    }
  } finally {
    closeSync(descriptor);
  }
}

async function listedUntilTheEndOf(
  installation: () => void,
  { listings }: Awaited<ReturnType<Mac["watches"]>>,
) {
  try {
    installation();
  } catch (error) {
    await Promise.allSettled([listings()]);
    throw error;
  }
  return listings();
}

async function installWhileTheAppIsWatched(file: string, mac: Mac) {
  const installed = placeOfTheInstalledApp(mac);
  const before = mac.entriesIn(installed);
  const watched = await mac.watches(installed);
  const seen = await listedUntilTheEndOf(() => {
    installWhileAFileIsOpen(file, mac);
  }, watched);
  const after = mac.entriesIn(installed);
  refuseAnEntryFromBefore(before, after);
  return whatTheListingsShow(seen, {
    before: filesWithTheirNodes(before),
    after: filesWithTheirNodes(after),
  });
}

function refuseAProgramOfAnotherApp({ processes }: Running, mac: Mac) {
  const entries = mac.entriesIn(placeOfTheInstalledApp(mac));
  for (const program of PROGRAMS_THAT_END_WITH_THE_WINDOW) {
    const installed = entries.find(
      ({ path }) => path === placeOfAProgram("", program),
    );
    const files = processes
      .filter(({ name }) => name === program)
      .flatMap(mac.filesThatRun);
    if (!files.some(({ node }) => node === installed?.node)) {
      throw new Error(`the started ${program} is not the installed one`);
    }
  }
}

async function quitHanji({ window }: Running, mac: Mac) {
  mac.quitsHanji(window);
  await until(
    "the end of the window",
    () => {
      const names = namesOf(mac.processes());
      return PROGRAMS_THAT_END_WITH_THE_WINDOW.some((name) =>
        names.includes(name),
      )
        ? undefined
        : names;
    },
    mac,
  );
}

function refuseAnotherShell(before: Running, after: Running) {
  if (markOf(before.shell) !== markOf(after.shell)) {
    throw new Error(
      `the window showed ${markOf(before.shell)}, and after the update ${markOf(after.shell)}`,
    );
  }
}

export async function tryAnUpdateWhileHanjiRuns(
  { app, file, others }: Tried,
  mac: Mac,
  say: Say,
) {
  mac.takesAway(placeOfTheInstalledApp(mac));
  mac.installs(others.lowerPackage);
  refuseAnotherInstalledApp(others.lower, mac);
  writeTheConfigurationOfTheTrialIn(mac.home);
  const running = await openHanji(mac);
  const seen = await installWhileTheAppIsWatched(file, mac);
  refuseTheEndOfAProcess(running, mac);
  refuseAnotherInstalledApp(app, mac);
  say(`the programs and the shell of a tab run on over an update: ${seen}`);
  await quitHanji(running, mac);
  const opened = await openHanji(mac);
  refuseAProgramOfAnotherApp(opened, mac);
  refuseAnotherShell(running, opened);
  say("hanji opened again is the installed app and shows the same shell");
  return opened.shell;
}
