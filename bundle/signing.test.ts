import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";

import {
  commandsThatSign,
  identityThatSigns,
  oneCertificateOfOurOwn,
} from "hanji-bundle/signing";
import {
  folderOf,
  IDENTITY,
  LISTING_WITH_ONE_CERTIFICATE,
  newCertificateIn,
} from "hanji-bundle/world-of-a-test";

const ANOTHER_IDENTITY = IDENTITY.replaceAll("0", "9");

test("the inner programs are signed before the bundle, each under a name of its own", () => {
  const signed = commandsThatSign("/Hanji.app", IDENTITY).map(({ words }) => ({
    name: words[words.indexOf("--identifier") + 1],
    identity: words[words.indexOf("--sign") + 1],
    place: words.at(-1),
  }));
  assert.deepEqual(signed, [
    {
      name: "kr.co.salesmaker.hanji.app",
      identity: IDENTITY,
      place: "/Hanji.app/Contents/MacOS/hanji-app",
    },
    {
      name: "kr.co.salesmaker.hanji.holder",
      identity: IDENTITY,
      place: "/Hanji.app/Contents/MacOS/hanji-holder",
    },
    {
      name: "kr.co.salesmaker.hanji.enclave",
      identity: IDENTITY,
      place: "/Hanji.app/Contents/MacOS/hanji-enclave",
    },
    {
      name: "kr.co.salesmaker.hanji.service",
      identity: IDENTITY,
      place: "/Hanji.app/Contents/Helpers/hanji-service.app",
    },
    { name: "kr.co.salesmaker.hanji", identity: IDENTITY, place: "/Hanji.app" },
  ]);
});

test("the program of the enclave alone has the hardened runtime", () => {
  const hardened = commandsThatSign("/Hanji.app", IDENTITY).filter(
    ({ words }) => words.join(" ").includes("--options runtime"),
  );
  assert.deepEqual(
    hardened.map(({ words }) => words.at(-1)),
    ["/Hanji.app/Contents/MacOS/hanji-enclave"],
  );
});

test("the certificate of hanji is found among others, also when it is listed twice", () => {
  const listing = `${LISTING_WITH_ONE_CERTIFICATE}  1) ${ANOTHER_IDENTITY} "Apple Development: someone"\n  2) ${IDENTITY} "Hanji Build"\n`;
  assert.equal(
    identityThatSigns(() => listing),
    IDENTITY,
  );
});

test("a keychain without the certificate is refused with the flag that makes it", () => {
  assert.throws(
    () => identityThatSigns(() => "     0 valid identities found\n"),
    /holds no certificate "Hanji Build".*--make-certificate/,
  );
});

test("a keychain with two certificates of hanji is refused", () => {
  const listing = `${LISTING_WITH_ONE_CERTIFICATE}  2) ${ANOTHER_IDENTITY} "Hanji Build"\n`;
  assert.throws(
    () => identityThatSigns(() => listing),
    /holds 2 certificates "Hanji Build"/,
  );
});

test("one certificate that no authority issued is taken", (context) => {
  const certificate = newCertificateIn(folderOf(context));
  assert.equal(oneCertificateOfOurOwn([certificate, certificate]), certificate);
});

test("programs with two certificates are refused", (context) => {
  const folder = folderOf(context);
  const certificates = ["one", "two"].map((name) =>
    newCertificateIn(join(folder, name)),
  );
  assert.throws(
    () => oneCertificateOfOurOwn(certificates),
    /more than one certificate/,
  );
});

test("programs without a certificate are refused", () => {
  assert.throws(() => oneCertificateOfOurOwn([]), /names a certificate/);
});
