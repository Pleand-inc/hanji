import { homedir } from "node:os";
import { join, resolve } from "node:path";

import * as z from "zod";

export const REPOSITORY = resolve(import.meta.dirname, "..");
export const FOLDER_OF_THE_WEB = import.meta.dirname;
export const FOLDER_OF_THE_BUILD = join(FOLDER_OF_THE_WEB, "out");
export const FOLDER_OF_THE_SOURCES = join(FOLDER_OF_THE_WEB, "landing");
export const FOLDER_OF_THE_LANDING = join(FOLDER_OF_THE_SOURCES, "out");
export const FOLDER_OF_CARGO =
  z.string().min(1).optional().parse(process.env.CARGO_HOME) ??
  join(homedir(), ".cargo");
