import { randomBytes, X509Certificate } from "node:crypto";
import { existsSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import {
  commandThatImports,
  FOLDER_OF_A_CERTIFICATE,
  type Identity,
} from "hanji-bundle/certificate";
import type { Start } from "hanji-bundle/command";
import { folderOfTheRunIn } from "hanji-bundle/computer-of-github";
import {
  certificateIn,
  secretsIn,
  writeTheIdentityInto,
} from "hanji-bundle/given-certificate";
import {
  certificateThatSigned,
  COMMAND_THAT_LISTS_THE_IDENTITIES,
  identitiesOfHanjiIn,
  identityThatSigns,
  NAME_OF_THE_CERTIFICATE,
  SECURITY,
} from "hanji-bundle/signing";
import type { Say } from "hanji-bundle/tried";

const PLACE_OF_A_KEYCHAIN = /^\s*"(.+)"$/gm;

const PROGRAMS_THAT_USE_THE_KEY = "apple-tool:,apple:,codesign:";

const ENDING_OF_AN_IDENTITY = ".p12";

const CLASS_OF_A_PRIVATE_KEY = "0x00000010";

const CAN_BE_TAKEN_OUT = /^\s*0x00000010 <uint32>=(\S+)/m;

function placeOfTheKeychain(folderOfTheRun: string) {
  return join(folderOfTheRun, "hanji-build.keychain-db");
}

function security(words: string[], start: Start) {
  return start({ program: SECURITY, words });
}

function keychainsInUse(start: Start) {
  const listing = security(["list-keychains", "-d", "user"], start);
  return Array.from(
    listing.matchAll(PLACE_OF_A_KEYCHAIN),
    ([, place = ""]) => place,
  );
}

function use(keychains: string[], start: Start) {
  security(["list-keychains", "-d", "user", "-s", ...keychains], start);
  const inUse = keychainsInUse(start);
  const lost = keychains.filter((place) => !inUse.includes(place));
  if (lost.length > 0) {
    throw new Error(`macOS does not use ${lost.join(" and ")}`);
  }
}

function makeTheKeychain(place: string, identity: Identity, start: Start) {
  const password = randomBytes(24).toString("hex");
  security(["create-keychain", "-p", password, place], start);
  security(["set-keychain-settings", place], start);
  security(["unlock-keychain", "-p", password, place], start);
  start(commandThatImports(identity, ["-k", place, "-x"]));
  security(
    [
      "set-key-partition-list",
      "-S",
      PROGRAMS_THAT_USE_THE_KEY,
      "-s",
      "-k",
      password,
      place,
    ],
    start,
  );
}

function takeAwayWhatWasMade(place: string, before: string[], start: Start) {
  if (!existsSync(place)) {
    return;
  }
  try {
    security(["delete-keychain", place], start);
    use(before, start);
  } catch (error) {
    console.error(`${place} was not taken away: ${String(error)}`);
  }
}

function importInto(place: string, identity: Identity, start: Start) {
  const before = keychainsInUse(start);
  try {
    makeTheKeychain(place, identity, start);
    use([place, ...before], start);
    identityThatSigns(start);
  } catch (error) {
    takeAwayWhatWasMade(place, before, start);
    throw error;
  }
}

export function takeTheCertificateIn(
  environment: NodeJS.ProcessEnv,
  start: Start,
  say: Say,
) {
  const folderOfTheRun = folderOfTheRunIn(environment);
  const secrets = secretsIn(environment);
  const work = mkdtempSync(join(folderOfTheRun, FOLDER_OF_A_CERTIFICATE));
  try {
    const identity = writeTheIdentityInto(work, secrets);
    const { fingerprint256 } = certificateIn(identity, start);
    importInto(placeOfTheKeychain(folderOfTheRun), identity, start);
    say(`certificate ${fingerprint256}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

function refuseAKeyThatCanBeTakenOut(place: string, start: Start) {
  const keys = security(["dump-keychain", place], start)
    .split(/^class: /m)
    .filter((entry) => entry.startsWith(CLASS_OF_A_PRIVATE_KEY));
  const answers = keys.map((key) => CAN_BE_TAKEN_OUT.exec(key)?.[1]);
  if (answers.length !== 1 || answers[0] !== "0x00000000") {
    throw new Error(
      `the keychain of the run does not hold one key that cannot be taken out: it answers ${answers.join(" and ") || "with no key"}`,
    );
  }
}

function refuseAFileWithTheCertificateIn(folder: string) {
  const left = readdirSync(folder, {
    recursive: true,
    encoding: "utf8",
  }).filter(
    (name) =>
      name.endsWith(ENDING_OF_AN_IDENTITY) ||
      name.includes(FOLDER_OF_A_CERTIFICATE),
  );
  if (left.length > 0) {
    throw new Error(`${folder} holds ${left.join(" and ")}`);
  }
}

export function lookAtTheSignatureOf(
  app: string,
  { folderOfTheRun, temporary }: { folderOfTheRun: string; temporary: string },
  start: Start,
) {
  refuseAFileWithTheCertificateIn(folderOfTheRun);
  refuseAFileWithTheCertificateIn(temporary);
  const place = placeOfTheKeychain(folderOfTheRun);
  const scratch = mkdtempSync(join(folderOfTheRun, "hanji-signature-"));
  try {
    const taken = new X509Certificate(
      security(
        ["find-certificate", "-c", NAME_OF_THE_CERTIFICATE, "-p", place],
        start,
      ),
    );
    const signed = certificateThatSigned(app, scratch, start);
    if (signed.fingerprint256 !== taken.fingerprint256) {
      throw new Error(
        `${app} is signed with ${signed.fingerprint256} and not with ${taken.fingerprint256}`,
      );
    }
    refuseAKeyThatCanBeTakenOut(place, start);
    return taken.fingerprint256;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

export function takeTheKeychainAway(
  environment: NodeJS.ProcessEnv,
  start: Start,
) {
  const place = placeOfTheKeychain(folderOfTheRunIn(environment));
  security(["delete-keychain", place], start);
  const known = identitiesOfHanjiIn(start(COMMAND_THAT_LISTS_THE_IDENTITIES));
  if (existsSync(place) || known.length > 0) {
    throw new Error(
      `the computer still has a certificate "${NAME_OF_THE_CERTIFICATE}"`,
    );
  }
}
