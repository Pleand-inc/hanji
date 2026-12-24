import { spawnSync } from "node:child_process";
import {
  constants,
  copyFileSync,
  mkdtempSync,
  readdirSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const START_OF_THE_PROGRAM = "main.swift";
const LINT = join(
  import.meta.dirname,
  "../../code-checks/scripts/lint-swift.ts",
);

function swiftFilesOf(folder: string) {
  return readdirSync(folder)
    .filter((file) => file.endsWith(".swift"))
    .map((file) => ({ file, path: join(folder, file) }));
}

function filesOfTheTestProgram() {
  const sources = swiftFilesOf(join(import.meta.dirname, "Sources"));
  return [
    ...sources.filter(({ file }) => file !== START_OF_THE_PROGRAM),
    ...swiftFilesOf(join(import.meta.dirname, "Tests")),
  ];
}

function statusOf(program: string, ...words: string[]) {
  return spawnSync(program, words, { stdio: "inherit" }).status ?? 1;
}

function statusOfTheLintIn(module: string) {
  for (const { file, path } of filesOfTheTestProgram()) {
    copyFileSync(path, join(module, file), constants.COPYFILE_EXCL);
  }
  const status = statusOf("git", "init", "--quiet", module);
  return status === 0
    ? statusOf(process.execPath, LINT, "--sources", module)
    : status;
}

const module = mkdtempSync(join(tmpdir(), "hanji-tests-of-the-window-"));
try {
  process.exitCode = statusOfTheLintIn(module);
} finally {
  rmSync(module, { recursive: true, force: true });
}
