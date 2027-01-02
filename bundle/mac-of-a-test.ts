import { createHash } from "node:crypto";
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { basename, join } from "node:path";

import { entriesIn } from "hanji-bundle/entries";
import {
  NAME_OF_THE_BUNDLE,
  placeOfAProgram,
  placeOfTheInformation,
  placeOfTheNotices,
} from "hanji-bundle/layout";
import { listOfListings } from "hanji-bundle/listings";
import type { Mac, Process } from "hanji-bundle/mac";
import { placesOfTheOtherVersionsIn } from "hanji-bundle/other-versions";
import { identifierOf, PROGRAMS } from "hanji-bundle/programs";
import { whatIsTried } from "hanji-bundle/tried";
import { write, writeAProgram } from "hanji-bundle/world-of-a-test";

const ROOT = "0";

const ADMINISTRATORS = "80";

const RIGHT_OF_THE_GROUP_TO_WRITE = 0o020;

const FILE_OF_THE_LOWER_VERSION = "Contents/Resources/from-before.txt";

function writeAnApp(app: string, version: string) {
  write(placeOfTheInformation(app), version);
  write(placeOfTheNotices(app), `the licenses of ${version}`);
  for (const program of PROGRAMS) {
    writeAProgram(placeOfAProgram(app, program), `${program} ${version}`);
  }
}

export function triedIn(folder: string) {
  const app = join(folder, "built", NAME_OF_THE_BUNDLE);
  const folderOfThePackage = join(folder, "package");
  const folderOfTheOtherVersions = join(folder, "others");
  const others = placesOfTheOtherVersionsIn(folderOfTheOtherVersions);
  writeAnApp(app, "1.2.3");
  writeAnApp(others.lower, "0.0.1");
  write(join(others.lower, FILE_OF_THE_LOWER_VERSION), "from before");
  writeAnApp(others.higher, "1000.0.0");
  write(others.lowerPackage, others.lower);
  write(join(folderOfThePackage, "hanji-setup-1.2.3.pkg"), app);
  const scratch = join(folder, "scratch");
  mkdirSync(scratch);
  return whatIsTried(
    { app, folderOfThePackage, folderOfTheOtherVersions },
    scratch,
  );
}

function filesOf(app: string) {
  return Object.fromEntries(
    entriesIn(app)
      .filter(({ kind }) => kind !== "folder")
      .map(({ path, node }) => [path, node]),
  );
}

function versionIn(app: string) {
  return existsSync(app)
    ? readFileSync(placeOfTheInformation(app), "utf8")
    : "no app";
}

export class MacOfATest implements Mac {
  readonly apps: string;
  readonly home: string;
  readonly installed: string;
  readonly installations = new Array<string>();
  afterAnInstallation = () => {};
  afterAnUpdate = () => {};
  readonly user = "501";
  owner = ROOT;
  group = ADMINISTRATORS;
  isWrittenByTheGroup = true;
  leavesTheAppFromBefore = false;
  marks = "";
  records = [NAME_OF_THE_BUNDLE, `${NAME_OF_THE_BUNDLE}/Contents`];
  libraries = ["/usr/lib/libSystem.B.dylib"];
  requirementOfTheInstalledApp = "";
  filesBetween = [{}];
  keepsTheShell = true;
  running = new Array<Process>();
  isWatched = false;
  private lastId = 100;
  private ownerOfTheApp: string | undefined;
  private readonly nodes = new Map<string, string>();

  constructor(folder: string) {
    this.apps = join(folder, "Applications");
    this.home = join(folder, "home");
    this.installed = join(this.apps, NAME_OF_THE_BUNDLE);
    mkdirSync(this.apps);
    mkdirSync(this.home);
  }

  get isInUse() {
    return this.running.some(({ name }) => name === "hanji");
  }

  readonly entriesIn = (folder: string) =>
    entriesIn(folder).map((entry) =>
      folder === this.installed && this.ownerOfTheApp !== undefined
        ? {
            ...entry,
            owner: this.ownerOfTheApp,
            group: this.group,
            mode: this.modeOfAnInstallation(entry.mode),
          }
        : entry,
    );

  readonly namesOfTheApps = () => readdirSync(this.apps).toSorted();

  readonly installs = (file: string) => {
    this.puts(file, this.isInUse ? ["in use"] : []);
    this.ownerOfTheApp = this.owner;
    this.afterAnInstallation();
  };

  readonly updatesFrom = (folder: string) => {
    const [checksum = "", name = ""] = readFileSync(
      join(folder, "SHA256SUMS"),
      "utf8",
    )
      .trim()
      .split("  ");
    const file = join(folder, name);
    const found = createHash("sha256").update(readFileSync(file));
    if (found.digest("hex") !== checksum) {
      throw new Error(`${name} has another checksum`);
    }
    if (this.leavesTheAppFromBefore) {
      mkdirSync(join(this.apps, ".Hanji-next-501.app"));
    }
    this.puts(file, ["by the command"]);
    this.ownerOfTheApp = this.user;
    this.afterAnUpdate();
  };

  readonly leavesToRootAlone = () => {
    this.installations.push("the app is left to root alone");
  };

  readonly takesAway = (place: string) => {
    rmSync(place, { recursive: true, force: true });
  };

  readonly copies = (app: string, place: string) => {
    cpSync(app, place, { recursive: true });
    if (place === this.installed) {
      this.ownerOfTheApp = undefined;
    }
  };

  readonly marksAsDownloaded = () => {};

  readonly marksOfADownloadIn = () => this.marks;

  readonly filesOfTheRecord = () => this.records;

  readonly verifies = (place: string) => {
    if (!existsSync(place)) {
      throw new Error(`${place} is not there`);
    }
  };

  readonly requirementOf = (place: string) => {
    const program = PROGRAMS.find((name) => name === basename(place));
    const isInstalled = place.startsWith(this.installed);
    return isInstalled && this.requirementOfTheInstalledApp !== ""
      ? this.requirementOfTheInstalledApp
      : (`identifier "${identifierOf(program ?? "hanji")}" and certificate leaf = H"1"` as const);
  };

  readonly meets = () => {};

  readonly librariesOf = () => this.libraries;

  readonly processes = () => [...this.running];

  readonly filesThatRun = ({ id }: Process) => [
    { node: this.nodes.get(id) ?? "", place: "" },
  ];

  readonly opensHanji = (app: string) => {
    this.beginOnce("hanji", app);
  };

  readonly quitsHanji = () => {
    this.end("hanji", "hanji-app");
    if (!this.keepsTheShell) {
      this.end("sh");
      this.begin("sh");
    }
  };

  readonly shellInTheWindowOf = () => {
    for (const name of ["hanji-app", "hanji-holder", "sh"]) {
      this.beginOnce(name, this.installed);
    }
    return this.running.find(({ name }) => name === "sh")?.id;
  };

  readonly watches = async (app: string) => {
    const before = filesOf(app);
    this.isWatched = true;
    const listings = async () => {
      this.isWatched = false;
      return listOfListings.parse(
        [before, ...this.filesBetween, filesOf(app)].map((files, place) => ({
          files,
          first: { begun: place * 10, ended: place * 10 + 1 },
          last: { begun: place * 10 + 5, ended: place * 10 + 6 },
          alike: 2,
        })),
      );
    };
    return { listsWhatIsThereNow: async () => {}, listings };
  };

  readonly waits = async () => {};

  end(...names: string[]) {
    this.running = this.running.filter(({ name }) => !names.includes(name));
  }

  begin(name: string) {
    this.lastId += 1;
    const process = { name, id: String(this.lastId), begun: "today" };
    this.running.push(process);
    return process;
  }

  private puts(file: string, how: string[]) {
    const app = readFileSync(file, "utf8");
    const words = [versionIn(app), "over", versionIn(this.installed), ...how];
    this.installations.push(words.join(" "));
    rmSync(this.installed, { recursive: true, force: true });
    cpSync(app, this.installed, { recursive: true });
  }

  private modeOfAnInstallation(mode: string) {
    const rights = Number.parseInt(mode, 8);
    return (
      this.isWrittenByTheGroup ? rights | RIGHT_OF_THE_GROUP_TO_WRITE : rights
    ).toString(8);
  }

  private beginOnce(name: string, app: string) {
    if (!this.running.some((process) => process.name === name)) {
      const { id } = this.begin(name);
      const file = `Contents/MacOS/${name}` as const;
      this.nodes.set(id, filesOf(app)[file] ?? "");
    }
  }

  leavesAFileFromBefore() {
    write(join(this.installed, FILE_OF_THE_LOWER_VERSION), "from before");
  }

  otherAppsIn() {
    return readdirSync(this.apps).filter((name) => name !== NAME_OF_THE_BUNDLE);
  }
}
