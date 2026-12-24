import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { test } from "node:test";

import { makeTheCertificate } from "hanji-bundle/certificate";
import { type Command, outputOf } from "hanji-bundle/command";
import { SECURITY } from "hanji-bundle/signing";
import {
  folderOf,
  LISTING_WITH_ONE_CERTIFICATE,
  newCertificateIn,
} from "hanji-bundle/world-of-a-test";

const USE_FOR_SIGNING_CODE = "1.3.6.1.5.5.7.3.3";

test("the certificate signs code and its issuer is its subject", (context) => {
  const { issuer, subject, keyUsage } = newCertificateIn(folderOf(context));
  assert.equal(issuer, "CN=Hanji Build");
  assert.equal(subject, issuer);
  assert.deepEqual(keyUsage, [USE_FOR_SIGNING_CODE]);
});

test("the certificate goes into the keychain with its key, for codesign alone", (context) => {
  const imported = new Array<string[]>();
  makeTheCertificate(folderOf(context), (command: Command) => {
    if (command.program !== SECURITY) {
      return outputOf(command);
    }
    if (command.words[0] === "import") {
      imported.push(command.words);
      assert.ok(existsSync(command.words[1] ?? ""));
    }
    return "";
  });
  assert.equal(imported.length, 1);
  assert.deepEqual(imported[0]?.slice(-2), ["-T", "/usr/bin/codesign"]);
});

test("a second certificate is not made", (context) => {
  const started = new Array<Command>();
  assert.throws(() => {
    makeTheCertificate(folderOf(context), (command) => {
      started.push(command);
      return LISTING_WITH_ONE_CERTIFICATE;
    });
  }, /holds the certificate "Hanji Build" already/);
  assert.equal(started.length, 1);
});
