import { X509Certificate } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { Command, Start } from "hanji-bundle/command";
import { placeOfAProgram, placeOfTheService } from "hanji-bundle/layout";
import {
  identifierOf,
  PROGRAM_OF_THE_ENCLAVE,
  PROGRAM_OF_THE_SERVICE,
  PROGRAM_OF_THE_WINDOW,
  PROGRAMS,
  type Program,
} from "hanji-bundle/programs";

export const CODESIGN = "/usr/bin/codesign";

export const SECURITY = "/usr/bin/security";

export const NAME_OF_THE_CERTIFICATE = "Hanji Build";

const IDENTITY = /^\s*\d+\) ([0-9A-F]{40}) "([^"]*)"/gm;

export const COMMAND_THAT_LISTS_THE_IDENTITIES = {
  program: SECURITY,
  words: ["find-identity", "-p", "codesigning"],
} satisfies Command;

export function identitiesOfHanjiIn(listing: string) {
  const ours = Array.from(listing.matchAll(IDENTITY)).filter(
    ([, , name]) => name === NAME_OF_THE_CERTIFICATE,
  );
  return [...new Set(ours.map(([, identity]) => identity))];
}

export function identityThatSigns(start: Start) {
  const identities = identitiesOfHanjiIn(
    start(COMMAND_THAT_LISTS_THE_IDENTITIES),
  );
  const [identity] = identities;
  if (identity === undefined) {
    throw new Error(
      `the keychain holds no certificate "${NAME_OF_THE_CERTIFICATE}": a person makes it once with --make-certificate`,
    );
  }
  if (identities.length > 1) {
    throw new Error(
      `the keychain holds ${identities.length} certificates "${NAME_OF_THE_CERTIFICATE}": keep the one that signed the builds before`,
    );
  }
  return identity;
}

function commandThatSigns(program: Program, place: string, identity: string) {
  const hardened =
    program === PROGRAM_OF_THE_ENCLAVE ? ["--options", "runtime"] : [];
  return {
    program: CODESIGN,
    words: [
      "--force",
      "--timestamp=none",
      ...hardened,
      "--identifier",
      identifierOf(program),
      "--sign",
      identity,
      place,
    ],
  } satisfies Command;
}

function placeThatIsSigned(bundle: string, program: Program) {
  return program === PROGRAM_OF_THE_SERVICE
    ? placeOfTheService(bundle)
    : placeOfAProgram(bundle, program);
}

export function commandsThatSign(bundle: string, identity: string) {
  const inner = PROGRAMS.filter((program) => program !== PROGRAM_OF_THE_WINDOW);
  return [
    ...inner.map((program) =>
      commandThatSigns(program, placeThatIsSigned(bundle, program), identity),
    ),
    commandThatSigns(PROGRAM_OF_THE_WINDOW, bundle, identity),
  ];
}

export function commandThatTakesTheCertificate(file: string, prefix: string) {
  return {
    program: CODESIGN,
    words: ["--display", `--extract-certificates=${prefix}`, file],
  } satisfies Command;
}

export function oneCertificateOfOurOwn(certificates: X509Certificate[]) {
  const [first] = certificates;
  if (first === undefined) {
    throw new Error("no program names a certificate");
  }
  if (
    certificates.some(
      ({ fingerprint256 }) => fingerprint256 !== first.fingerprint256,
    )
  ) {
    throw new Error("the programs are signed with more than one certificate");
  }
  if (first.issuer !== first.subject) {
    throw new Error(`an authority issued the certificate: ${first.issuer}`);
  }
  return first;
}

export function certificateThatSigned(
  bundle: string,
  scratch: string,
  start: Start,
) {
  return oneCertificateOfOurOwn(
    PROGRAMS.map((program) => {
      const prefix = join(scratch, `${program}-certificate-`);
      start(
        commandThatTakesTheCertificate(
          placeOfAProgram(bundle, program),
          prefix,
        ),
      );
      return new X509Certificate(readFileSync(`${prefix}0`));
    }),
  );
}
