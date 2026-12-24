import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { BuildFacts } from "hanji-bundle/build-facts";
import type { Command, Start } from "hanji-bundle/command";
import {
  OLDEST_MACOS,
  PROGRAM_OF_THE_ENCLAVE,
  PROGRAM_OF_THE_WINDOW,
  PROGRAMS,
  type Program,
} from "hanji-bundle/programs";

const FILE_OF_THE_BUILD = "Build.swift";

function isWrittenInSwift(program: Program) {
  return (
    program === PROGRAM_OF_THE_WINDOW || program === PROGRAM_OF_THE_ENCLAVE
  );
}

export function builtFileOf(program: Program, target: string) {
  return join(target, isWrittenInSwift(program) ? "swift" : "release", program);
}

function processorOfThisComputer() {
  if (process.arch === "arm64") {
    return "arm64";
  }
  if (process.arch === "x64") {
    return "x86_64";
  }
  throw new Error(`macOS runs on no processor of the kind ${process.arch}`);
}

function sourcesOf(program: Program, repository: string) {
  const folder = join(repository, "swift", program, "Sources");
  return readdirSync(folder)
    .filter((file) => file.endsWith(".swift") && file !== FILE_OF_THE_BUILD)
    .toSorted()
    .map((file) => join(folder, file));
}

function commandOfCargo(program: Program, repository: string, commit: string) {
  return {
    program: "cargo",
    words: [
      "build",
      "--release",
      "--locked",
      "--manifest-path",
      join(repository, "Cargo.toml"),
      "-p",
      program,
    ],
    environment: {
      HANJI_COMMIT: commit,
      MACOSX_DEPLOYMENT_TARGET: OLDEST_MACOS,
    },
  } satisfies Command;
}

function commandOfSwift(program: Program, repository: string, target: string) {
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
      `${processorOfThisComputer()}-apple-macos${OLDEST_MACOS}`,
      "-o",
      builtFileOf(program, target),
      ...written,
      ...sourcesOf(program, repository),
    ],
  } satisfies Command;
}

export function commandThatBuilds(
  program: Program,
  repository: string,
  { commit, target }: BuildFacts,
) {
  return isWrittenInSwift(program)
    ? commandOfSwift(program, repository, target)
    : commandOfCargo(program, repository, commit);
}

export function textOfTheFileOfTheBuild({ version, commit }: BuildFacts) {
  return `enum Build {
  static let version = "${version}"
  static let commit = "${commit}"
}
` as const;
}

export function buildThePrograms(
  repository: string,
  facts: BuildFacts,
  start: Start,
) {
  const folder = join(facts.target, "swift");
  mkdirSync(folder, { recursive: true });
  writeFileSync(
    join(folder, FILE_OF_THE_BUILD),
    textOfTheFileOfTheBuild(facts),
  );
  for (const program of PROGRAMS) {
    start(commandThatBuilds(program, repository, facts));
  }
}
