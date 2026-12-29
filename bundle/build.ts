import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

import { makeTheBundle } from "hanji-bundle/bundling";
import {
  FOLDER_OF_A_CERTIFICATE,
  makeTheCertificate,
} from "hanji-bundle/certificate";
import { writeTheCertificateOfTheReleases } from "hanji-bundle/certificate-of-the-releases";
import { outputOf } from "hanji-bundle/command";
import { runAsAScript } from "hanji-bundle/script";
import { NAME_OF_THE_CERTIFICATE } from "hanji-bundle/signing";

const repository = resolve(import.meta.dirname, "..");

function makeTheCertificateOfThisComputer() {
  const folder = mkdtempSync(join(tmpdir(), FOLDER_OF_A_CERTIFICATE));
  try {
    makeTheCertificate(folder, outputOf);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
  console.log(
    `the keychain holds the certificate "${NAME_OF_THE_CERTIFICATE}"`,
  );
}

function makeTheCertificateOfTheReleasesIn(folder: string) {
  console.log(writeTheCertificateOfTheReleases(folder, outputOf).join("\n"));
}

function makeTheBundleIn(folder: string) {
  const { place, version, commit, certificate } = makeTheBundle(
    { repository, into: folder },
    outputOf,
  );
  console.log(`${place}\n${version} ${commit}\ncertificate ${certificate}`);
}

await runAsAScript(() => {
  const { values: options } = parseArgs({
    options: {
      into: { type: "string" },
      "make-certificate": { type: "boolean", default: false },
      "make-certificate-of-the-releases": { type: "string" },
    },
  });
  const folderOfTheReleases = options["make-certificate-of-the-releases"];
  if (options["make-certificate"]) {
    makeTheCertificateOfThisComputer();
  } else if (folderOfTheReleases === undefined) {
    makeTheBundleIn(
      resolve(options.into ?? join(repository, "target", "bundle")),
    );
  } else {
    makeTheCertificateOfTheReleasesIn(resolve(folderOfTheReleases));
  }
});
