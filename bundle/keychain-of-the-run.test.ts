import assert from "node:assert/strict";
import { X509Certificate } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import { makeAnIdentityIn } from "hanji-bundle/certificate";
import { type Command, outputOf } from "hanji-bundle/command";
import {
  lookAtTheSignatureOf,
  takeTheCertificateIn,
  takeTheKeychainAway,
} from "hanji-bundle/keychain-of-the-run";
import {
  KEYCHAIN_OF_THE_COMPUTER,
  KeychainsOfATest,
} from "hanji-bundle/keychains-of-a-test";
import { CODESIGN } from "hanji-bundle/signing";
import {
  folderOf,
  IDENTITY,
  newCertificateIn,
} from "hanji-bundle/world-of-a-test";

const ANOTHER_IDENTITY = IDENTITY.replaceAll("0", "9");

function giveAnotherName({ words }: Command) {
  const settings = words[words.indexOf("-config") + 1];
  if (words[0] === "req" && settings !== undefined) {
    const text = readFileSync(settings, "utf8");
    writeFileSync(settings, text.replace("Hanji Build", "Another Build"));
  }
}

function secretsOf(context: TestContext, prepare = (_command: Command) => {}) {
  const folder = folderOf(context);
  const { file, password } = makeAnIdentityIn(folder, (command) => {
    prepare(command);
    return outputOf(command);
  });
  return {
    HANJI_BUILD_CERTIFICATE: readFileSync(file, "base64"),
    HANJI_BUILD_CERTIFICATE_PASSWORD: password,
    fingerprint: new X509Certificate(
      readFileSync(join(folder, "certificate.pem")),
    ).fingerprint256,
  };
}

function worldOf(context: TestContext) {
  const folder = folderOf(context);
  const { fingerprint, ...secrets } = secretsOf(context);
  return {
    folder,
    fingerprint,
    keychains: new KeychainsOfATest(),
    environment: { GITHUB_ACTIONS: "true", RUNNER_TEMP: folder, ...secrets },
  };
}

test("the certificate is taken in: the new keychain stands before those of the computer, holds a key for codesign alone that cannot be taken out, and no other file is left", (context) => {
  const { folder, fingerprint, keychains, environment } = worldOf(context);
  assert.equal(takeTheCertificateIn(environment, keychains.start), fingerprint);
  const place = join(folder, "hanji-build.keychain-db");
  assert.deepEqual(keychains.list, [place, KEYCHAIN_OF_THE_COMPUTER]);
  assert.deepEqual(readdirSync(folder), ["hanji-build.keychain-db"]);
  const [words = []] = keychains.wordsOf("import");
  assert.deepEqual(words.slice(words.indexOf("-k")), [
    "-k",
    place,
    "-x",
    "-T",
    "/usr/bin/codesign",
  ]);
  assert.equal(keychains.wordsOf("set-key-partition-list").length, 1);
});

test("the import into the keychain of the run names no format, because security then lets the key be exported in spite of -x", (context) => {
  const { keychains, environment } = worldOf(context);
  takeTheCertificateIn(environment, keychains.start);
  const [words = []] = keychains.wordsOf("import");
  assert.ok(words.includes("-x"));
  assert.ok(!words.includes("-f"));
});

type Values = ReturnType<typeof worldOf>["environment"];

function refusalOf(context: TestContext, change: (values: Values) => object) {
  const { folder, keychains, environment } = worldOf(context);
  const values = { ...environment, ...change(environment) };
  let told = "";
  try {
    takeTheCertificateIn(values, keychains.start);
  } catch (error) {
    told = String(error);
  }
  assert.deepEqual(keychains.list, [KEYCHAIN_OF_THE_COMPUTER]);
  assert.deepEqual(readdirSync(folder), []);
  for (const secret of [
    values.HANJI_BUILD_CERTIFICATE,
    values.HANJI_BUILD_CERTIFICATE_PASSWORD,
  ]) {
    assert.ok(!secret || !told.includes(secret));
  }
  return told;
}

for (const [condition, value] of [
  ["not set", undefined],
  ["empty", ""],
] as const) {
  for (const name of [
    "HANJI_BUILD_CERTIFICATE",
    "HANJI_BUILD_CERTIFICATE_PASSWORD",
  ]) {
    test(`a value that cannot be used: ${name} is named when it is ${condition}`, (context) => {
      assert.match(
        refusalOf(context, () => ({ [name]: value })),
        new RegExp(`no value is given for ${name}:`),
      );
    });
  }
}

test("a value that cannot be used: both are named when neither is set", (context) => {
  assert.match(
    refusalOf(context, () => ({
      HANJI_BUILD_CERTIFICATE: "",
      HANJI_BUILD_CERTIFICATE_PASSWORD: "",
    })),
    /HANJI_BUILD_CERTIFICATE and HANJI_BUILD_CERTIFICATE_PASSWORD/,
  );
});

test("a value that cannot be used: a certificate that is not base64", (context) => {
  assert.match(
    refusalOf(context, ({ HANJI_BUILD_CERTIFICATE }) => ({
      HANJI_BUILD_CERTIFICATE: `${HANJI_BUILD_CERTIFICATE}\n`,
    })),
    /HANJI_BUILD_CERTIFICATE is not base64/,
  );
});

test("a value that cannot be used: the password of another certificate", (context) => {
  assert.match(
    refusalOf(context, () => ({
      HANJI_BUILD_CERTIFICATE_PASSWORD: "another password",
    })),
    /HANJI_BUILD_CERTIFICATE_PASSWORD does not open the certificate/,
  );
});

test("a value that cannot be used: a certificate with another name", (context) => {
  assert.match(
    refusalOf(context, () => {
      const { fingerprint: _, ...secrets } = secretsOf(
        context,
        giveAnotherName,
      );
      return secrets;
    }),
    /has another name than "Hanji Build": CN=Another Build/,
  );
});

test("a computer that has a certificate of that name already gets no second one", (context) => {
  const { folder, keychains, environment } = worldOf(context);
  keychains.identitiesOfTheComputer = [ANOTHER_IDENTITY];
  assert.throws(
    () => takeTheCertificateIn(environment, keychains.start),
    /holds 2 certificates "Hanji Build"/,
  );
  assert.deepEqual(keychains.list, [KEYCHAIN_OF_THE_COMPUTER]);
  assert.deepEqual(readdirSync(folder), []);
});

for (const value of [undefined, "false"]) {
  test(`the computer of a person: where GITHUB_ACTIONS is ${value} nothing is started`, (context) => {
    const { keychains, environment } = worldOf(context);
    const person = { ...environment, GITHUB_ACTIONS: value };
    for (const script of [takeTheCertificateIn, takeTheKeychainAway]) {
      assert.throws(
        () => script(person, keychains.start),
        /on a computer of GitHub alone/,
      );
    }
    assert.deepEqual(keychains.started, []);
  });
}

function keychainWithAKey(answer: string) {
  return `class: 0x80001000
attributes:
    "labl"<blob>="Hanji Build"
class: 0x00000010
attributes:
    0x00000000 <uint32>=0x00000010
    0x0000000E <uint32>=0x00000001
    0x00000010 <uint32>=${answer}
    0x00000011 <uint32>=0x00000000
` as const;
}

function signedAppOf(context: TestContext) {
  const folderOfTheRun = folderOf(context);
  const temporary = folderOf(context);
  const signing = newCertificateIn(folderOf(context));
  const look = (taken = signing, canBeTakenOut = false) =>
    lookAtTheSignatureOf(
      join(temporary, "Hanji.app"),
      { folderOfTheRun, temporary },
      ({ program, words }) => {
        if (program === CODESIGN) {
          const [, prefix = ""] = words[1]?.split("=") ?? [];
          writeFileSync(`${prefix}0`, signing.raw);
          return "";
        }
        return words[0] === "dump-keychain"
          ? keychainWithAKey(canBeTakenOut ? "0x00000001" : "0x00000000")
          : taken.toString();
      },
    );
  return { folderOfTheRun, temporary, signing, look };
}

test("the look at the signature gives the certificate that is in the keychain and signed the four programs, and leaves nothing", (context) => {
  const { folderOfTheRun, signing, look } = signedAppOf(context);
  assert.equal(look(), signing.fingerprint256);
  assert.deepEqual(readdirSync(folderOfTheRun), []);
});

test("the look at the signature refuses another certificate than that of the keychain", (context) => {
  const { look } = signedAppOf(context);
  assert.throws(
    () => look(newCertificateIn(folderOf(context))),
    /is signed with .+ and not with/,
  );
});

test("the look at the signature refuses a key that can be taken out", (context) => {
  const { signing, look } = signedAppOf(context);
  assert.throws(() => look(signing, true), /it answers 0x00000001$/);
});

for (const place of ["folderOfTheRun", "temporary"] as const) {
  for (const name of ["identity.p12", "hanji-certificate-a1b2c3"]) {
    test(`the look at the signature names ${name} that is left in the folder ${place}`, (context) => {
      const app = signedAppOf(context);
      writeFileSync(join(app[place], name), "left");
      assert.throws(() => app.look(), new RegExp(`holds ${name}`));
    });
  }
}

test("the keychain of the run is taken away, and those of the computer stay", (context) => {
  const { folder, keychains, environment } = worldOf(context);
  takeTheCertificateIn(environment, keychains.start);
  takeTheKeychainAway(environment, keychains.start);
  assert.deepEqual(keychains.list, [KEYCHAIN_OF_THE_COMPUTER]);
  assert.deepEqual(readdirSync(folder), []);
});

test("a certificate that is still found after the taking away is an error", (context) => {
  const { keychains, environment } = worldOf(context);
  takeTheCertificateIn(environment, keychains.start);
  keychains.identitiesOfTheComputer = [ANOTHER_IDENTITY];
  assert.throws(
    () => takeTheKeychainAway(environment, keychains.start),
    /still has a certificate "Hanji Build"/,
  );
});
