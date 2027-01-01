import assert from "node:assert/strict";
import { lstatSync, readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { outputOf } from "hanji-bundle/command";
import { placeOfAProgram, placeOfTheNotices } from "hanji-bundle/layout";
import {
  macOfThisRun,
  writeTheConfigurationOfTheTrialIn,
} from "hanji-bundle/mac";
import { wholeAppIn } from "hanji-bundle/whole-app-of-a-test";
import { folderOf, VERSION } from "hanji-bundle/world-of-a-test";

const mac = macOfThisRun(outputOf);

test("a process is told by its name, its number and the time of its start", () => {
  const self = mac.processes().filter(({ id }) => id === String(process.pid));
  assert.equal(self.length, 1);
  assert.match(self[0]?.begun ?? "", /^\w{3} \w{3} +\d+ \d\d:\d\d:\d\d \d{4}$/);
  assert.match(self[0]?.name ?? "", /^node/);
});

test("the file that a process runs is told by its number", () => {
  const self = { name: "node", id: String(process.pid), begun: "" };
  const node = String(lstatSync(realpathSync(process.execPath)).ino);
  assert.ok(mac.filesThatRun(self).some((file) => file.node === node));
});

test("the libraries of a program are read for both processors", () => {
  const answering = macOfThisRun(
    ({ words }) =>
      `/a/program:\n\t/usr/lib/for-${words[1]}.dylib (compatibility version 1.0.0, current version 1.0.0)\n`,
  );
  assert.deepEqual(answering.librariesOf("/a/program"), [
    "/usr/lib/for-arm64.dylib",
    "/usr/lib/for-x86_64.dylib",
  ]);
});

test("the mark of a download is found on a file of an app", (context) => {
  const app = wholeAppIn(folderOf(context), VERSION);
  assert.equal(mac.marksOfADownloadIn(app), "");
  mac.marksAsDownloaded(placeOfTheNotices(app));
  assert.match(mac.marksOfADownloadIn(app), /com\.apple\.quarantine/);
});

test("the requirement of a program is read and compared with a program", (context) => {
  const app = wholeAppIn(folderOf(context), VERSION);
  const [one, other] = [
    placeOfAProgram(app, "hanji-app"),
    placeOfAProgram(app, "hanji-holder"),
  ];
  const requirement = mac.requirementOf(one);
  assert.match(requirement, /^cdhash H"/);
  mac.verifies(app);
  mac.meets(one, requirement);
  assert.throws(() => {
    mac.meets(other, requirement);
  }, /codesign ended with/);
});

test("a window that shows the shell of the trial names its number", () => {
  const asked = new Array<string[]>();
  const answering = macOfThisRun(({ words }) => {
    asked.push(words);
    return "hanji-shell-4242\nsh-3.2$ \n";
  });
  const window = { name: "hanji", id: "7", begun: "" };
  assert.equal(answering.shellInTheWindowOf(window), "4242");
  assert.ok(asked[0]?.some((word) => word.includes("unix id is 7")));
});

test("a window that shows no shell of the trial is told with its parts", () => {
  const answering = macOfThisRun(() => "AXTextArea\nsh-3.2$ \n");
  assert.throws(
    () => answering.shellInTheWindowOf({ name: "hanji", id: "7", begun: "" }),
    /names no shell of the trial: AXTextArea\nsh-3\.2\$/,
  );
});

test("the configuration of the trial has a new tab name its shell and sets its folder", (context) => {
  const home = folderOf(context);
  writeTheConfigurationOfTheTrialIn(home);
  const file = join(home, ".config", "hanji", "hanjirc");
  assert.equal(
    readFileSync(file, "utf8"),
    'set new-tab-command /bin/sh -c "echo hanji-shell-$$; exec /bin/sh"\nset new-tab-folder ~/\n',
  );
});
