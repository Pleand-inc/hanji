import assert from "node:assert/strict";

import { FILES_OF_THE_REPOSITORY } from "hanji-web/configuration-files";

export const APPEARANCES = ["light", "dark"] as const;

export type Appearance = (typeof APPEARANCES)[number];

const TABLES = {
  light: {
    ofTheWindow: "(define light-colors",
    ofTheTerminals: ":light-colors",
  },
  dark: { ofTheWindow: "(define dark-colors", ofTheTerminals: ":dark-colors" },
} as const;

function textOf(name: string) {
  const file = FILES_OF_THE_REPOSITORY.find((one) => one.name === name);
  assert.ok(file);
  return file.text;
}

function tableAfter(head: string, text: string) {
  const [, table] = text.split(head);
  assert.ok(table !== undefined, head);
  return table.slice(0, table.indexOf(")"));
}

function partsOf(color: string) {
  const digits = /^#(?<digits>[0-9a-f]{6})$/u.exec(color)?.groups?.digits;
  const parts =
    digits === undefined
      ? color.match(/[\d.]+/gu)?.map(Number)
      : digits.match(/../gu)?.map((part) => Number.parseInt(part, 16));
  assert.ok(parts?.length === 3, `${color} is no color without a transparency`);
  return parts;
}

export function computedFormOf(color: string) {
  return `rgb(${partsOf(color).join(", ")})` as const;
}

export function colorsOfHanji(appearance: Appearance) {
  const { ofTheWindow, ofTheTerminals } = TABLES[appearance];
  const ground = /:background "(?<color>[^"]+)"/u.exec(
    tableAfter(ofTheTerminals, textOf("options.scm")),
  )?.groups?.color;
  assert.ok(ground !== undefined);
  const colors =
    tableAfter(ofTheWindow, textOf("tokens.scm")).match(/#[0-9a-f]{6}/gu) ?? [];
  return new Set<string>([...colors, ground].map(computedFormOf));
}

function luminanceOf(color: string) {
  const [red = 0, green = 0, blue = 0] = partsOf(color)
    .map((part) => part / 255)
    .map((part) =>
      part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4,
    );
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

export function contrastOf(color: string, ground: string) {
  const [darker = 0, lighter = 0] = [
    luminanceOf(color),
    luminanceOf(ground),
  ].toSorted((one, other) => one - other);
  return (lighter + 0.05) / (darker + 0.05);
}
