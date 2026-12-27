import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { SourceFile } from "hanji-web/configuration-files";
import { landingFrom } from "hanji-web/landing";
import { drawingsOf } from "hanji-web/started-module";

export const EXAMPLE_OF_THE_LANDING = "창/좁은 창";

export function writeTheLanding(files: SourceFile[], folder: string) {
  const drawing = drawingsOf(files).find(
    ({ name }) => name === EXAMPLE_OF_THE_LANDING,
  );
  if (drawing === undefined) {
    throw new Error(`the files declare no example ${EXAMPLE_OF_THE_LANDING}`);
  }
  const text = landingFrom(files, drawing);
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  const place = join(folder, "index.html");
  writeFileSync(place, text);
  return place;
}
