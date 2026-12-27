import assert from "node:assert/strict";

import {
  FILES_OF_THE_REPOSITORY,
  type SourceFile,
} from "hanji-web/configuration-files";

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
