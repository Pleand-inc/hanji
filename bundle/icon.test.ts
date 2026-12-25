import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { type Command, outputOf } from "hanji-bundle/command";
import { makeTheIcon, pictureOfTheRepository, SIPS } from "hanji-bundle/icon";
import {
  picturesIn,
  tenPicturesOf,
  writeAPicture,
} from "hanji-bundle/pictures-of-a-test";
import { folderOf } from "hanji-bundle/world-of-a-test";

const REPOSITORY = resolve(import.meta.dirname, "..");

const COMPUTER_WITHOUT_XCODE = {
  DEVELOPER_DIR: "/no/such/folder",
  PATH: "/usr/bin:/bin",
};

function outputWithoutXcode(command: Command) {
  return outputOf({ ...command, environment: COMPUTER_WITHOUT_XCODE });
}

test("a computer without Xcode makes an icon with the ten pictures", (context) => {
  const folder = folderOf(context);
  const picture = join(folder, "icon.png");
  writeAPicture(picture, "red");
  const icon = makeTheIcon(picture, folder, outputWithoutXcode);
  assert.deepEqual(picturesIn(icon, folder), tenPicturesOf("red"));
});

test("the picture of the repository is a square of 1,024 pixels", () => {
  const told = outputOf({
    program: SIPS,
    words: [
      "--getProperty",
      "pixelWidth",
      "--getProperty",
      "pixelHeight",
      pictureOfTheRepository(REPOSITORY),
    ],
  });
  assert.match(told, /pixelWidth: 1024\n\s*pixelHeight: 1024\n/);
});
