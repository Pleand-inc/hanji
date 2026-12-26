import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { REPOSITORY } from "hanji-web/folders";

export interface SourceFile {
  name: string;
  text: string;
}

const FOLDER_OF_THE_CONFIGURATION = join(REPOSITORY, "configuration");

export const FILES_OF_THE_REPOSITORY = readdirSync(FOLDER_OF_THE_CONFIGURATION)
  .filter((name) => name.endsWith(".scm"))
  .map(
    (name) =>
      ({
        name,
        text: readFileSync(join(FOLDER_OF_THE_CONFIGURATION, name), "utf8"),
      }) satisfies SourceFile,
  );

export function withTheText(name: string, change: (text: string) => string) {
  return FILES_OF_THE_REPOSITORY.map((file) => {
    if (file.name !== name) return file;
    const text = change(file.text);
    assert.notEqual(text, file.text);
    return { name, text } satisfies SourceFile;
  });
}

export function withTheFormAtTheEnd(name: string, form: string) {
  return withTheText(name, (text) => `${text}\n${form}\n` as const);
}
