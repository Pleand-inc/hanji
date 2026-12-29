import { once } from "node:events";
import { join } from "node:path";
import { Worker } from "node:worker_threads";

import { listOfListings } from "hanji-bundle/listings";
import * as z from "zod";

export const STOPPED = 1;

const FILE_OF_THE_WATCH = join(import.meta.dirname, "watching-the-app.ts");

const oneMessage = z.tuple([z.unknown()]);

async function messageOf(worker: Worker) {
  const [message] = oneMessage.parse(await once(worker, "message"));
  return message;
}

export async function watch(app: string) {
  const isStopped = new Int32Array(new SharedArrayBuffer(4));
  const worker = new Worker(FILE_OF_THE_WATCH, {
    workerData: { app, isStopped },
  });
  await messageOf(worker);
  return async () => {
    Atomics.store(isStopped, 0, STOPPED);
    return listOfListings.parse(await messageOf(worker));
  };
}
