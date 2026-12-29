import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";

export const NAME_OF_THE_NOTICES = "THIRD-PARTY-NOTICES.txt";

const LINE_OF_A_PACKAGE = /^(?<name>\S+) v(?<version>\S+)/;
const NAME_OF_A_LICENSE =
  /^(?:copying|copyright|licen[cs]es?|notice|unlicense)/i;
const RULE = "=".repeat(80);

const KEPT_LICENSES = join(import.meta.dirname, "licenses");
const LICENSES_OF_THE_STANDARD_LIBRARY = join(
  KEPT_LICENSES,
  "standard-library-of-rust",
);

export type ToolOfRust = "cargo" | "rustc";

export type AnswerOf = (tool: ToolOfRust, words: string[]) => string;

export type LinkedPrograms = {
  packages: readonly string[];
  targets: readonly string[];
};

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

function packagesOfTheWorkspace(
  targets: LinkedPrograms["targets"],
  answerOf: AnswerOf,
) {
  return packagesIn(
    JSON.parse(
      answerOf("cargo", [
        "metadata",
        "--locked",
        "--format-version=1",
        ...targets.map((target) => `--filter-platform=${target}` as const),
      ]),
    ),
  );
}

function nameAndVersionIn(line: string) {
  const parts = LINE_OF_A_PACKAGE.exec(line)?.groups;
  if (parts === undefined) {
    throw new Error(`a line has a form that is not known: ${line}`);
  }
  return `${parts.name} ${parts.version}` as const;
}

function namesOfTheLinkedPackages(
  { packages, targets }: LinkedPrograms,
  answerOf: AnswerOf,
) {
  const lines = targets.flatMap((target) =>
    answerOf("cargo", [
      "tree",
      "--locked",
      `--target=${target}`,
      "--edges=normal,no-proc-macro",
      "--prefix=none",
      "--no-dedupe",
      "--format={p}",
      ...packages.map((name) => `--package=${name}` as const),
    ]).split("\n"),
  );
  const names = lines
    .filter((line) => line.trim() !== "")
    .map(nameAndVersionIn);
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

export function keptLicensesIn(folder: string) {
  const files = filesOfLicensesIn(folder);
  if (files.length === 0) {
    throw new Error(`${folder} holds no text of a license`);
  }
  return files;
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
  return keptLicensesIn(kept);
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

function noticeOfTheStandardLibrary(answerOf: AnswerOf) {
  const [, version] = answerOf("rustc", ["--version"]).split(" ");
  return noticeOf(
    `standard library of Rust ${version}`,
    "(MIT OR Apache-2.0) AND Apache-2.0 WITH LLVM-exception AND Unicode-3.0",
    keptLicensesIn(LICENSES_OF_THE_STANDARD_LIBRARY),
  );
}

function librariesOfOthers(programs: LinkedPrograms, answerOf: AnswerOf) {
  const packages = new Map(
    packagesOfTheWorkspace(programs.targets, answerOf).map((one) => [
      `${one.name} ${one.version}`,
      one,
    ]),
  );
  const linked = namesOfTheLinkedPackages(programs, answerOf).map((name) => {
    const library = packages.get(name);
    if (library === undefined) {
      throw new Error(`cargo metadata does not name ${name}`);
    }
    return library;
  });
  return linked.filter((library) => library.source !== null);
}

export function noticesOf(programs: LinkedPrograms, answerOf: AnswerOf) {
  const ofTheLibraries = librariesOfOthers(programs, answerOf).map((library) =>
    noticeOf(
      `${library.name} ${library.version}`,
      library.license,
      licensesOf(library),
    ),
  );
  return [noticeOfTheStandardLibrary(answerOf), ...ofTheLibraries].join("\n");
}
