import { spawnSync } from "node:child_process";

export type Command = {
  program: string;
  words: string[];
  environment?: Record<string, string>;
  folder?: string;
};

export type Start = (command: Command) => string;

const MOST_BYTES_OF_AN_OUTPUT = 256 * 1024 * 1024;

export function outputOf({ program, words, environment, folder }: Command) {
  const run = spawnSync(program, words, {
    cwd: folder,
    encoding: "utf8",
    env: { ...process.env, ...environment },
    maxBuffer: MOST_BYTES_OF_AN_OUTPUT,
    stdio: ["ignore", "pipe", "inherit"],
  });
  if (run.error !== undefined) {
    throw new Error(`${program} was not started: ${run.error.message}`);
  }
  if (run.status !== 0) {
    throw new Error(
      `${program} ended with ${run.status ?? run.signal}\n${run.stdout}`,
    );
  }
  return run.stdout;
}
