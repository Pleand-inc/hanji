import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { plain } from "code-checks/values/kind";
import { type Command, outputOf } from "hanji-bundle/command";
import {
  COMPARED_PROGRAMS,
  type ComparedProgram,
} from "hanji-bundle/compared-programs";
import {
  COMMAND_THAT_LISTS_THE_PROCESSES,
  commandThatReadsTheFootprintOf,
  outcomeOfTheComparison,
  processesNamedIn,
  type WaitUntil,
} from "hanji-bundle/comparing-memory";

const PROCESSES_OF_THE_STATE = [
  { id: "11", name: "hanji", megabytes: 60 },
  { id: "12", name: "hanji-app", megabytes: 9 },
  { id: "13", name: "hanji-holder", megabytes: 6 },
  { id: "14", name: "ghostty", megabytes: 120 },
  { id: "15", name: "herdr", megabytes: 50 },
  { id: "16", name: "herdr", megabytes: 25 },
];

class ComputerInTheState {
  readonly started = new Array<Command>();
  readonly momentsOfTheReadings = new Array<unknown>();
  readonly megabytes = new Map<string, unknown>(
    PROCESSES_OF_THE_STATE.map(({ id, megabytes }) => [id, megabytes]),
  );
  processes = PROCESSES_OF_THE_STATE.map(({ id, name }) => ({ id, name }));
  atTheMoment = (_moment: unknown) => {};

  readonly start = (command: Command) => {
    this.started.push(command);
    if (command.program === COMMAND_THAT_LISTS_THE_PROCESSES.program) {
      return this.processes
        .map(({ id, name }) => ` ${id} ${name}\n` as const)
        .join("");
    }
    const id = command.words.at(-1) ?? "";
    const footprint = this.megabytes.get(id);
    if (footprint === undefined) {
      throw new Error("footprint ended with 1");
    }
    return `a program [${id}]: 64-bit    Footprint: ${Number(footprint) * 1024 * 1024} B (16384 bytes per page)\n` as const;
  };

  readonly waitUntil = (async (sinceTheStart) => {
    const moment = plain(sinceTheStart);
    this.momentsOfTheReadings.push(moment);
    this.atTheMoment(moment);
  }) satisfies WaitUntil;

  readonly compare = () => outcomeOfTheComparison(this.start, this.waitUntil);
}

const VALUES_OF_THE_STATE = [
  "hanji 60 MB",
  "hanji-app 9 MB",
  "hanji-holder 6 MB",
  "Ghostty 120 MB",
  "herdr 50 MB",
  "herdr 25 MB",
];

test("both comparisons hold", async () => {
  assert.deepEqual(await new ComputerInTheState().compare(), {
    status: 0,
    lines: [
      ...VALUES_OF_THE_STATE,
      "hanji takes less than Ghostty and herdr together: 75 MB beside 195 MB",
      "hanji without its window takes less than herdr: 15 MB beside 75 MB",
    ],
  });
});

for (const { process, megabytes, line } of [
  {
    process: "13",
    megabytes: 80,
    line: "hanji without its window takes more than herdr: 89 MB beside 75 MB",
  },
  {
    process: "13",
    megabytes: 66,
    line: "hanji without its window takes as much as herdr: 75 MB beside 75 MB",
  },
  {
    process: "11",
    megabytes: 200,
    line: "hanji takes more than Ghostty and herdr together: 215 MB beside 195 MB",
  },
]) {
  test(`one comparison does not hold: ${line}`, async () => {
    const computer = new ComputerInTheState();
    computer.megabytes.set(process, megabytes);
    const { status, lines } = await computer.compare();
    assert.equal(status, 1);
    assert.ok(lines.includes(line), lines.join("\n"));
  });
}

test("the largest of three readings counts, 10 seconds apart", async () => {
  const computer = new ComputerInTheState();
  const readings = [50, 58, 52];
  computer.atTheMoment = () => {
    computer.megabytes.set("11", readings.shift());
  };
  const { lines } = await computer.compare();
  assert.equal(lines[0], "hanji 58 MB");
  assert.deepEqual(computer.momentsOfTheReadings, [0, 10_000, 20_000]);
  assert.deepEqual(readings, []);
});

test("a footprint that is no whole number of megabytes is told with one decimal", async () => {
  const computer = new ComputerInTheState();
  computer.megabytes.set("12", 8.75);
  const { lines } = await computer.compare();
  assert.equal(lines[1], "hanji-app 8.8 MB");
});

for (const { name, process } of COMPARED_PROGRAMS) {
  test(`${name} is named when none of its processes runs`, async () => {
    const computer = new ComputerInTheState();
    computer.processes = computer.processes.filter(
      (running) => running.name !== process,
    );
    assert.deepEqual(await computer.compare(), refusalThatCounts(name, 0));
  });

  test(`${name} is named when one more of its processes runs`, async () => {
    const computer = new ComputerInTheState();
    computer.processes.push({ id: "17", name: process });
    const { count } = programNamed(name);
    assert.deepEqual(
      await computer.compare(),
      refusalThatCounts(name, count + 1),
    );
  });
}

function programNamed(name: ComparedProgram) {
  const program = COMPARED_PROGRAMS.find((compared) => compared.name === name);
  assert.ok(program !== undefined);
  return program;
}

function refusalThatCounts(name: ComparedProgram, running: unknown) {
  return {
    status: 2,
    lines: [
      `the state of the comparison in README.md has ${programNamed(name).count} of the processes of ${name}, and ${String(running)} run`,
    ],
  };
}

test("a program whose footprint cannot be read is named", async () => {
  const computer = new ComputerInTheState();
  computer.megabytes.delete("12");
  assert.deepEqual(await computer.compare(), {
    status: 2,
    lines: ["the footprint of hanji-app cannot be read"],
  });
});

test("a program of which footprint tells no value is named", async () => {
  const computer = new ComputerInTheState();
  computer.megabytes.set("12", "none");
  assert.deepEqual(await computer.compare(), {
    status: 2,
    lines: ["the footprint of hanji-app cannot be read"],
  });
});

test("the command starts what lists the processes and what reads a footprint, and nothing else", async () => {
  const computer = new ComputerInTheState();
  await computer.compare();
  const readings = PROCESSES_OF_THE_STATE.map(({ id }) =>
    commandThatReadsTheFootprintOf(id),
  );
  assert.deepEqual(computer.started, [
    COMMAND_THAT_LISTS_THE_PROCESSES,
    ...readings,
    ...readings,
    ...readings,
  ]);
  assert.deepEqual(
    [...new Set(computer.started.map(({ program }) => program))],
    ["/bin/ps", "/usr/bin/footprint"],
  );
});

test("the processes of this computer are listed with the names of their programs alone", () => {
  const running = processesNamedIn(outputOf(COMMAND_THAT_LISTS_THE_PROCESSES));
  const own = running.find(({ id }) => id === String(process.pid));
  assert.equal(own?.name, "node");
});

test("the guide gives the number of the processes of each program", () => {
  const guide = readFileSync(
    join(import.meta.dirname, "..", "README.md"),
    "utf8",
  );
  for (const { name, count } of COMPARED_PROGRAMS) {
    assert.ok(guide.includes(`| ${name} | ${count} |`), name);
  }
});
