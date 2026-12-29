import { dirname, isAbsolute, join } from "node:path";

import type { Command, Start } from "hanji-bundle/command";
import * as z from "zod";

export interface Cargo extends Pick<Command, "program"> {
  environment: { RUSTC: string };
}

const placeOfCargo = z.string().trim().refine(isAbsolute);

function commandThatAsksRustup(repository: string) {
  return {
    program: "rustup",
    words: ["which", "cargo"],
    folder: join(repository, "bundle"),
  } satisfies Command;
}

function folderOfTheTools(repository: string, start: Start) {
  try {
    const answer = start(commandThatAsksRustup(repository));
    return dirname(placeOfCargo.parse(answer));
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    throw new Error(
      `rustup gave no cargo. The build of the bundle needs rustup, which reads bundle/rust-toolchain.toml and brings the libraries of both processors: ${reason}`,
      { cause: error },
    );
  }
}

export function cargoOfRustup(repository: string, start: Start) {
  const tools = folderOfTheTools(repository, start);
  return {
    program: join(tools, "cargo"),
    environment: { RUSTC: join(tools, "rustc") },
  } satisfies Cargo;
}
