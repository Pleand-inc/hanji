import { spawnSync } from "node:child_process";

export type Command = {
  program: string;
  words: string[];
  environment?: Record<string, string>;
  folder?: string;
};

export type Start = (command: Command) => string;

export function outputOf({ program, words, environment, folder }: Command) {
  const run = spawnSync(program, words, {
    cwd: folder,
    encoding: "utf8",
    env: { ...process.env, ...environment },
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
