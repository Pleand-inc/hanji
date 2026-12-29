import { setTimeout as pause } from "node:timers/promises";

import { plain } from "code-checks/values/kind";
import { outputOf } from "hanji-bundle/command";
import {
  outcomeOfTheComparison,
  type WaitUntil,
} from "hanji-bundle/comparing-memory";

const begun = performance.now();

const waitUntil = (async (sinceTheStart) => {
  const passed = performance.now() - begun;
  await pause(Math.max(0, plain(sinceTheStart) - passed));
}) satisfies WaitUntil;

const { status, lines } = await outcomeOfTheComparison(outputOf, waitUntil);
const say = status === 2 ? console.error : console.log;
say(lines.join("\n"));
process.exitCode = status;
