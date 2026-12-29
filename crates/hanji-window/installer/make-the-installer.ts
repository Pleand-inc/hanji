import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

const RELEASE = "7.1.1";
const ADDRESS =
  `https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-${RELEASE}-x64.exe` as const;
const SHA_256 =
  "8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0";
const NAME_OF_THE_CLIENT = "make-the-installer";
const WORDS_THAT_UNPACK_THE_COMPILER = [
  "/VERYSILENT",
  "/SUPPRESSMSGBOXES",
  "/NORESTART",
  "/CURRENTUSER",
  "/PORTABLE=1",
];

const GIVEN_FILES = [
  "hanji.exe",
  "hanji-app.exe",
  "hanji-holder.exe",
  "conpty.dll",
  "OpenConsole.exe",
  "LICENSE-of-the-console-host.txt",
];
const NOTICES = "THIRD-PARTY-NOTICES.txt";
const PACKAGES_OF_THE_PROGRAMS = ["hanji-window", "hanji-app", "hanji-holder"];
const TARGET = "x86_64-pc-windows-msvc";
const LINE_OF_THE_VERSION = /^version = "(?<version>.+)"$/m;
const LINE_OF_A_PACKAGE = /^(?<name>\S+) v(?<version>\S+)/;
const NAME_OF_A_LICENSE =
  /^(?:copying|copyright|licen[cs]es?|notice|unlicense)/i;
const RULE = "=".repeat(80);
const MOST_BYTES_OF_AN_ANSWER = 256 * 1024 * 1024;

const REPOSITORY = resolve(import.meta.dirname, "../../..");
const SCRIPT_OF_THE_INSTALLER = join(import.meta.dirname, "hanji.iss");
const KEPT_LICENSES = join(import.meta.dirname, "licenses");
const LICENSES_OF_THE_STANDARD_LIBRARY = join(
  KEPT_LICENSES,
  "standard-library-of-rust",
);

interface Package {
  name: string;
  version: string;
  manifest_path: string;
  license: string | null;
  source: string | null;
}

function isAnObject(value: unknown) {
  return typeof value === "object" && value !== null;
}

function isAPackage(value: unknown): value is Package {
  return (
    isAnObject(value) &&
    "name" in value &&
    typeof value.name === "string" &&
    "version" in value &&
    typeof value.version === "string" &&
    "manifest_path" in value &&
    typeof value.manifest_path === "string" &&
    "license" in value &&
    (typeof value.license === "string" || value.license === null) &&
    "source" in value &&
    (typeof value.source === "string" || value.source === null)
  );
}

function answerOf(program: string, words: string[]) {
  const ended = spawnSync(program, words, {
    cwd: REPOSITORY,
    encoding: "utf8",
    maxBuffer: MOST_BYTES_OF_AN_ANSWER,
    stdio: ["ignore", "pipe", "inherit"],
  });
  if (ended.status !== 0) {
    throw new Error(`${program} ${words[0]} ended with ${ended.status}`);
  }
  return ended.stdout;
}

function run(program: string, words: string[]) {
  const ended = spawnSync(program, words, { stdio: "inherit" });
  if (ended.status !== 0) {
    throw new Error(`${program} ended with ${ended.status}`);
  }
}

function partsOf(line: string, form: RegExp) {
  const parts = form.exec(line)?.groups;
  if (parts === undefined) {
    throw new Error(`a line has a form that is not known: ${line}`);
  }
  return parts;
}

function versionOfTheWorkspace() {
  const text = readFileSync(join(REPOSITORY, "Cargo.toml"), "utf8");
  return partsOf(text, LINE_OF_THE_VERSION).version;
}

function refuseAFolderThatLacksAFile(programs: string) {
  for (const name of GIVEN_FILES) {
    if (!existsSync(join(programs, name))) {
      throw new Error(`${programs} holds no ${name}`);
    }
  }
}

function packagesIn(told: unknown) {
  if (
    !isAnObject(told) ||
    !("packages" in told) ||
    !Array.isArray(told.packages)
  ) {
    throw new Error("cargo metadata names no packages");
  }
  return told.packages.filter(isAPackage);
}

function packagesOfTheWorkspace() {
  return packagesIn(
    JSON.parse(
      answerOf("cargo", [
        "metadata",
        "--locked",
        "--format-version=1",
        `--filter-platform=${TARGET}`,
      ]),
    ),
  );
}

function namesOfTheLinkedPackages() {
  const told = answerOf("cargo", [
    "tree",
    "--locked",
    `--target=${TARGET}`,
    "--edges=normal,no-proc-macro",
    "--prefix=none",
    "--no-dedupe",
    "--format={p}",
    ...PACKAGES_OF_THE_PROGRAMS.map((name) => `--package=${name}` as const),
  ]);
  const names = told
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => {
      const { name, version } = partsOf(line, LINE_OF_A_PACKAGE);
      return `${name} ${version}` as const;
    });
  return [...new Set(names)].toSorted();
}

function filesOfLicensesIn(folder: string) {
  const names = readdirSync(folder).filter((name) =>
    NAME_OF_A_LICENSE.test(name),
  );
  return names.flatMap((name) => {
    const place = join(folder, name);
    return statSync(place).isDirectory()
      ? readdirSync(place).map((inside) => join(place, inside))
      : [place];
  });
}

function licensesOf({ name, version, manifest_path }: Package) {
  const ofThePackage = filesOfLicensesIn(dirname(manifest_path));
  if (ofThePackage.length > 0) {
    return ofThePackage;
  }
  const kept = join(KEPT_LICENSES, `${name}-${version}`);
  if (!existsSync(kept)) {
    throw new Error(
      `the package of ${name} ${version} holds no text of its license, and ${kept} keeps none`,
    );
  }
  return filesOfLicensesIn(kept);
}

function noticeOf(
  heading: string,
  terms: string | null,
  files: readonly string[],
) {
  const texts = files.map((file) => readFileSync(file, "utf8").trimEnd());
  return [RULE, heading, terms ?? "", RULE, "", texts.join("\n\n\n"), ""].join(
    "\n",
  );
}

function noticeOfTheStandardLibrary() {
  const [, version] = answerOf("rustc", ["--version"]).split(" ");
  return noticeOf(
    `standard library of Rust ${version}`,
    "(MIT OR Apache-2.0) AND Apache-2.0 WITH LLVM-exception AND Unicode-3.0",
    filesOfLicensesIn(LICENSES_OF_THE_STANDARD_LIBRARY),
  );
}

function librariesOfOthers() {
  const packages = new Map(
    packagesOfTheWorkspace().map((one) => [`${one.name} ${one.version}`, one]),
  );
  const linked = namesOfTheLinkedPackages().map((name) => {
    const library = packages.get(name);
    if (library === undefined) {
      throw new Error(`cargo metadata does not name ${name}`);
    }
    return library;
  });
  return linked.filter((library) => library.source !== null);
}

function notices() {
  const ofTheLibraries = librariesOfOthers().map((library) =>
    noticeOf(
      `${library.name} ${library.version}`,
      library.license,
      licensesOf(library),
    ),
  );
  return [noticeOfTheStandardLibrary(), ...ofTheLibraries].join("\n");
}

async function fetchTheCompiler() {
  const answer = await fetch(ADDRESS, {
    headers: { "user-agent": NAME_OF_THE_CLIENT },
  });
  if (!answer.ok) {
    throw new Error(`${ADDRESS} answered with ${answer.status}`);
  }
  return new Uint8Array(await answer.arrayBuffer());
}

function refuseAnotherFile(file: Uint8Array) {
  const found = createHash("sha256").update(file).digest("hex");
  if (found !== SHA_256) {
    throw new Error(`the SHA-256 is ${found}, and ${SHA_256} was expected`);
  }
}

async function unpackTheCompilerInto(work: string) {
  const fetched = await fetchTheCompiler();
  refuseAnotherFile(fetched);
  const file = join(work, "inno-setup.exe");
  writeFileSync(file, fetched);
  const folder = join(work, "inno-setup");
  run(file, [...WORDS_THAT_UNPACK_THE_COMPILER, `/DIR=${folder}`]);
  return join(folder, "ISCC.exe");
}

function putTheFilesInto(files: string, programs: string) {
  const written = notices();
  mkdirSync(dirname(files), { recursive: true });
  mkdirSync(files);
  for (const name of GIVEN_FILES) {
    copyFileSync(join(programs, name), join(files, name));
  }
  writeFileSync(join(files, NOTICES), written);
}

async function makeTheInstaller(programs: string, output: string) {
  refuseAFolderThatLacksAFile(programs);
  const files = join(output, "files");
  putTheFilesInto(files, programs);
  const work = mkdtempSync(
    join(process.env["RUNNER_TEMP"] ?? tmpdir(), "inno-setup-"),
  );
  const compiler = await unpackTheCompilerInto(work);
  run(compiler, [
    "/Qp",
    `/DVersion=${versionOfTheWorkspace()}`,
    `/DFiles=${files}`,
    `/DNamesOfTheFiles=${[...GIVEN_FILES, NOTICES].join("|")}`,
    `/O${output}`,
    SCRIPT_OF_THE_INSTALLER,
  ]);
}

const [programs, output] = process.argv.slice(2);
if (programs === undefined || output === undefined) {
  throw new Error(
    "usage: make-the-installer.ts <folder of the programs> <folder of the installer>",
  );
}
await makeTheInstaller(resolve(programs), resolve(output));
