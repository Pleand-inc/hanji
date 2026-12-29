import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";

import type { Command, Start } from "hanji-bundle/command";

export const NAME_OF_THE_ICON = "hanji.icns";

export const SIPS = "/usr/bin/sips";

export const ICONUTIL = "/usr/bin/iconutil";

const SIDES_IN_POINTS = [16, 32, 128, 256, 512] as const;

export const PICTURES_OF_THE_ICON = SIDES_IN_POINTS.flatMap(
  (side) =>
    [
      { file: `icon_${side}x${side}.png`, pixels: side },
      { file: `icon_${side}x${side}@2x.png`, pixels: side * 2 },
    ] as const,
);

export type PictureOfTheIcon = (typeof PICTURES_OF_THE_ICON)[number];

export function pictureOfTheRepository(repository: string) {
  const picture = join(repository, "bundle", "icon.png");
  if (!existsSync(picture)) {
    throw new Error(
      `the icon is made from a picture that is missing: ${picture} was not found`,
    );
  }
  return picture;
}

function commandThatScales(
  picture: string,
  { file, pixels }: PictureOfTheIcon,
  folder: string,
) {
  const side = String(pixels);
  return {
    program: SIPS,
    words: [
      "--resampleHeightWidth",
      side,
      side,
      picture,
      "--out",
      join(folder, file),
    ],
  } satisfies Command;
}

export function makeTheIcon(picture: string, scratch: string, start: Start) {
  const folder = join(scratch, "hanji.iconset");
  mkdirSync(folder);
  for (const scaled of PICTURES_OF_THE_ICON) {
    start(commandThatScales(picture, scaled, folder));
  }
  const icon = join(scratch, NAME_OF_THE_ICON);
  start({
    program: ICONUTIL,
    words: ["--convert", "icns", "--output", icon, folder],
  });
  return icon;
}
