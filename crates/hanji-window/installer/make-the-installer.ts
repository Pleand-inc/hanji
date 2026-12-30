import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

import {
  type LinkedPrograms,
  NAME_OF_THE_NOTICES,
  noticesOf,
} from "hanji-installer/notices";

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
  "hanji-enclave.exe",
  "conpty.dll",
  "OpenConsole.exe",
  "LICENSE-of-the-console-host.txt",
];
const PROGRAMS_FOR_WINDOWS = {
  packages: ["hanji-window", "hanji-app", "hanji-holder", "hanji-enclave"],
  targets: ["x86_64-pc-windows-msvc"],
} satisfies LinkedPrograms;
const LINE_OF_THE_VERSION = /^version = "(?<version>.+)"$/m;
const MOST_BYTES_OF_AN_ANSWER = 256 * 1024 * 1024;

const REPOSITORY = resolve(import.meta.dirname, "../../..");
const SCRIPT_OF_THE_INSTALLER = join(import.meta.dirname, "hanji.iss");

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

function versionOfTheWorkspace() {
  const text = readFileSync(join(REPOSITORY, "Cargo.toml"), "utf8");
  const version = LINE_OF_THE_VERSION.exec(text)?.groups?.version;
  if (version === undefined) {
    throw new Error("Cargo.toml names no version");
  }
  return version;
}

function refuseAFolderThatLacksAFile(programs: string) {
  for (const name of GIVEN_FILES) {
    if (!existsSync(join(programs, name))) {
      throw new Error(`${programs} holds no ${name}`);
    }
  }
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
  const written = noticesOf(PROGRAMS_FOR_WINDOWS, answerOf);
  mkdirSync(dirname(files), { recursive: true });
  mkdirSync(files);
  for (const name of GIVEN_FILES) {
    copyFileSync(join(programs, name), join(files, name));
  }
  writeFileSync(join(files, NAME_OF_THE_NOTICES), written);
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
    `/DNamesOfTheFiles=${[...GIVEN_FILES, NAME_OF_THE_NOTICES].join("|")}`,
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
