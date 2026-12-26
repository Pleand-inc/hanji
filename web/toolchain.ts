import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";

import { FOLDER_OF_THE_WEB } from "hanji-web/folders";

function folderOfTheTools() {
  const { error, status, stdout } = spawnSync("rustup", ["which", "cargo"], {
    cwd: FOLDER_OF_THE_WEB,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
  });
  if (error !== undefined || status !== 0) {
    throw new Error(
      "rustup gave no cargo. The build for the web needs rustup, which reads web/rust-toolchain.toml and brings the target for WebAssembly",
      { cause: error },
    );
  }
  return dirname(stdout.trim());
}

export function outputOfCargo(words: string[], input = "") {
  const tools = folderOfTheTools();
  const { error, status, stdout } = spawnSync(join(tools, "cargo"), words, {
    cwd: FOLDER_OF_THE_WEB,
    encoding: "utf8",
    env: { ...process.env, RUSTC: join(tools, "rustc") },
    input,
    maxBuffer: Infinity,
    stdio: ["pipe", "pipe", "inherit"],
  });
  if (error !== undefined) throw error;
  if (status !== 0) {
    throw new Error(`cargo ${words.join(" ")} ended with ${status ?? "none"}`);
  }
  return stdout;
}
