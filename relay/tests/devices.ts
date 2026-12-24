import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { count } from "code-checks/values/sets";
import { inTwoBytes, joined, withItsLength } from "hanji-relay/bytes";
import { numberOfTwoBytes } from "hanji-relay/kinds-of-numbers";
import { digestFor, textFor } from "hanji-relay/texts";
import * as z from "zod";

export const momentInSeconds = kindOf(["momentInSeconds"], count);

export type MomentInSeconds = Kind<typeof momentInSeconds>;

const SECONDS_AT_2096_10_02 = 4_000_000_000;

export const START = SECONDS_AT_2096_10_02;
export const DAY = 86_400;

const CURVE = { name: "ECDSA", namedCurve: "P-256" } as const;
const NO_GROUP = "00".repeat(32);

const writtenKeySchema = z.object({
  kty: z.literal("EC"),
  crv: z.literal("P-256"),
  x: z.string(),
  y: z.string(),
  d: z.string(),
});

type WrittenKey = z.infer<typeof writtenKeySchema>;

export type GroupKind = "personal" | "organisation";
export type KeysOfADevice = Record<"device" | "approval", WrittenKey>;

async function oneDrawnKey() {
  const pair = await crypto.subtle.generateKey(CURVE, true, ["sign", "verify"]);
  if (!("privateKey" in pair)) throw new Error("no pair of keys");
  return writtenKeySchema.parse(
    await crypto.subtle.exportKey("jwk", pair.privateKey),
  );
}

export async function drawnKeys() {
  return {
    device: await oneDrawnKey(),
    approval: await oneDrawnKey(),
  } satisfies KeysOfADevice;
}

function inBase64Url(text: string) {
  return Uint8Array.fromBase64(text, { alphabet: "base64url" });
}

function publicPartOf({ x, y }: WrittenKey) {
  return joined([new Uint8Array([4]), inBase64Url(x), inBase64Url(y)]);
}

function privatePartOf(written: WrittenKey) {
  return crypto.subtle.importKey("jwk", written, CURVE, false, ["sign"]);
}

export async function deviceWith(written: KeysOfADevice, name: string) {
  const keys = joined([
    publicPartOf(written.device),
    publicPartOf(written.approval),
    new Uint8Array(32).fill(7),
  ]);
  return {
    name,
    keys,
    card: joined([keys, withItsLength(new TextEncoder().encode(name))]),
    identity: await digestFor("identity of a device", keys),
    deviceKey: await privatePartOf(written.device),
    approvalKey: await privatePartOf(written.approval),
  };
}

export type Device = Awaited<ReturnType<typeof deviceWith>>;

export async function newDevice(name: string) {
  return await deviceWith(await drawnKeys(), name);
}

export async function signatureOver(
  key: CryptoKey,
  text: Uint8Array<ArrayBuffer>,
) {
  return new Uint8Array(
    await crypto.subtle.sign({ name: "ECDSA", hash: "SHA-256" }, key, text),
  );
}

function inEightBytes(moment: MomentInSeconds) {
  const bytes = new Uint8Array(8);
  new DataView(bytes.buffer).setBigUint64(0, BigInt(plain(moment)));
  return bytes;
}

export type Mark = 0 | 1;

type Draft = {
  kind: 1 | 2 | 4 | 5 | 99;
  mark: Mark;
  group: string;
  at: MomentInSeconds;
  content: Uint8Array;
};

export async function signedBy(signer: Device, draft: Draft) {
  const unsigned = joined([
    new Uint8Array([draft.kind, draft.mark]),
    Uint8Array.fromHex(draft.group),
    Uint8Array.fromHex(signer.identity),
    inEightBytes(draft.at),
    new Uint8Array(16),
    draft.content,
  ]);
  const signature = await signatureOver(
    signer.approvalKey,
    textFor("statement", unsigned),
  );
  return {
    bytes: joined([unsigned, signature]),
    identity: await digestFor("statement", unsigned),
  };
}

export type Signed = Awaited<ReturnType<typeof signedBy>>;

export async function foundingBy(founder: Device, groupKind: GroupKind) {
  const name = groupKind === "personal" ? "" : "플랜드";
  return await signedBy(founder, {
    kind: 1,
    mark: 0,
    group: NO_GROUP,
    at: momentInSeconds.of(START),
    content: joined([
      new Uint8Array([groupKind === "personal" ? 1 : 2]),
      withItsLength(new TextEncoder().encode(name)),
      founder.card,
    ]),
  });
}

export type Act = Pick<Draft, "group" | "at">;

export async function approvalBy(signer: Device, device: Device, act: Act) {
  return await signedBy(signer, {
    kind: 2,
    mark: 1,
    group: act.group,
    at: act.at,
    content: joined([new Uint8Array([0]), device.card]),
  });
}

export async function renewalBy(signer: Device, device: Device, act: Act) {
  return await signedBy(signer, {
    kind: 4,
    mark: 1,
    group: act.group,
    at: act.at,
    content: joined([new Uint8Array([1]), Uint8Array.fromHex(device.identity)]),
  });
}

export async function removalBy(signer: Device, device: Device, act: Act) {
  return await signedBy(signer, {
    kind: 5,
    mark: 0,
    group: act.group,
    at: act.at,
    content: joined([
      Uint8Array.fromHex(device.identity),
      inTwoBytes(numberOfTwoBytes.of(0)),
    ]),
  });
}

export function setOf(statements: readonly Pick<Signed, "bytes">[]) {
  return joined(statements.map(({ bytes }) => withItsLength(bytes)));
}
