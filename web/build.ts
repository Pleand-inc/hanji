import { rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

import {
  FOLDER_OF_CARGO,
  FOLDER_OF_THE_BUILD,
  REPOSITORY,
} from "hanji-web/folders";
import { outputOfCargo } from "hanji-web/toolchain";

const TARGET = "wasm32-unknown-unknown";

const NAMES_FOR_THE_FOLDERS_OF_THIS_COMPUTER = [
  `--remap-path-prefix=${homedir()}=home`,
  `--remap-path-prefix=${FOLDER_OF_CARGO}=cargo`,
  `--remap-path-prefix=${REPOSITORY}=hanji`,
];

rmSync(FOLDER_OF_THE_BUILD, { recursive: true, force: true });
outputOfCargo([
  "build",
  "--release",
  "--locked",
  "--target",
  TARGET,
  "--package",
  "hanji-web-drawing",
  "--config",
  `build.rustflags=${JSON.stringify(NAMES_FOR_THE_FOLDERS_OF_THIS_COMPUTER)}`,
]);
outputOfCargo([
  "run",
  "--quiet",
  "--locked",
  "--package",
  "hanji-web-bindings",
  "--",
  join("target", TARGET, "release", "hanji_web_drawing.wasm"),
  FOLDER_OF_THE_BUILD,
]);
console.log(FOLDER_OF_THE_BUILD);
