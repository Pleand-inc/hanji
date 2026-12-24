import { env } from "cloudflare:workers";
import { plain } from "code-checks/values/kind";
import { inTwoBytes, joined } from "hanji-relay/bytes";
import type { KindOfAConnection } from "hanji-relay/doors";
import { numberOfTwoBytes } from "hanji-relay/kinds-of-numbers";
import { textOfAChallenge } from "hanji-relay/proof";
import { HEADER_OF_A_REFUSAL } from "hanji-relay/refusals";
import {
  approvalBy,
  DAY,
  type Device,
  foundingBy,
  type GroupKind,
  type MomentInSeconds,
  momentInSeconds,
  newDevice,
  setOf,
  type Signed,
  signatureOver,
  START,
} from "hanji-relay/tests/devices";
import { founderFrom } from "hanji-relay/tests/founders";
import worker from "hanji-relay/worker";
import { onTestFinished, vi } from "vitest";

export const KIND = {
  toAMember: 1,
  fromAMember: 2,
  notConnected: 3,
  statements: 4,
  ping: 5,
  challenge: 6,
  answer: 7,
  proven: 8,
  openARoom: 9,
  roomOpened: 10,
} as const;

type KindOfAFrame = (typeof KIND)[keyof typeof KIND];

export const NOW = START + DAY;

let countOfFounders = 0;
let countOfAddresses = 0;

export function setTheClock(moment: MomentInSeconds) {
  vi.setSystemTime(plain(moment) * 1_000);
}

export function startTheClock() {
  vi.useFakeTimers({ toFake: ["Date"], now: NOW * 1_000 });
  onTestFinished(() => {
    vi.useRealTimers();
  });
}

export function newAddress() {
  countOfAddresses += 1;
  return `address ${countOfAddresses}` as const;
}

export async function listedGroup(groupKind: GroupKind) {
  startTheClock();
  const written = env.FOUNDERS.at(countOfFounders);
  countOfFounders += 1;
  if (written === undefined) throw new Error("no founder is left");
  const founder = await founderFrom(written);
  const founding = await foundingBy(founder, groupKind);
  return { group: founding.identity, founder, statements: [founding] };
}

export type World = Awaited<ReturnType<typeof listedGroup>>;

export async function approvedIn(world: World, name: string) {
  const device = await newDevice(name);
  world.statements.push(
    await approvalBy(world.founder, device, {
      group: world.group,
      at: momentInSeconds.of(START + world.statements.length),
    }),
  );
  return device;
}

export class Client {
  readonly ended: Promise<Pick<CloseEvent, "code" | "reason">>;
  readonly #socket: WebSocket;
  readonly #arrived = new Array<string | Uint8Array>();
  #wake = () => {};

  constructor(socket: WebSocket) {
    this.#socket = socket;
    socket.binaryType = "arraybuffer";
    this.ended = new Promise((resolve) => {
      socket.addEventListener("close", ({ code, reason }) => {
        resolve({ code, reason });
      });
    });
    socket.addEventListener("message", ({ data }) => {
      this.#arrived.push(
        data instanceof ArrayBuffer ? new Uint8Array(data) : String(data),
      );
      this.#wake();
    });
    socket.accept();
  }

  get countOfArrived() {
    return this.#arrived.length;
  }

  async next() {
    for (;;) {
      const message = this.#arrived.shift();
      if (message !== undefined) return message;
      await new Promise<void>((resolve) => {
        this.#wake = resolve;
      });
    }
  }

  async nextFrame() {
    const message = await this.next();
    if (typeof message === "string") throw new Error(`a text: ${message}`);
    return { kind: message[1], content: message.slice(2) };
  }

  async everyStatement() {
    const packs = new Array<Uint8Array>();
    for (;;) {
      const { kind, content } = await this.nextFrame();
      if (kind !== KIND.statements) throw new Error(`a frame of ${kind}`);
      if (content.length === 0) return joined(packs);
      packs.push(content);
    }
  }

  sendAsItIs(message: string | Uint8Array) {
    this.#socket.send(message);
  }

  send(kind: KindOfAFrame, ...parts: Uint8Array[]) {
    this.#socket.send(
      joined([inTwoBytes(numberOfTwoBytes.of(kind)), ...parts]),
    );
  }

  sendTo(receiver: Pick<Device, "identity">, text: string) {
    this.send(
      KIND.toAMember,
      Uint8Array.fromHex(receiver.identity),
      new TextEncoder().encode(text),
    );
  }

  bring(statements: readonly Signed[]) {
    if (statements.length > 0) this.send(KIND.statements, setOf(statements));
    this.send(KIND.statements);
  }

  leave() {
    this.#socket.close(1000);
  }
}

export function askAt(path: string, headers: Record<string, string>) {
  return worker.fetch(
    new Request(`https://relay.example${path}`, {
      headers: { upgrade: "websocket", ...headers },
    }),
    env,
  );
}

export type Caller = {
  group: string;
  device: Pick<Device, "identity">;
  kind?: KindOfAConnection;
  address?: string;
};

function headersOf({ group, device, kind, address }: Caller) {
  return {
    "hanji-group": group,
    "hanji-device": device.identity,
    "hanji-connection": kind ?? "viewer",
    "cf-connecting-ip": address ?? newAddress(),
  };
}

export async function askForAGroup(caller: Caller) {
  return await askAt("/group", headersOf(caller));
}

export async function askTheObject(caller: Caller) {
  return await env.GROUPS.getByName(caller.group).fetch(
    new Request("https://relay.example/group", {
      headers: { upgrade: "websocket", ...headersOf(caller) },
    }),
  );
}

export function clientOf(response: Response) {
  if (response.webSocket === null)
    throw new Error(`refused: ${refusalOf(response)}`);
  return new Client(response.webSocket);
}

export function refusalOf(response: Response) {
  return response.headers.get(HEADER_OF_A_REFUSAL);
}

interface Prover extends Caller {
  device: Device;
}

export async function answerOf(
  { group, device, kind }: Prover,
  challenge: Uint8Array,
) {
  const text = textOfAChallenge({
    challenge: challenge.toHex(),
    group,
    device: device.identity,
    kind: kind ?? "viewer",
  });
  return joined([device.keys, await signatureOver(device.deviceKey, text)]);
}

export async function prove(client: Client, prover: Prover) {
  const { content } = await client.nextFrame();
  client.send(KIND.answer, await answerOf(prover, content));
}

export async function connectBringing(
  prover: Prover,
  statements: readonly Signed[],
) {
  const client = clientOf(await askForAGroup(prover));
  await prove(client, prover);
  const { content } = await client.nextFrame();
  client.bring(statements);
  if (content[0] === 0) await client.nextFrame();
  const given = await client.everyStatement();
  return { client, given };
}

export async function connect(
  { group, statements }: World,
  device: Device,
  kind: KindOfAConnection,
) {
  const { client } = await connectBringing({ group, device, kind }, statements);
  await afterWhatWasSent(client);
  return client;
}

export async function afterWhatWasSent(client: Client) {
  const mark = crypto.getRandomValues(new Uint8Array(8));
  client.send(KIND.ping, mark);
  const { kind, content } = await client.nextFrame();
  if (kind !== KIND.ping || content.toHex() !== mark.toHex())
    throw new Error(`a frame of ${kind} came before the answer to the ping`);
}

export type Entry = { digits: string; ticket?: string; address?: string };

export async function askForARoom({ digits, ticket, address }: Entry) {
  return await askAt("/room", {
    "hanji-room": digits,
    "cf-connecting-ip": address ?? newAddress(),
    ...(ticket === undefined ? {} : { "hanji-ticket": ticket }),
  });
}

export async function openedRoom(client: Client) {
  client.send(KIND.openARoom);
  const { content } = await client.nextFrame();
  return {
    digits: new TextDecoder().decode(content.slice(0, 4)),
    ticket: content.slice(4).toHex(),
  };
}
