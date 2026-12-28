import { fsyncSync, openSync, writeSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const millisecondsOfAStep = 100;
const millisecondsThatAreLate = 500;
const folder = process.env["RUNNER_TEMP"] ?? tmpdir();
const file = openSync(join(folder, "probe-of-the-disk"), "w");

const millisecondsSince = (start: bigint) => Number(process.hrtime.bigint() - start) / 1_000_000;

let steps = 0;
let lateSteps = 0;
let lateWrites = 0;
let longestStep = 0;
let longestWrite = 0;
let lastStep = process.hrtime.bigint();
let lastTimeOfTheDay = Date.now();

const say = (what: object) => {
  console.log(JSON.stringify({ at: new Date().toISOString(), ...what }));
};

setInterval(() => {
  const sinceTheLastStep = millisecondsSince(lastStep);
  const ofTheDay = Date.now() - lastTimeOfTheDay;
  steps += 1;
  longestStep = Math.max(longestStep, sinceTheLastStep);
  if (sinceTheLastStep > millisecondsThatAreLate || ofTheDay > millisecondsThatAreLate) {
    lateSteps += 1;
    say({ late: "step", milliseconds: Math.round(sinceTheLastStep), ofTheDay });
  }
  const startOfTheWrite = process.hrtime.bigint();
  writeSync(file, "x");
  fsyncSync(file);
  const ofTheWrite = millisecondsSince(startOfTheWrite);
  longestWrite = Math.max(longestWrite, ofTheWrite);
  if (ofTheWrite > millisecondsThatAreLate) {
    lateWrites += 1;
    say({ late: "write", milliseconds: Math.round(ofTheWrite) });
  }
  lastStep = process.hrtime.bigint();
  lastTimeOfTheDay = Date.now();
}, millisecondsOfAStep);

process.on("SIGTERM", () => {
  say({
    steps,
    lateSteps,
    lateWrites,
    longestStep: Math.round(longestStep),
    longestWrite: Math.round(longestWrite),
  });
  process.exit(0);
});
