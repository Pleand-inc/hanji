import * as z from "zod";

const variablesOfAComputerOfGitHub = z.object({
  GITHUB_ACTIONS: z.literal("true"),
  RUNNER_TEMP: z.string().min(1),
});

export function folderOfTheRunIn(environment: NodeJS.ProcessEnv) {
  const read = variablesOfAComputerOfGitHub.safeParse(environment);
  if (!read.success) {
    throw new Error(
      "this script changes the computer that it runs on, so it runs on a computer of GitHub alone",
    );
  }
  return read.data.RUNNER_TEMP;
}
