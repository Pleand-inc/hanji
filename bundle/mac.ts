import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { basename, dirname, join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";

import type { Start } from "hanji-bundle/command";
import { type Entry, entriesIn } from "hanji-bundle/entries";
import { NAME_OF_THE_BUNDLE, placeOfAProgram } from "hanji-bundle/layout";
import { DITTO, FOLDER_OF_THE_APPS, PKGUTIL } from "hanji-bundle/package";
import {
  identifierOf,
  IDENTIFIER_OF_THE_PACKAGE,
  PROCESSORS,
  PROGRAM_OF_THE_WINDOW,
  PROGRAMS,
  type Program,
} from "hanji-bundle/programs";
import { CODESIGN } from "hanji-bundle/signing";
import { watch } from "hanji-bundle/watch";

const MARK_OF_A_DOWNLOAD = "com.apple.quarantine";

const MARK_THAT_A_BROWSER_SETS = "0083;00000000;Safari;";

const REGISTERS_AN_APP =
  "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";

const MILLISECONDS_BETWEEN_TWO_QUESTIONS = 500;

const NAME_OF_THE_SHELL = "hanji-shell-";

const CONFIGURATION =
  `set new-tab-command /bin/sh -c "echo ${NAME_OF_THE_SHELL}$$; exec /bin/sh"\nset new-tab-folder ~/\n` as const;

const PROCESS = /^\s*(\d+) (\w+ +\w+ +\d+ [\d:]+ \d+) +(.+)$/gm;

const OPEN_FILE = /^i(\d+)\nn(.+)$/gm;

const LINKED_LIBRARY = /^\t(\S+) \(/gm;

const REQUIREMENT = /^(?:# )?designated => (.+)$/m;

const SHELL_IN_THE_WINDOW = new RegExp(`${NAME_OF_THE_SHELL}(\\d+)`);

export type Process = { name: string; id: string; begun: string };

export type OpenFile = { node: string; place: string };

export interface Mac {
  apps: string;
  home: string;
  user: string;
  entriesIn: (folder: string) => Entry[];
  namesOfTheApps: () => string[];
  installs: (file: string) => void;
  updatesFrom: (folder: string) => void;
  leavesToRootAlone: (app: string) => void;
  takesAway: (place: string) => void;
  copies: (app: string, place: string) => void;
  marksAsDownloaded: (file: string) => void;
  marksOfADownloadIn: (app: string) => string;
  filesOfTheRecord: () => string[];
  verifies: (place: string) => void;
  requirementOf: (place: string) => string;
  meets: (place: string, requirement: string) => void;
  librariesOf: (place: string) => string[];
  processes: () => Process[];
  filesThatRun: (process: Process) => OpenFile[];
  opensHanji: (app: string) => void;
  quitsHanji: (window: Process) => void;
  shellInTheWindowOf: (window: Process) => string | undefined;
  watches: typeof watch;
  waits: () => Promise<void>;
}

function lines(text: string) {
  return text.split("\n").filter((line) => line !== "");
}

function toldBySystemEvents(id: string, sentences: string[]) {
  return [
    'tell application "System Events"',
    `tell (first process whose unix id is ${id})`,
    ...sentences,
    "end tell",
    "end tell",
  ].flatMap((sentence) => ["-e", sentence]);
}

const TELLS_THE_PARTS_OF_THE_WINDOW = [
  'set told to ""',
  "set parts to entire contents of window 1",
  "repeat with one in parts",
  "set told to told & (role of one) & linefeed",
  'if role of one is "AXTextArea" then set told to told & (value of one) & linefeed',
  "end repeat",
  "return told",
];

const PRESSES_THE_ITEM_THAT_QUITS = [
  'click menu item "종료" of menu 1 of menu bar item 2 of menu bar 1',
];

export function macOfThisRun(start: Start) {
  const answerTo = (program: string, words: string[]) =>
    start({ program, words, environment: { LC_ALL: "C" } });
  const asRoot = (program: string, words: string[]) =>
    answerTo("/usr/bin/sudo", [program, ...words]);
  return {
    apps: FOLDER_OF_THE_APPS,
    home: homedir(),
    user: String(userInfo().uid),
    entriesIn,
    namesOfTheApps: () => readdirSync(FOLDER_OF_THE_APPS).toSorted(),
    installs: (file) => {
      asRoot("/usr/sbin/installer", ["-pkg", file, "-target", "/"]);
    },
    updatesFrom: (folder) => {
      const installed = join(FOLDER_OF_THE_APPS, NAME_OF_THE_BUNDLE);
      answerTo(placeOfAProgram(installed, "hanji-app"), [
        "update",
        "--from",
        folder,
      ]);
    },
    leavesToRootAlone: (app) => {
      asRoot("/usr/sbin/chown", ["-hR", "root:wheel", app]);
      asRoot("/bin/chmod", ["-R", "go-w", app]);
    },
    takesAway: (place) => {
      asRoot("/bin/rm", ["-rf", place]);
    },
    copies: (app, place) => {
      answerTo(DITTO, [app, place]);
      answerTo(REGISTERS_AN_APP, ["-f", place]);
    },
    marksAsDownloaded: (file) => {
      answerTo("/usr/bin/xattr", [
        "-w",
        MARK_OF_A_DOWNLOAD,
        MARK_THAT_A_BROWSER_SETS,
        file,
      ]);
    },
    marksOfADownloadIn: (app) =>
      lines(answerTo("/usr/bin/xattr", ["-lr", app]))
        .filter((line) => line.includes(MARK_OF_A_DOWNLOAD))
        .join("\n"),
    filesOfTheRecord: () =>
      lines(answerTo(PKGUTIL, ["--files", IDENTIFIER_OF_THE_PACKAGE])),
    verifies: (place) => {
      answerTo(CODESIGN, ["--verify", "--strict", "--verbose", place]);
    },
    requirementOf: (place) =>
      REQUIREMENT.exec(
        answerTo(CODESIGN, ["--display", "--requirements", "-", place]),
      )?.[1] ?? "",
    meets: (place, requirement) => {
      answerTo(CODESIGN, ["--verify", `-R=${requirement}`, place]);
    },
    librariesOf: (place) =>
      PROCESSORS.flatMap((processor) =>
        Array.from(
          answerTo("/usr/bin/otool", [
            "-arch",
            processor,
            "-L",
            place,
          ]).matchAll(LINKED_LIBRARY),
          ([, library = ""]) => library,
        ),
      ),
    processes: () =>
      Array.from(
        answerTo("/bin/ps", ["-axo", "pid=,lstart=,comm="]).matchAll(PROCESS),
        ([, id = "", begun = "", place = ""]) => ({
          name: basename(place),
          id,
          begun,
        }),
      ),
    filesThatRun: ({ id }) =>
      Array.from(
        answerTo("/usr/sbin/lsof", [
          "-a",
          "-p",
          id,
          "-d",
          "txt",
          "-Fin",
        ]).matchAll(OPEN_FILE),
        ([, node = "", place = ""]) => ({ node, place }),
      ),
    opensHanji: (app) => {
      answerTo("/usr/bin/open", [app]);
    },
    quitsHanji: ({ id }) => {
      answerTo(
        "/usr/bin/osascript",
        toldBySystemEvents(id, PRESSES_THE_ITEM_THAT_QUITS),
      );
    },
    shellInTheWindowOf: ({ id }) => {
      const told = answerTo(
        "/usr/bin/osascript",
        toldBySystemEvents(id, TELLS_THE_PARTS_OF_THE_WINDOW),
      );
      const shell = SHELL_IN_THE_WINDOW.exec(told)?.[1];
      if (shell === undefined) {
        throw new Error(`the window names no shell of the trial: ${told}`);
      }
      return shell;
    },
    watches: watch,
    waits: () => pause(MILLISECONDS_BETWEEN_TWO_QUESTIONS),
  } satisfies Mac;
}

export function writeTheConfigurationOfTheTrialIn(home: string) {
  const file = join(home, ".config", "hanji", "hanjirc");
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, CONFIGURATION);
}

export function isAProgramOfHanji({ name }: Process) {
  return PROGRAMS.some((program) => program === name);
}

export function isTheWindow({ name }: Process) {
  return name === PROGRAM_OF_THE_WINDOW;
}

export function namesTheProgram(requirement: string, program: Program) {
  return requirement.includes(`identifier "${identifierOf(program)}"`);
}
