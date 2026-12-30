import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

import {
  informationOf,
  informationOfTheService,
  propertyListOf,
} from "hanji-bundle/information";
import { COMMIT, VERSION } from "hanji-bundle/world-of-a-test";
import * as z from "zod";

const KEYS_OF_THE_PERMISSIONS = {
  microphone: ["NSMicrophoneUsageDescription"],
  camera: ["NSCameraUsageDescription"],
  "Apple events": ["NSAppleEventsUsageDescription"],
  contacts: ["NSContactsUsageDescription"],
  calendars: [
    "NSCalendarsUsageDescription",
    "NSCalendarsFullAccessUsageDescription",
    "NSCalendarsWriteOnlyAccessUsageDescription",
  ],
  photos: [
    "NSPhotoLibraryUsageDescription",
    "NSPhotoLibraryAddUsageDescription",
  ],
  location: [
    "NSLocationUsageDescription",
    "NSLocationWhenInUseUsageDescription",
  ],
  "the local network": ["NSLocalNetworkUsageDescription"],
  Bluetooth: ["NSBluetoothAlwaysUsageDescription"],
  "speech recognition": ["NSSpeechRecognitionUsageDescription"],
};

const HANGUL = /\p{Script=Hangul}/u;

const informationThatMacOsReads = z.record(z.string(), z.json());

function readByMacOs(propertyList: string) {
  const run = spawnSync(
    "/usr/bin/plutil",
    ["-convert", "json", "-o", "-", "-"],
    { input: propertyList, encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  return informationThatMacOsReads.parse(JSON.parse(run.stdout));
}

const information = informationOf({ version: VERSION, commit: COMMIT });

for (const [permission, keys] of Object.entries(KEYS_OF_THE_PERMISSIONS)) {
  test(`the property list holds a reason in Korean for ${permission}`, () => {
    const read = readByMacOs(propertyListOf(information));
    for (const key of keys) {
      assert.match(z.string().parse(read[key]), HANGUL, key);
    }
  });
}

test("the property list names the program of the window, the build and the oldest macOS", () => {
  const read = readByMacOs(propertyListOf(information));
  assert.partialDeepStrictEqual(read, {
    CFBundleIdentifier: "kr.co.salesmaker.hanji",
    CFBundleExecutable: "hanji",
    CFBundlePackageType: "APPL",
    CFBundleShortVersionString: VERSION,
    HanjiCommit: COMMIT,
    LSMinimumSystemVersion: "14.0",
    NSHighResolutionCapable: true,
  });
});

test("the service of the quick terminal: its program has no window and offers one service, without a key", () => {
  const read = readByMacOs(
    propertyListOf(
      informationOfTheService({ version: VERSION, commit: COMMIT }),
    ),
  );
  assert.partialDeepStrictEqual(read, {
    CFBundleIdentifier: "kr.co.salesmaker.hanji.service",
    CFBundleExecutable: "hanji-service",
    CFBundleShortVersionString: VERSION,
    HanjiCommit: COMMIT,
    LSMinimumSystemVersion: "14.0",
    LSBackgroundOnly: true,
  });
  assert.deepEqual(read["NSServices"], [
    {
      NSMenuItem: { default: "hanji 빠른 터미널 열기" },
      NSMessage: "quickTerminal",
      NSPortName: "hanji-service",
      NSRequiredContext: {},
    },
  ]);
});

test("a value with signs of XML and a value that is false are read as they were given", () => {
  const given = { "a<b": "x & <y>", off: false };
  assert.deepEqual(readByMacOs(propertyListOf(given)), given);
});
