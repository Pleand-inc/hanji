import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { join } from "node:path";

import type { SourceFile } from "hanji-web/configuration-files";
import type { drawings } from "hanji-web/drawing";
import { FOLDER_OF_THE_SOURCES, FOLDER_OF_THE_WEB } from "hanji-web/folders";

type Drawing = ReturnType<typeof drawings>[number];

const COLORS_OF_THE_PAGE = [
  "color-text-primary",
  "color-text-quiet",
  "color-background-panel",
  "color-background-hover",
  "color-border-edge",
] as const;

const SIZES_OF_THE_PAGE = ["radius-control", "size-button"] as const;

const WRITTEN_COLOR = '"(?<value>#[0-9a-fA-F]{3,8})"';

const WRITTEN_SIZE = "(?<value>[0-9]+)";

const PLACE_IN_THE_PAGE = /\{\{(?<part>[a-z-]+)\}\}/gu;

function tableIn(files: SourceFile[], file: string, name: string) {
  const text = files.find((one) => one.name === file)?.text ?? "";
  const entries = new RegExp(
    `${name}\\s+\\(table(?<entries>(?:[^()]|\\([^()]*\\))*)\\)`,
    "u",
  ).exec(text)?.groups?.entries;
  if (entries === undefined) {
    throw new Error(`${file} holds no table ${name}`);
  }
  return { place: `${name} of ${file}` as const, entries };
}

function valueIn(
  { place, entries }: ReturnType<typeof tableIn>,
  name: string,
  form: typeof WRITTEN_COLOR | typeof WRITTEN_SIZE,
) {
  const value = new RegExp(`:${name}\\s+${form}(?=\\s|$)`, "u").exec(entries)
    ?.groups?.value;
  if (value === undefined) {
    throw new Error(`${place} gives no value for :${name} that the page takes`);
  }
  return value;
}

type TableOfColors = "light-colors" | "dark-colors";

function colorsIn(files: SourceFile[], appearance: TableOfColors) {
  const ofTheWindow = tableIn(files, "tokens.scm", appearance);
  const ofTheTerminals = tableIn(files, "options.scm", `:${appearance}`);
  return [
    ...COLORS_OF_THE_PAGE.map(
      (name) =>
        `--${name}: ${valueIn(ofTheWindow, name, WRITTEN_COLOR)};` as const,
    ),
    `--terminal-background: ${valueIn(ofTheTerminals, "background", WRITTEN_COLOR)};`,
  ].join("\n");
}

function valuesOfTheTokens(files: SourceFile[]) {
  const sizes = tableIn(files, "tokens.scm", "sizes");
  return [
    ":root {",
    ...SIZES_OF_THE_PAGE.map(
      (name) => `--${name}: ${valueIn(sizes, name, WRITTEN_SIZE)}px;` as const,
    ),
    colorsIn(files, "light-colors"),
    "}",
    "@media (prefers-color-scheme: dark) {",
    ":root {",
    colorsIn(files, "dark-colors"),
    "}",
    "}",
  ].join("\n");
}

function inAnAttribute(text: string) {
  return text.replaceAll("&", "&amp;").replaceAll('"', "&quot;");
}

function sourceOfThePage(name: string) {
  return readFileSync(join(FOLDER_OF_THE_SOURCES, name), "utf8").trimEnd();
}

function scriptOfThePage() {
  return stripTypeScriptTypes(
    readFileSync(join(FOLDER_OF_THE_WEB, "copy-the-commands.ts"), "utf8"),
  ).trimEnd();
}

function iconOfThePage() {
  const bytes = readFileSync(join(FOLDER_OF_THE_SOURCES, "icon.png"));
  return `data:image/png;base64,${bytes.toString("base64")}` as const;
}

export function landingFrom(files: SourceFile[], { light, dark }: Drawing) {
  const parts = new Map([
    ["icon", iconOfThePage()],
    ["look", `${valuesOfTheTokens(files)}\n${sourceOfThePage("look.css")}`],
    ["drawing-in-light", inAnAttribute(light)],
    ["drawing-in-dark", inAnAttribute(dark)],
    ["script", scriptOfThePage()],
  ]);
  return `${sourceOfThePage("page.html").replaceAll(
    PLACE_IN_THE_PAGE,
    (place, part: string) => {
      const text = parts.get(part);
      if (text === undefined) throw new Error(`page.html asks for ${place}`);
      return text;
    },
  )}\n` as const;
}
