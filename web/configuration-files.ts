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
