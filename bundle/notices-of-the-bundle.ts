import type { BuildFacts } from "hanji-bundle/build-facts";
import type { Start } from "hanji-bundle/command";
import { TARGETS_OF_RUST } from "hanji-bundle/compiling";
import { PROCESSORS } from "hanji-bundle/programs";
import { type LinkedPrograms, noticesOf } from "hanji-installer/notices";

export const PROGRAMS_IN_RUST = {
  packages: ["hanji-app", "hanji-holder"],
  targets: PROCESSORS.map((processor) => TARGETS_OF_RUST[processor]),
} satisfies LinkedPrograms;

export function noticesOfTheBundle(
  repository: string,
  { cargo }: Pick<BuildFacts, "cargo">,
  start: Start,
) {
  return noticesOf(PROGRAMS_IN_RUST, (tool, words) =>
    start({
      program: tool === "cargo" ? cargo.program : cargo.environment.RUSTC,
      words,
      environment: cargo.environment,
      folder: repository,
    }),
  );
}
