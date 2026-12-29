import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { BuildFacts } from "hanji-bundle/build-facts";
import type { Command, Start } from "hanji-bundle/command";
import {
  OLDEST_MACOS,
  type Processor,
  PROCESSORS,
  PROGRAM_OF_THE_ENCLAVE,
  PROGRAM_OF_THE_WINDOW,
  PROGRAMS,
  type Program,
} from "hanji-bundle/programs";

export const LIPO = "/usr/bin/lipo";

const FILE_OF_THE_BUILD = "Build.swift";

export const TARGETS_OF_RUST = {
  arm64: "aarch64-apple-darwin",
  x86_64: "x86_64-apple-darwin",
} as const satisfies Record<Processor, string>;

export type Slice = { program: Program; processor: Processor };

function isWrittenInSwift(program: Program) {
  return (
    program === PROGRAM_OF_THE_WINDOW || program === PROGRAM_OF_THE_ENCLAVE
  );
}

export function fileOfTheSlice({ program, processor }: Slice, target: string) {
  return isWrittenInSwift(program)
    ? join(target, "swift", processor, program)
    : join(target, TARGETS_OF_RUST[processor], "release", program);
}

export function joinedFileOf(program: Program, target: string) {
  return join(target, "joined", program);
}

function sourcesOf(program: Program, repository: string) {
  const folder = join(repository, "swift", program, "Sources");
  return readdirSync(folder)
    .filter((file) => file.endsWith(".swift") && file !== FILE_OF_THE_BUILD)
    .toSorted()
    .map((file) => join(folder, file));
}

function commandOfCargo(
  { program, processor }: Slice,
  repository: string,
  { cargo, commit }: Pick<BuildFacts, "cargo" | "commit">,
) {
  return {
    program: cargo.program,
    words: [
      "build",
      "--release",
      "--locked",
      "--manifest-path",
      join(repository, "Cargo.toml"),
      "--target",
      TARGETS_OF_RUST[processor],
      "-p",
      program,
      "--bin",
      program,
    ],
    environment: {
      ...cargo.environment,
      HANJI_COMMIT: commit,
      MACOSX_DEPLOYMENT_TARGET: OLDEST_MACOS,
    },
  } satisfies Command;
}

function commandOfSwift(slice: Slice, repository: string, target: string) {
  const { program, processor } = slice;
  const written =
    program === PROGRAM_OF_THE_ENCLAVE
      ? [join(target, "swift", FILE_OF_THE_BUILD)]
      : [];
  return {
    program: "swiftc",
    words: [
      "-O",
      "-swift-version",
      "6",
      "-warnings-as-errors",
      "-strict-memory-safety",
      "-target",
      `${processor}-apple-macos${OLDEST_MACOS}`,
      "-o",
      fileOfTheSlice(slice, target),
      ...written,
      ...sourcesOf(program, repository),
    ],
  } satisfies Command;
}

export function commandThatBuilds(
  slice: Slice,
  repository: string,
  facts: BuildFacts,
) {
  return isWrittenInSwift(slice.program)
    ? commandOfSwift(slice, repository, facts.target)
    : commandOfCargo(slice, repository, facts);
}

export function commandThatJoins(program: Program, target: string) {
  return {
    program: LIPO,
    words: [
      "-create",
      "-output",
      joinedFileOf(program, target),
      ...PROCESSORS.map((processor) =>
        fileOfTheSlice({ program, processor }, target),
      ),
    ],
  } satisfies Command;
}

export function textOfTheFileOfTheBuild({ version, commit }: BuildFacts) {
  return `enum Build {
  static let version = "${version}"
  static let commit = "${commit}"
}
` as const;
}

function makeTheFoldersIn(target: string) {
  mkdirSync(join(target, "joined"), { recursive: true });
  for (const processor of PROCESSORS) {
    mkdirSync(join(target, "swift", processor), { recursive: true });
  }
}

export function buildThePrograms(
  repository: string,
  facts: BuildFacts,
  start: Start,
) {
  makeTheFoldersIn(facts.target);
  writeFileSync(
    join(facts.target, "swift", FILE_OF_THE_BUILD),
    textOfTheFileOfTheBuild(facts),
  );
  for (const program of PROGRAMS) {
    for (const processor of PROCESSORS) {
      start(commandThatBuilds({ program, processor }, repository, facts));
    }
    start(commandThatJoins(program, facts.target));
  }
}
