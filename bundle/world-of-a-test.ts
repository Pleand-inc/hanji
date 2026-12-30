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
import { LIPO } from "hanji-bundle/compiling";
import { ICONUTIL, SIPS } from "hanji-bundle/icon";
import {
  CODESIGN,
  NAME_OF_THE_CERTIFICATE,
  SECURITY,
} from "hanji-bundle/signing";

export const VERSION = "7.8.9";

export const COMMIT = "0123abcdef01";

export const CARGO_OF_RUSTUP = {
  program: "/tools/bin/cargo",
  environment: { RUSTC: "/tools/bin/rustc" },
};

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

export function writeAProgram(file: string, text: string) {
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
  for (const file of ["Build.swift", "main.swift"]) {
    write(join(repository, "swift", "hanji-service", "Sources", file), "");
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
  readonly folderOfTheLibrary: string;
  library = { name: "a-library", version: "1.2.3" };
  listing = LISTING_WITH_ONE_CERTIFICATE;
  contentOfTheBuild = "first build";
  processorsNamedBy = (_program: string) => "x86_64 arm64";
  failsAt = (_command: Command) => false;

  constructor(folder: string) {
    this.target = join(folder, "target");
    this.certificate = newCertificateIn(join(folder, "certificate"));
    this.folderOfTheLibrary = join(folder, "library");
    write(join(this.folderOfTheLibrary, "LICENSE"), "text of the library");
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
      case "rustup":
        return `${CARGO_OF_RUSTUP.program}\n` as const;
      case CARGO_OF_RUSTUP.program:
        return this.answerOfCargo(command);
      case "swiftc":
        writeAProgram(
          wordAfter("-o", command.words),
          wordAfter("-target", command.words),
        );
        return "";
      case LIPO:
        return this.answerOfLipo(command);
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

  private descriptionOfThePackages() {
    const ofTheRepository = ["hanji-app", "hanji-holder"].map((name) => ({
      name,
      version: VERSION,
      manifest_path: join(this.folderOfTheLibrary, "..", "Cargo.toml"),
      license: null,
      source: null,
    }));
    const library = {
      ...this.library,
      manifest_path: join(this.folderOfTheLibrary, "Cargo.toml"),
      license: "MIT",
      source: "registry",
    };
    return JSON.stringify({
      target_directory: this.target,
      packages: [...ofTheRepository, library],
    });
  }

  private answerOfCargo({ words }: Command) {
    if (words[0] === "metadata") {
      return words.includes("--no-deps")
        ? JSON.stringify({
            target_directory: this.target,
            packages: [
              { name: "hanji-app", version: VERSION },
              { name: "hanji-holder", version: VERSION },
            ],
          })
        : this.descriptionOfThePackages();
    }
    if (words[0] === "tree") {
      return [
        `hanji-app v${VERSION} (/repository/crates/hanji-app)`,
        `${this.library.name} v${this.library.version}`,
      ].join("\n");
    }
    const target = wordAfter("--target", words);
    writeAProgram(
      join(this.target, target, "release", wordAfter("-p", words)),
      target,
    );
    return "";
  }

  private answerOfLipo({ words }: Command) {
    if (words[0] === "-archs") {
      return `${this.processorsNamedBy(basename(words[1] ?? ""))}\n` as const;
    }
    const [joined = "", ...files] = words.slice(words.indexOf("-output") + 1);
    const targets = files.map((file) => readFileSync(file, "utf8"));
    if (
      targets.length !== 2 ||
      !targets.some((target) => /^(?:arm64|aarch64)-/.test(target)) ||
      !targets.some((target) => target.startsWith("x86_64-"))
    ) {
      throw new Error(`lipo joins no files for ${targets.join(" and ")}`);
    }
    writeAProgram(joined, this.contentOfTheBuild);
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
