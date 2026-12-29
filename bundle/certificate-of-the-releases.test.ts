import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { X509Certificate } from "node:crypto";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { commandThatOpens } from "hanji-bundle/certificate";
import { writeTheCertificateOfTheReleases } from "hanji-bundle/certificate-of-the-releases";
import { type Command, outputOf } from "hanji-bundle/command";
import { folderOf, write } from "hanji-bundle/world-of-a-test";

const FILE_OF_THE_CERTIFICATE = "HANJI_BUILD_CERTIFICATE";

const FILE_OF_THE_PASSWORD = "HANJI_BUILD_CERTIFICATE_PASSWORD";

const BOTH_FILES = [FILE_OF_THE_CERTIFICATE, FILE_OF_THE_PASSWORD];

const USE_FOR_SIGNING_CODE = "1.3.6.1.5.5.7.3.3";

const DAY = 24 * 60 * 60 * 1000;

function valuesIn(folder: string) {
  return {
    certificate: readFileSync(join(folder, FILE_OF_THE_CERTIFICATE), "utf8"),
    password: readFileSync(join(folder, FILE_OF_THE_PASSWORD), "utf8"),
  };
}

function openedWithItsPassword(folder: string, scratch: string) {
  const { certificate, password } = valuesIn(folder);
  const file = join(scratch, "opened.p12");
  write(file, Buffer.from(certificate, "base64"));
  const command = commandThatOpens({ file, password });
  return {
    certificates: outputOf(command),
    keys: outputOf({
      ...command,
      words: command.words.map((word) =>
        word === "-nokeys" ? "-nodes" : word,
      ),
    }),
  };
}

test("the two files: each holds its value alone for the user alone, and together they open one certificate of the form that signs the bundle", (context) => {
  const folder = join(folderOf(context), "new");
  writeTheCertificateOfTheReleases(folder, outputOf);
  assert.deepEqual(readdirSync(folder).toSorted(), BOTH_FILES);
  for (const name of BOTH_FILES) {
    assert.equal(statSync(join(folder, name)).mode & 0o777, 0o600);
  }
  const { certificate, password } = valuesIn(folder);
  assert.match(certificate, /^[A-Za-z\d+/]+={0,2}$/);
  assert.match(password, /^[\da-f]{48}$/);

  const opened = openedWithItsPassword(folder, folderOf(context));
  assert.equal(opened.certificates.match(/BEGIN CERTIFICATE/g)?.length, 1);
  assert.equal(opened.keys.match(/BEGIN (?:RSA )?PRIVATE KEY/g)?.length, 1);
  const { subject, issuer, publicKey, keyUsage, validFrom, validTo } =
    new X509Certificate(opened.certificates);
  assert.deepEqual(
    { subject, issuer },
    {
      subject: "CN=Hanji Build",
      issuer: "CN=Hanji Build",
    },
  );
  assert.equal(publicKey.asymmetricKeyType, "rsa");
  assert.equal(publicKey.asymmetricKeyDetails?.modulusLength, 2048);
  assert.deepEqual(keyUsage, [USE_FOR_SIGNING_CODE]);
  assert.equal((Date.parse(validTo) - Date.parse(validFrom)) / DAY, 3650);
});

test("two runs of the command make two keys and two passwords", (context) => {
  const [one, other] = ["one", "other"].map((name) => {
    const folder = join(folderOf(context), name);
    writeTheCertificateOfTheReleases(folder, outputOf);
    const { certificates } = openedWithItsPassword(folder, folderOf(context));
    return {
      password: valuesIn(folder).password,
      key: new X509Certificate(certificates).publicKey.export({
        type: "spki",
        format: "pem",
      }),
    };
  });
  assert.notEqual(one?.password, other?.password);
  assert.notEqual(one?.key, other?.key);
});

test("what the command does not touch: no keychain is asked, and the output holds neither value", (context) => {
  const started = new Array<Command>();
  writeTheCertificateOfTheReleases(folderOf(context), (command) => {
    started.push(command);
    return outputOf(command);
  });
  assert.deepEqual(
    [...new Set(started.map(({ program }) => program))],
    ["/usr/bin/openssl"],
  );

  const folder = folderOf(context);
  const { status, stdout, stderr } = spawnSync(
    process.execPath,
    [
      join(import.meta.dirname, "build.ts"),
      "--make-certificate-of-the-releases",
      folder,
    ],
    { encoding: "utf8", env: process.env },
  );
  assert.equal(status, 0);
  assert.equal(
    stdout,
    BOTH_FILES.map((name) => `${join(folder, name)}\n` as const).join(""),
  );
  for (const value of Object.values(valuesIn(folder))) {
    assert.ok(!(stdout + stderr).includes(value));
  }
});

for (const name of BOTH_FILES) {
  test(`a certificate is there: the command names ${name} and changes nothing`, (context) => {
    const folder = folderOf(context);
    write(join(folder, name), "from before");
    assert.throws(
      () => writeTheCertificateOfTheReleases(folder, outputOf),
      new RegExp(`/${name} is there already`),
    );
    assert.deepEqual(readdirSync(folder), [name]);
    assert.equal(readFileSync(join(folder, name), "utf8"), "from before");
  });
}
