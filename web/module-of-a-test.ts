import { readFileSync } from "node:fs";
import { join } from "node:path";

import { drawings, initSync } from "hanji-web/drawing";
import type { SourceFile } from "hanji-web/files-of-a-test";
import { FOLDER_OF_THE_BUILD } from "hanji-web/folders";

export const BYTES_OF_THE_MODULE = readFileSync(
  join(FOLDER_OF_THE_BUILD, "drawing_bg.wasm"),
);

initSync({ module: BYTES_OF_THE_MODULE });

export function drawingsFrom(names: string[], texts: string[]) {
  return drawings(names, texts);
}

export function drawingsOf(files: SourceFile[]) {
  return drawingsFrom(
    files.map(({ name }) => name),
    files.map(({ text }) => text),
  );
}

export function failureOf(draw: () => unknown) {
  try {
    draw();
  } catch (error) {
    if (error instanceof Error) return error.message;
    throw error;
  }
  throw new Error("the call gave drawings, and a failure was expected");
}
