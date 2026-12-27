import assert from "node:assert/strict";

import type { SourceFile } from "hanji-web/configuration-files";
import { outputOfCargo } from "hanji-web/toolchain";
import * as z from "zod";

const ANSWERS = z.array(
  z.object({
    out: z.string(),
    errors: z.string(),
    status: z.literal([0, 1]),
  }),
);

const LINE_ABOUT_THE_MISSING_FOLDER =
  /^.*so the default configuration is used\n/u;

export function answersOfTheApp(files: SourceFile[], calls: string[][]) {
  const answers = ANSWERS.parse(
    JSON.parse(
      outputOfCargo(
        [
          "run",
          "--quiet",
          "--locked",
          "--package",
          "hanji-app-with-other-files",
        ],
        JSON.stringify({ files, calls }),
      ),
    ),
  );
  assert.equal(answers.length, calls.length);
  return answers.map(({ out, errors, status }) => ({
    text: out.replace(/\n$/u, ""),
    lines: errors.replace(LINE_ABOUT_THE_MISSING_FOLDER, "").trimEnd(),
    isDrawn: status === 0,
  }));
}

export function drawingsOfTheApp(files: SourceFile[]) {
  const [list] = answersOfTheApp(files, [["--list"]]);
  assert.ok(list?.isDrawn);
  const names = list.text.split("\n");
  const documents = answersOfTheApp(
    files,
    names.flatMap((name) => [
      ["--appearance", "light", name],
      ["--appearance", "dark", name],
    ]),
  );
  assert.ok(documents.every(({ isDrawn }) => isDrawn));
  return names.map((name, place) => ({
    name,
    light: documents[place * 2]?.text,
    dark: documents[place * 2 + 1]?.text,
  }));
}
