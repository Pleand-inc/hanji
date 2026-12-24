import { joined } from "hanji-relay/bytes";

export type Purpose =
  | "identity of a device"
  | "statement"
  | "challenge of the relay";

const encoder = new TextEncoder();

export function textFor(purpose: Purpose, content: Uint8Array) {
  return joined([encoder.encode(`hanji 1 ${purpose}\0`), content]);
}

export async function digestFor(purpose: Purpose, content: Uint8Array) {
  const digest = await crypto.subtle.digest(
    "SHA-256",
    textFor(purpose, content),
  );
  return new Uint8Array(digest).toHex();
}
