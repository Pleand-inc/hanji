import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
  FOLDER_OF_A_CERTIFICATE,
  makeAnIdentityIn,
} from "hanji-bundle/certificate";
import type { Start } from "hanji-bundle/command";

export const SECRET_OF_THE_CERTIFICATE = "HANJI_BUILD_CERTIFICATE";

export const SECRET_OF_THE_PASSWORD = "HANJI_BUILD_CERTIFICATE_PASSWORD";

export const SECRETS = [
  SECRET_OF_THE_CERTIFICATE,
  SECRET_OF_THE_PASSWORD,
] as const;

export type Secrets = Record<(typeof SECRETS)[number], string>;

function refuseAFolderWithASecret(folder: string) {
  for (const name of SECRETS) {
    const file = join(folder, name);
    if (existsSync(file)) {
      throw new Error(
        `${file} is there already: name a folder that holds neither ${SECRETS.join(" nor ")}`,
      );
    }
  }
}

function newSecrets(start: Start) {
  const work = mkdtempSync(join(tmpdir(), FOLDER_OF_A_CERTIFICATE));
  try {
    const { file, password } = makeAnIdentityIn(work, start);
    return {
      [SECRET_OF_THE_CERTIFICATE]: readFileSync(file, "base64"),
      [SECRET_OF_THE_PASSWORD]: password,
    } satisfies Secrets;
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

export function writeTheCertificateOfTheReleases(folder: string, start: Start) {
  refuseAFolderWithASecret(folder);
  const secrets = newSecrets(start);
  mkdirSync(folder, { recursive: true });
  return SECRETS.map((name) => {
    const file = join(folder, name);
    writeFileSync(file, secrets[name], { mode: 0o600, flag: "wx" });
    return file;
  });
}
