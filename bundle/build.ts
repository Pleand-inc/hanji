import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

import { makeTheBundle } from "hanji-bundle/bundling";
import { makeTheCertificate } from "hanji-bundle/certificate";
import { outputOf } from "hanji-bundle/command";
import { NAME_OF_THE_CERTIFICATE } from "hanji-bundle/signing";

const repository = resolve(import.meta.dirname, "..");

function makeTheCertificateOfThisComputer() {
  const folder = mkdtempSync(join(tmpdir(), "hanji-certificate-"));
  try {
    makeTheCertificate(folder, outputOf);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
  console.log(
    `the keychain holds the certificate "${NAME_OF_THE_CERTIFICATE}"`,
  );
}

function makeTheBundleIn(folder: string) {
  const { place, version, commit, certificate } = makeTheBundle(
    { repository, into: folder },
    outputOf,
  );
  console.log(`${place}\n${version} ${commit}\ncertificate ${certificate}`);
}

try {
  const { values: options } = parseArgs({
    options: {
      into: { type: "string" },
      "make-certificate": { type: "boolean", default: false },
    },
  });
  if (options["make-certificate"]) {
    makeTheCertificateOfThisComputer();
  } else {
    makeTheBundleIn(
      resolve(options.into ?? join(repository, "target", "bundle")),
    );
  }
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
}
