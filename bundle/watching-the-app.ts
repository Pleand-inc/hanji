import { type Dirent, lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { performance } from "node:perf_hooks";
import { parentPort, workerData } from "node:worker_threads";

import { STOPPED } from "hanji-bundle/watch";
import * as z from "zod";

const { app, isStopped, ended } = z
  .object({
    app: z.string(),
    isStopped: z.instanceof(Int32Array),
    ended: z.instanceof(Int32Array),
  })
  .parse(workerData);

function entriesOrNone(folder: string) {
  try {
    return readdirSync(folder, { withFileTypes: true });
  } catch {
    return new Array<Dirent>();
  }
}

function nodeOf(place: string) {
  return lstatSync(place, {
    bigint: true,
    throwIfNoEntry: false,
  })?.ino.toString();
}

function filesIn(folder: string, name: string) {
  const files = new Array<[string, string]>();
  for (const entry of entriesOrNone(join(folder, name))) {
    const path = join(name, entry.name);
    if (entry.isDirectory()) {
      files.push(...filesIn(folder, path));
      continue;
    }
    const node = nodeOf(join(folder, path));
    if (node !== undefined) {
      files.push([path, node]);
    }
  }
  return files;
}

function listed() {
  const begun = performance.now();
  const files = Object.fromEntries(filesIn(app, "."));
  return { files, span: { begun, ended: performance.now() } };
}

function listAgainAndAgain() {
  const listings = [];
  let text = "";
  do {
    const { files, span } = listed();
    const textOfThis = JSON.stringify(files);
    const alike = textOfThis === text ? listings.at(-1) : undefined;
    if (alike === undefined) {
      listings.push({ files, first: span, last: span, alike: 1 });
      text = textOfThis;
    } else {
      alike.last = span;
      alike.alike += 1;
    }
    Atomics.add(ended, 0, 1);
  } while (Atomics.load(isStopped, 0) !== STOPPED);
  return listings;
}

parentPort?.postMessage(listAgainAndAgain());
