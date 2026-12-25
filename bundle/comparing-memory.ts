import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { count } from "code-checks/values/sets";
import { type Milliseconds, milliseconds } from "code-checks/values/time";
import type { Command, Start } from "hanji-bundle/command";
import {
  COMPARED_PROGRAMS,
  COMPARISONS,
  type ComparedProgram,
  type Comparison,
  type Side,
} from "hanji-bundle/compared-programs";

const PROCESS = /^\s*(\d+) (.+)$/gm;

const FOOTPRINT = /Footprint: (\d+) B \(/;

const BYTES_OF_A_MEGABYTE = 1_048_576;

const MOMENTS_OF_THE_READINGS = [
  milliseconds.of(0),
  milliseconds.of(10_000),
  milliseconds.of(20_000),
];

const bytes = kindOf(["bytes"], count);

type Bytes = Kind<typeof bytes>;

type Process = { program: ComparedProgram; id: string };

type Footprint = { program: ComparedProgram; largest: Bytes };

export type WaitUntil = (sinceTheStart: Milliseconds) => Promise<void>;

export const COMMAND_THAT_LISTS_THE_PROCESSES = {
  program: "/bin/ps",
  words: ["-xco", "pid=,comm="],
} satisfies Command;

export function commandThatReadsTheFootprintOf(id: string) {
  return {
    program: "/usr/bin/footprint",
    words: ["--format", "bytes", "--pid", id],
  } satisfies Command;
}

export function processesNamedIn(listing: string) {
  return Array.from(listing.matchAll(PROCESS), ([, id = "", name = ""]) => ({
    id,
    name,
  }));
}

function processesOfTheStateIn(listing: string) {
  const running = processesNamedIn(listing);
  return COMPARED_PROGRAMS.flatMap((program) => {
    const found = running.filter(({ name }) => name === program.process);
    if (found.length !== program.count) {
      throw new Error(
        `the state of the comparison in README.md has ${program.count} of the processes of ${program.name}, and ${found.length} run`,
      );
    }
    return found.map(({ id }) => ({ program: program.name, id }));
  });
}

function footprintOf({ program, id }: Process, start: Start) {
  const unread = `the footprint of ${program} cannot be read` as const;
  try {
    const [, read] =
      FOOTPRINT.exec(start(commandThatReadsTheFootprintOf(id))) ?? [];
    if (read !== undefined) {
      return bytes.of(Number(read));
    }
  } catch (error) {
    throw new Error(unread, { cause: error });
  }
  throw new Error(unread);
}

function largerOf(one: Bytes, other: Bytes) {
  return plain(one) < plain(other) ? other : one;
}

async function largestFootprintsOf(
  processes: Process[],
  start: Start,
  waitUntil: WaitUntil,
) {
  let read = processes.map((process) => ({ process, largest: bytes.of(0) }));
  for (const moment of MOMENTS_OF_THE_READINGS) {
    await waitUntil(moment);
    read = read.map(({ process, largest }) => ({
      process,
      largest: largerOf(largest, footprintOf(process, start)),
    }));
  }
  return read.map(({ process, largest }) => ({
    program: process.program,
    largest,
  }));
}

const figures = new Intl.NumberFormat("en-US", {
  maximumFractionDigits: 1,
  useGrouping: false,
});

function inMegabytes(size: Bytes) {
  return `${figures.format(plain(size) / BYTES_OF_A_MEGABYTE)} MB` as const;
}

function sumOf({ programs }: Side, footprints: Footprint[]) {
  return bytes.sum(
    footprints
      .filter(({ program }) => programs.includes(program))
      .map(({ largest }) => largest),
  );
}

function relationOf(one: Bytes, other: Bytes) {
  if (plain(one) < plain(other)) {
    return "less than";
  }
  return plain(one) === plain(other) ? "as much as" : "more than";
}

function resultOf({ ours, replaced }: Comparison, footprints: Footprint[]) {
  const sum = sumOf(ours, footprints);
  const other = sumOf(replaced, footprints);
  const relation = relationOf(sum, other);
  return {
    holds: relation === "less than",
    line: `${ours.name} takes ${relation} ${replaced.name}: ${inMegabytes(sum)} beside ${inMegabytes(other)}` satisfies string,
  };
}

async function compareTheMemory(start: Start, waitUntil: WaitUntil) {
  const processes = processesOfTheStateIn(
    start(COMMAND_THAT_LISTS_THE_PROCESSES),
  );
  const footprints = await largestFootprintsOf(processes, start, waitUntil);
  const results = COMPARISONS.map((comparison) =>
    resultOf(comparison, footprints),
  );
  return {
    status: results.every(({ holds }) => holds) ? 0 : 1,
    lines: [
      ...footprints.map(
        ({ program, largest }) => `${program} ${inMegabytes(largest)}` as const,
      ),
      ...results.map(({ line }) => line),
    ],
  } as const;
}

export async function outcomeOfTheComparison(
  start: Start,
  waitUntil: WaitUntil,
) {
  try {
    return await compareTheMemory(start, waitUntil);
  } catch (error) {
    return {
      status: 2,
      lines: [error instanceof Error ? error.message : String(error)],
    } as const;
  }
}
