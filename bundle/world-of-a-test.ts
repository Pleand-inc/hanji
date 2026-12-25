import { X509Certificate } from "node:crypto";
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import type { TestContext } from "node:test";

import { writeACertificateIn } from "hanji-bundle/certificate";
import { type Command, outputOf } from "hanji-bundle/command";
import { ICONUTIL, SIPS } from "hanji-bundle/icon";
import {
  CODESIGN,
  NAME_OF_THE_CERTIFICATE,
  SECURITY,
} from "hanji-bundle/signing";

export const VERSION = "7.8.9";

export const COMMIT = "0123abcdef01";

export const IDENTITY = "0123456789ABCDEF0123456789ABCDEF01234567";

export const LISTING_WITH_ONE_CERTIFICATE = `Policy: Code Signing
  Matching identities
  1) ${IDENTITY} "${NAME_OF_THE_CERTIFICATE}" (CSSMERR_TP_NOT_TRUSTED)
     1 identities found

  Valid identities only
     0 valid identities found
` satisfies string;

export function folderOf(context: TestContext) {
  const folder = mkdtempSync(join(tmpdir(), "hanji-bundle-of-a-test-"));
  context.after(() => {
    rmSync(folder, { recursive: true, force: true });
  });
  return folder;
}

export function write(file: string, text: string | Buffer) {
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
}

function writeAProgram(file: string, text: string) {
  write(file, text);
  chmodSync(file, 0o755);
}

export function newCertificateIn(folder: string) {
  mkdirSync(folder, { recursive: true });
  return new X509Certificate(
    outputOf({
      program: "/bin/cat",
      words: [writeACertificateIn(folder, outputOf).certificate],
    }),
  );
}

export function repositoryIn(folder: string) {
  const repository = join(folder, "repository");
  write(join(repository, "swift", "hanji", "Sources", "main.swift"), "");
  for (const file of ["Build.swift", "Enclave.swift", "main.swift", "a.txt"]) {
    write(join(repository, "swift", "hanji-enclave", "Sources", file), "");
  }
  write(
    join(repository, "bundle", "icon.png"),
    readFileSync(join(import.meta.dirname, "icon.png")),
  );
  return repository;
}

function wordAfter(option: string, words: string[]) {
  return words[words.indexOf(option) + 1] ?? "";
}

export class ComputerOfATest {
  readonly started = new Array<Command>();
  readonly target: string;
  readonly certificate: X509Certificate;
  listing = LISTING_WITH_ONE_CERTIFICATE;
  contentOfTheBuild = "first build";
  failsAt = (_command: Command) => false;

  constructor(folder: string) {
    this.target = join(folder, "target");
    this.certificate = newCertificateIn(join(folder, "certificate"));
  }

  readonly start = (command: Command) => {
    this.started.push(command);
    if (this.failsAt(command)) {
      throw new Error("the computer of the test refused");
    }
    return this.answerTo(command);
  };

  private answerTo(command: Command) {
    switch (command.program) {
      case "git":
        return `${COMMIT}\n` as const;
      case "cargo":
        return this.answerOfCargo(command);
      case "swiftc":
        writeAProgram(wordAfter("-o", command.words), this.contentOfTheBuild);
        return "";
      case SECURITY:
        return this.listing;
      case CODESIGN:
        return this.answerOfCodesign(command);
      case SIPS:
      case ICONUTIL:
        return outputOf(command);
      case "/usr/bin/plutil":
        return "";
      default:
        return `${basename(command.program)} ${VERSION} ${COMMIT}\n` as const;
    }
  }

  private answerOfCargo({ words }: Command) {
    if (words[0] === "metadata") {
      return JSON.stringify({
        target_directory: this.target,
        packages: [
          { name: "hanji-app", version: VERSION },
          { name: "hanji-holder", version: VERSION },
        ],
      });
    }
    writeAProgram(
      join(this.target, "release", wordAfter("-p", words)),
      this.contentOfTheBuild,
    );
    return "";
  }

  private answerOfCodesign({ words }: Command) {
    const option = "--extract-certificates=";
    const prefix = words.find((word) => word.startsWith(option));
    if (prefix !== undefined) {
      write(`${prefix.slice(option.length)}0`, this.certificate.raw);
    }
    return "";
  }
}
