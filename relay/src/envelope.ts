import { inTwoBytes, joined, Reader, Unreadable } from "hanji-relay/bytes";
import { lengthInBytes, numberOfTwoBytes } from "hanji-relay/kinds-of-numbers";

export const MOST_BYTES_OF_AN_ENVELOPE = 65_599;

const KINDS = {
  "to a member": 1,
  "from a member": 2,
  "not connected": 3,
  statements: 4,
  ping: 5,
  challenge: 6,
  answer: 7,
  proven: 8,
  "open a room": 9,
  "room opened": 10,
} as const;

const NOTHING = new Uint8Array();

function envelopeOf(kind: keyof typeof KINDS, ...parts: Uint8Array[]) {
  return joined([inTwoBytes(numberOfTwoBytes.of(KINDS[kind])), ...parts]);
}

export function fromAMember(sender: string, content: Uint8Array) {
  return envelopeOf("from a member", Uint8Array.fromHex(sender), content);
}

export function notConnected(device: string) {
  return envelopeOf("not connected", Uint8Array.fromHex(device));
}

export const MOST_BYTES_OF_STATEMENTS = lengthInBytes.of(
  MOST_BYTES_OF_AN_ENVELOPE - 2,
);

export function carryingStatements(content: Uint8Array) {
  return envelopeOf("statements", content);
}

export const EVERY_STATEMENT_WAS_GIVEN = carryingStatements(NOTHING);

export function answerToAPing(content: Uint8Array) {
  return envelopeOf("ping", content);
}

export function challengeOf(numbers: Uint8Array) {
  return envelopeOf("challenge", numbers);
}

export const TAKEN = envelopeOf("proven", new Uint8Array([1]));
export const BRING_THE_STATEMENTS = envelopeOf("proven", new Uint8Array([0]));

export type OpenedRoom = { digits: string; ticket: string };

export function roomOpened({ digits, ticket }: OpenedRoom) {
  return envelopeOf(
    "room opened",
    new TextEncoder().encode(digits),
    Uint8Array.fromHex(ticket),
  );
}

export const NO_ROOM_IS_FREE = envelopeOf("room opened");

function partsOf(reader: Reader) {
  const kind = reader.twoBytes();
  switch (kind) {
    case KINDS["to a member"]:
      return {
        kind: "to a member",
        receiver: reader.identity(),
        content: reader.rest(),
      } as const;
    case KINDS.statements:
      return { kind: "statements", content: reader.rest() } as const;
    case KINDS.ping:
      return { kind: "ping", content: reader.rest() } as const;
    case KINDS.answer:
      return { kind: "answer", content: reader.rest() } as const;
    case KINDS["open a room"]:
      reader.end();
      return { kind: "open a room" } as const;
    default:
      throw new Unreadable(`${kind} is no kind that a device sends`);
  }
}

export type FromADevice = ReturnType<typeof partsOf>;

export function envelopeFromADevice(bytes: Uint8Array) {
  try {
    return partsOf(new Reader(bytes));
  } catch (error) {
    if (error instanceof Unreadable) return undefined;
    throw error;
  }
}
