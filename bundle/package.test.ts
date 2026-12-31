import assert from "node:assert/strict";
import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { runInNewContext } from "node:vm";

import { outputOf } from "hanji-bundle/command";
import { FUNCTION_THAT_CHECKS_THE_VERSION } from "hanji-bundle/distribution";
import { entriesIn } from "hanji-bundle/entries";
import { placeOfAProgram, placeOfTheIcon } from "hanji-bundle/layout";
import { makeThePackage, PKGUTIL, placeOfTheAppIn } from "hanji-bundle/package";
import { PROGRAMS } from "hanji-bundle/programs";
import { wholeAppIn } from "hanji-bundle/whole-app-of-a-test";
import { folderOf, write } from "hanji-bundle/world-of-a-test";

const folder = mkdtempSync(join(tmpdir(), "hanji-package-of-a-test-"));

const app = wholeAppIn(folder, "1.2.3");

const appBefore = entriesIn(app);

const file = makeThePackage(app, join(folder, "made"), outputOf);

const unpacked = join(folder, "unpacked");

outputOf({ program: PKGUTIL, words: ["--expand-full", file, unpacked] });

const component = join(unpacked, "hanji.pkg");

const distribution = readFileSync(join(unpacked, "Distribution"), "utf8");

const description = readFileSync(join(component, "PackageInfo"), "utf8");

after(() => {
  rmSync(folder, { recursive: true, force: true });
});

function contentsOf(place: string) {
  return entriesIn(place).map(({ path, kind, mode, content }) => ({
    path,
    kind,
    mode,
    content,
  }));
}

test("the package of an app: one file with the version of the app is written, its component names the version and the identifier, and the app stays as it was", () => {
  assert.deepEqual(readdirSync(join(folder, "made")), [
    "hanji-setup-1.2.3.pkg",
  ]);
  assert.match(
    description,
    /<pkg-info [^>]*identifier="kr\.co\.salesmaker\.hanji\.package"/,
  );
  assert.match(description, /<pkg-info [^>]*\bversion="1\.2\.3"/);
  assert.deepEqual(entriesIn(app), appBefore);
});

test("what the package holds: one component for the folder of the apps, with the app alone at its top", () => {
  assert.deepEqual(readdirSync(unpacked).toSorted(), [
    "Distribution",
    "hanji.pkg",
  ]);
  assert.match(description, /install-location="\/Applications"/);
  assert.deepEqual(readdirSync(join(component, "Payload")), ["Hanji.app"]);
  assert.deepEqual(contentsOf(placeOfTheAppIn(unpacked)), contentsOf(app));
});

test("the scripts of the package: its component holds the one that gives the app to the administrators, the one script of the file Distribution is the check of the version, and nothing is opened at the end", () => {
  assert.deepEqual(readdirSync(component).toSorted(), [
    "Bom",
    "PackageInfo",
    "Payload",
    "Scripts",
  ]);
  assert.deepEqual(readdirSync(join(component, "Scripts")), ["postinstall"]);
  assert.match(
    description,
    /<scripts>\s*<postinstall file="\.\/postinstall"[^>]*\/>\s*<\/scripts>/,
  );
  assert.equal(
    readFileSync(join(component, "Scripts", "postinstall"), "utf8"),
    [
      "#!/bin/sh",
      "set -eu",
      '/usr/bin/chgrp -hR admin "$2/Hanji.app"',
      '/bin/chmod -R g+w "$2/Hanji.app"',
      "",
    ].join("\n"),
  );
  assert.equal(distribution.match(/<script>/g)?.length, 1);
  assert.ok(
    distribution.includes(
      `<script><![CDATA[\n${FUNCTION_THAT_CHECKS_THE_VERSION}\n]]></script>`,
    ),
  );
  assert.doesNotMatch(
    distribution,
    /<(?:conclusion|welcome|readme|license|background)|launch|system\.run/i,
  );
});

test("nobody is asked to close a program, to restart or to log out", () => {
  assert.doesNotMatch(distribution + description, /must-close/);
  assert.match(description, /postinstall-action="none"/);
  assert.deepEqual(distribution.match(/onConclusion="[^"]*"/g), [
    'onConclusion="none"',
  ]);
});

test("the package leaves the app and the app inside it where it is told to and replaces them whole, whichever version is there", () => {
  assert.match(description, /<relocate\/>/);
  assert.match(description, /<bundle-version\/>/);
  assert.match(
    description,
    /<upgrade-bundle>\s*<bundle id="kr\.co\.salesmaker\.hanji"\/>\s*<bundle id="kr\.co\.salesmaker\.hanji\.service"\/>\s*<\/upgrade-bundle>/,
  );
});

test("the processors of the package", () => {
  assert.match(distribution, /hostArchitectures="arm64,x86_64"/);
});

for (const [version, isLetOn] of [
  ["13.7", false],
  ["14.0", true],
  ["27.2", true],
] as const) {
  test(`the version of macOS: the check ${isLetOn ? "lets the installation go on" : "refuses the installation"} for ${version}`, () => {
    const computer = {
      my: { result: { message: "" } },
      system: { version: { ProductVersion: version } },
    };
    assert.match(
      distribution,
      /<installation-check script="runsOnThisMac\(\)"/,
    );
    assert.equal(
      runInNewContext(
        `${FUNCTION_THAT_CHECKS_THE_VERSION}\nrunsOnThisMac()`,
        computer,
      ),
      isLetOn,
    );
    assert.equal(
      computer.my.result.message,
      isLetOn
        ? ""
        : "hanji를 설치하지 못했어요. macOS 14 이상에서 설치해 주세요",
    );
  });
}

for (const program of PROGRAMS) {
  test(`an app that is not whole: without ${program} no package is made`, (context) => {
    const broken = wholeAppIn(folderOf(context), "1.2.3");
    const into = join(folderOf(context), "into");
    rmSync(placeOfAProgram(broken, program));
    assert.throws(
      () => makeThePackage(broken, into, outputOf),
      new RegExp(`lacks ${program}$`),
    );
    assert.equal(existsSync(into), false);
  });
}

test("an app that is not whole: after a byte was changed the file is named and no package is made", (context) => {
  const broken = wholeAppIn(folderOf(context), "1.2.3");
  const into = join(folderOf(context), "into");
  const changed = placeOfTheIcon(broken);
  write(changed, "the icom");
  assert.throws(
    () => makeThePackage(broken, into, outputOf),
    (error) =>
      error instanceof Error && error.message.includes("Resources/hanji.icns"),
  );
  assert.equal(existsSync(into), false);
});
