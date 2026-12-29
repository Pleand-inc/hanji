import { join } from "node:path";

import type { Command, Start } from "hanji-bundle/command";
import { type Cargo, cargoOfRustup } from "hanji-bundle/toolchain";
import * as z from "zod";

export const versionOfThreeNumbers = z.string().regex(/^\d+\.\d+\.\d+$/);

const workspace = z.object({
  target_directory: z.string().min(1),
  packages: z.array(
    z.object({ name: z.string(), version: versionOfThreeNumbers }),
  ),
});

const commit = z
  .string()
  .trim()
  .regex(/^[0-9a-f]{7,40}(-dirty)?$/);

export type BuildFacts = {
  version: string;
  commit: string;
  target: string;
  cargo: Cargo;
};

export function commandThatDescribesTheWorkspace(
  repository: string,
  cargo: Cargo,
) {
  return {
    ...cargo,
    words: [
      "metadata",
      "--no-deps",
      "--locked",
      "--format-version",
      "1",
      "--manifest-path",
      join(repository, "Cargo.toml"),
    ],
  } satisfies Command;
}

export function commandThatNamesTheCommit(repository: string) {
  return {
    program: "git",
    words: [
      "--no-optional-locks",
      "-C",
      repository,
      "describe",
      "--always",
      "--dirty",
      "--exclude=*",
      "--abbrev=12",
    ],
  } satisfies Command;
}

export function factsOfTheBuild(repository: string, start: Start) {
  const cargo = cargoOfRustup(repository, start);
  const described = workspace.parse(
    JSON.parse(start(commandThatDescribesTheWorkspace(repository, cargo))),
  );
  const versions = new Set(described.packages.map(({ version }) => version));
  const [version] = versions;
  if (version === undefined || versions.size > 1) {
    throw new Error(
      `the crates have not one version: ${[...versions].join(", ")}`,
    );
  }
  return {
    version,
    commit: commit.parse(start(commandThatNamesTheCommit(repository))),
    target: described.target_directory,
    cargo,
  } satisfies BuildFacts;
}
