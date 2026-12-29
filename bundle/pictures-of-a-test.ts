import { mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { outputOf } from "hanji-bundle/command";
import { ICONUTIL, SIPS } from "hanji-bundle/icon";
import { write } from "hanji-bundle/world-of-a-test";

const COLOURS = {
  red: "#ff0000",
  green: "#00ff00",
} as const;

export type Colour = keyof typeof COLOURS;

const PLACES_IN_A_BITMAP = {
  start: 10,
  width: 18,
  height: 22,
  bitsOfAPixel: 28,
} as const;

export function writeAPicture(file: string, colour: Colour) {
  const drawing = `${file}.svg` as const;
  write(
    drawing,
    `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024"><rect width="1024" height="1024" fill="${COLOURS[colour]}"/></svg>`,
  );
  outputOf({
    program: SIPS,
    words: ["--setProperty", "format", "png", drawing, "--out", file],
  });
}

function bitmapOf(picture: string) {
  const file = `${picture}.bmp` as const;
  outputOf({
    program: SIPS,
    words: ["--setProperty", "format", "bmp", picture, "--out", file],
  });
  return readFileSync(file);
}

function whatIsSeenIn(picture: string) {
  const bitmap = bitmapOf(picture);
  const width = bitmap.readInt32LE(PLACES_IN_A_BITMAP.width);
  const height = Math.abs(bitmap.readInt32LE(PLACES_IN_A_BITMAP.height));
  const bytesOfAPixel =
    bitmap.readUInt16LE(PLACES_IN_A_BITMAP.bitsOfAPixel) / 8;
  const bytesOfARow = Math.ceil((width * bytesOfAPixel) / 4) * 4;
  const middle =
    bitmap.readUInt32LE(PLACES_IN_A_BITMAP.start) +
    (height / 2) * bytesOfARow +
    (width / 2) * bytesOfAPixel;
  const bytes = bitmap.subarray(middle, middle + 3).toReversed();
  return {
    width,
    height,
    colour: `#${Buffer.from(bytes).toString("hex")}` as const,
  };
}

export function picturesIn(icon: string, scratch: string) {
  const folder = join(mkdtempSync(join(scratch, "pictures-")), "read.iconset");
  outputOf({
    program: ICONUTIL,
    words: ["--convert", "iconset", "--output", folder, icon],
  });
  return new Map(
    readdirSync(folder)
      .toSorted()
      .map((file) => [file, whatIsSeenIn(join(folder, file))]),
  );
}

export function tenPicturesOf(colour: Colour) {
  return new Map(
    (
      [
        ["icon_128x128.png", 128],
        ["icon_128x128@2x.png", 256],
        ["icon_16x16.png", 16],
        ["icon_16x16@2x.png", 32],
        ["icon_256x256.png", 256],
        ["icon_256x256@2x.png", 512],
        ["icon_32x32.png", 32],
        ["icon_32x32@2x.png", 64],
        ["icon_512x512.png", 512],
        ["icon_512x512@2x.png", 1024],
      ] as const
    ).map(([file, side]) => [
      file,
      { width: side, height: side, colour: COLOURS[colour] },
    ]),
  );
}
