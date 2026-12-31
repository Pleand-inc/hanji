import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import { placeOfAProgram } from "hanji-bundle/layout";
import { MacOfATest, triedIn } from "hanji-bundle/mac-of-a-test";
import { tryThePackage } from "hanji-bundle/trial";
import { folderOf, write } from "hanji-bundle/world-of-a-test";

function worldOf(context: TestContext) {
  const folder = folderOf(context);
  return { mac: new MacOfATest(folder), tried: triedIn(folder) };
}

test("the installations of the trial: the package alone, beside other builds, over an app that lacks files, over one of a person, over one that root alone can write, over the lower version in use, the lower version over it, and two updates by the command", async (context) => {
  const { mac, tried } = worldOf(context);
  const said = new Array<string>();
  await tryThePackage(tried, mac, (sentence) => said.push(sentence));
  assert.deepEqual(mac.installations, [
    "1.2.3 over no app",
    "1.2.3 over no app",
    "1.2.3 over no app",
    "1.2.3 over no app",
    "1.2.3 over 1.2.3",
    "1.2.3 over no app",
    "1.2.3 over 1.2.3",
    "the app is left to root alone",
    "1.2.3 over 1.2.3",
    "0.0.1 over no app",
    "1.2.3 over 0.0.1 in use",
    "0.0.1 over 1.2.3 in use",
    "1.2.3 over 0.0.1 by the command",
    "1.2.3 over 1.2.3 by the command",
  ]);
  assert.match(said.join("\n"), /was not whole for [\d.]+ ms/);
  assert.deepEqual(mac.otherAppsIn(), []);
});

type Fault = [name: string, spoil: (mac: MacOfATest) => void, refusal: RegExp];

for (const [name, spoil, refusal] of [
  [
    "puts the app elsewhere",
    (mac) => {
      mac.afterAnInstallation = () => {
        renameSync(mac.installed, join(mac.home, "Hanji.app"));
      };
    },
    /, lacks Contents\/Info\.plist/,
  ],
  [
    "leaves a program out",
    (mac) => {
      mac.afterAnInstallation = () => {
        rmSync(placeOfAProgram(mac.installed, "hanji-holder"));
      };
    },
    /lacks Contents\/MacOS\/hanji-holder/,
  ],
  [
    "changes a byte of a file",
    (mac) => {
      mac.afterAnInstallation = () => {
        write(placeOfAProgram(mac.installed, "hanji-app"), "other bytes");
      };
    },
    /has other bytes in Contents\/MacOS\/hanji-app/,
  ],
  [
    "ends the running hanji",
    (mac) => {
      mac.afterAnInstallation = () => {
        mac.end("hanji");
      };
    },
    /the installation ended hanji \d+ of today/,
  ],
  [
    "ends the shell of the tab",
    (mac) => {
      mac.afterAnInstallation = () => {
        mac.end("sh");
      };
    },
    /the installation ended sh \d+ of today/,
  ],
  [
    "gives a file another owner than root",
    (mac) => {
      mac.owner = "501";
    },
    /belongs to 501/,
  ],
  [
    "lets another user write a file",
    (mac) => {
      mac.afterAnInstallation = () => {
        chmodSync(placeOfAProgram(mac.installed, "hanji-app"), 0o777);
      };
    },
    /hanji-app can be written by a user who is no administrator: 777/,
  ],
  [
    "gives a file to another group",
    (mac) => {
      mac.group = "0";
    },
    /belongs to 0 and to the group 0/,
  ],
  [
    "leaves a file to root alone",
    (mac) => {
      mac.isWrittenByTheGroup = false;
    },
    /cannot be written by an administrator: 755/,
  ],
  [
    "installs an app whose command leaves the app from before beside the new one",
    (mac) => {
      mac.leavesTheAppFromBefore = true;
    },
    /the installation changed .*\.Hanji-next-501\.app/,
  ],
  [
    "installs an app whose command gives the new app to another group",
    (mac) => {
      mac.afterAnUpdate = () => {
        mac.group = "20";
      };
    },
    /belongs to 501 and to the group 20/,
  ],
  [
    "installs an app whose command ends the shell of the tab",
    (mac) => {
      mac.afterAnUpdate = () => {
        mac.end("sh");
      };
    },
    /the installation changed the programs of hanji/,
  ],
  [
    "installs an app whose command ends the holder",
    (mac) => {
      mac.afterAnUpdate = () => {
        mac.end("hanji-holder");
      };
    },
    /the installation changed the programs of hanji/,
  ],
  [
    "leaves a file of the version before in the bundle",
    (mac) => {
      mac.afterAnInstallation = () => {
        if (mac.isInUse) {
          mac.leavesAFileFromBefore();
        }
      };
    },
    /holds Contents\/Resources\/from-before\.txt, which is not in it/,
  ],
  [
    "leaves the mark of the download on the app",
    (mac) => {
      mac.marks = "Hanji.app: com.apple.quarantine: 0083";
    },
    /has the mark of a download/,
  ],
  [
    "installs an app that does not show the tab after the update",
    (mac) => {
      mac.keepsTheShell = false;
    },
    /and after the update sh \d+ of today/,
  ],
  [
    "starts a program of hanji",
    (mac) => {
      mac.afterAnInstallation = () => {
        mac.begin("hanji-holder");
      };
    },
    /hanji-holder runs after the installation/,
  ],
  [
    "installs a file outside the app",
    (mac) => {
      mac.records.push("Library/of-hanji.plist");
    },
    /the record of the installation names Library\/of-hanji\.plist/,
  ],
  [
    "changes the app beside it",
    (mac) => {
      mac.afterAnInstallation = () => {
        for (const app of mac.otherAppsIn()) {
          write(join(mac.apps, app, "Contents", "Info.plist"), "changed");
        }
      };
    },
    /the installation changed .*Beside hanji\.app/,
  ],
  [
    "is another app to macOS",
    (mac) => {
      mac.requirementOfTheInstalledApp =
        'identifier "kr.co.salesmaker.hanji" and certificate leaf = H"2"';
    },
    /macOS knows hanji by "/,
  ],
  [
    "shows an app with a part of its files",
    (mac) => {
      mac.filesBetween = [{ "Contents/Info.plist": "of another version" }];
    },
    /before the first file of the package a listing held Contents\/Info\.plist/,
  ],
  [
    "links a library that macOS does not have",
    (mac) => {
      mac.libraries = ["/opt/homebrew/lib/libssl.dylib"];
    },
    /hanji links \/opt\/homebrew\/lib\/libssl\.dylib/,
  ],
] satisfies Fault[]) {
  test(`a package that fails its trial: it ${name}`, async (context) => {
    const { mac, tried } = worldOf(context);
    spoil(mac);
    await assert.rejects(
      tryThePackage(tried, mac, () => {}),
      refusal,
    );
  });
}

test("an installation that breaks off while the app is watched ends the watch, and the trial with the error of the installation", async (context) => {
  const { mac, tried } = worldOf(context);
  let wasWatched = false;
  mac.afterAnInstallation = () => {
    if (mac.isInUse) {
      wasWatched = mac.isWatched;
      throw new Error("the installer ended with 1");
    }
  };
  await assert.rejects(
    tryThePackage(tried, mac, () => {}),
    /^Error: the installer ended with 1$/,
  );
  assert.equal(wasWatched, true);
  assert.equal(mac.isWatched, false);
});

test("the trial on the computer of a person: it ends with an error before it does anything", (context) => {
  const { status, stderr } = spawnSync(
    process.execPath,
    [join(import.meta.dirname, "try-the-package.ts"), folderOf(context)],
    { encoding: "utf8", env: { ...process.env, GITHUB_ACTIONS: "" } },
  );
  assert.equal(status, 1);
  assert.match(stderr, /on a computer of GitHub alone/);
});
