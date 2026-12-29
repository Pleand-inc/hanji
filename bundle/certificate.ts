import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Command, Start } from "hanji-bundle/command";
import {
  CODESIGN,
  COMMAND_THAT_LISTS_THE_IDENTITIES,
  identitiesOfHanjiIn,
  NAME_OF_THE_CERTIFICATE,
  SECURITY,
} from "hanji-bundle/signing";

export const OPENSSL = "/usr/bin/openssl";

export const FOLDER_OF_A_CERTIFICATE = "hanji-certificate-";

const DAYS_OF_TEN_YEARS = "3650";

const VARIABLE_OF_THE_PASSWORD = "HANJI_PASSWORD_OF_THE_CERTIFICATE";

const SETTINGS = `[req]
distinguished_name = name
x509_extensions = extensions
prompt = no
[name]
CN = ${NAME_OF_THE_CERTIFICATE}
[extensions]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
` as const;

export type Identity = { file: string; password: string };

export function writeACertificateIn(folder: string, start: Start) {
  const settings = join(folder, "certificate.cnf");
  const files = {
    key: join(folder, "key.pem"),
    certificate: join(folder, "certificate.pem"),
  };
  writeFileSync(settings, SETTINGS);
  start({
    program: OPENSSL,
    words: [
      "req",
      "-x509",
      "-newkey",
      "rsa:2048",
      "-nodes",
      "-sha256",
      "-days",
      DAYS_OF_TEN_YEARS,
      "-config",
      settings,
      "-keyout",
      files.key,
      "-out",
      files.certificate,
    ],
  });
  return files;
}

export function makeAnIdentityIn(folder: string, start: Start) {
  const files = writeACertificateIn(folder, start);
  const identity = {
    file: join(folder, "identity.p12"),
    password: randomBytes(24).toString("hex"),
  } satisfies Identity;
  start({
    program: OPENSSL,
    words: [
      "pkcs12",
      "-export",
      "-inkey",
      files.key,
      "-in",
      files.certificate,
      "-name",
      NAME_OF_THE_CERTIFICATE,
      "-out",
      identity.file,
      "-passout",
      `env:${VARIABLE_OF_THE_PASSWORD}`,
    ],
    environment: { [VARIABLE_OF_THE_PASSWORD]: identity.password },
  });
  return identity;
}

export function commandThatOpens({ file, password }: Identity) {
  return {
    program: OPENSSL,
    words: [
      "pkcs12",
      "-in",
      file,
      "-nokeys",
      "-passin",
      `env:${VARIABLE_OF_THE_PASSWORD}`,
    ],
    environment: { [VARIABLE_OF_THE_PASSWORD]: password },
  } satisfies Command;
}

export function commandThatImports(
  { file, password }: Identity,
  choices: string[],
) {
  return {
    program: SECURITY,
    words: [
      "import",
      file,
      "-P",
      password,
      ...choices,
      "-T",
      CODESIGN,
    ],
  } satisfies Command;
}

export function makeTheCertificate(folder: string, start: Start) {
  const listing = start(COMMAND_THAT_LISTS_THE_IDENTITIES);
  if (identitiesOfHanjiIn(listing).length > 0) {
    throw new Error(
      `the keychain holds the certificate "${NAME_OF_THE_CERTIFICATE}" already: another one would make macOS ask for each permission again`,
    );
  }
  const identity = makeAnIdentityIn(folder, start);
  start(commandThatImports(identity, ["-f", "pkcs12"]));
}
