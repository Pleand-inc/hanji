import { type Reader, Unreadable } from "hanji-relay/bytes";
import { lengthInBytes } from "hanji-relay/kinds-of-numbers";
import { digestFor } from "hanji-relay/texts";

export const BYTES_OF_THE_KEYS = lengthInBytes.of(162);
export const BYTES_OF_A_SIGNATURE = 64;

const BYTES_OF_A_SIGNING_KEY = 65;
const FIRST_BYTE_OF_A_WHOLE_POINT = 4;

async function signingKeyOf(bytes: Uint8Array) {
  if (bytes[0] !== FIRST_BYTE_OF_A_WHOLE_POINT)
    throw new Unreadable("holds no public key");
  try {
    return await crypto.subtle.importKey(
      "raw",
      bytes,
      { name: "ECDSA", namedCurve: "P-256" },
      false,
      ["verify"],
    );
  } catch (cause) {
    throw new Unreadable("holds no public key", { cause });
  }
}

export async function keysAtTheStart(reader: Reader) {
  const bytes = reader.take(BYTES_OF_THE_KEYS);
  const device = bytes.slice(0, BYTES_OF_A_SIGNING_KEY);
  const approval = bytes.slice(
    BYTES_OF_A_SIGNING_KEY,
    2 * BYTES_OF_A_SIGNING_KEY,
  );
  if (device.toHex() === approval.toHex())
    throw new Unreadable("the device key and the approval key are one key");
  return {
    identity: await digestFor("identity of a device", bytes),
    device: await signingKeyOf(device),
    approval: await signingKeyOf(approval),
  };
}

export type Keys = Awaited<ReturnType<typeof keysAtTheStart>>;

export type Signed = { text: Uint8Array; signature: Uint8Array };

export function isSignedBy(key: CryptoKey, { text, signature }: Signed) {
  return crypto.subtle.verify(
    { name: "ECDSA", hash: "SHA-256" },
    key,
    signature,
    text,
  );
}
