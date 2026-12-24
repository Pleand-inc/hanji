import { joined, Reader, Unreadable } from "hanji-relay/bytes";
import type { AskedConnection } from "hanji-relay/connection";
import type { KindOfAConnection } from "hanji-relay/doors";
import {
  BYTES_OF_A_SIGNATURE,
  isSignedBy,
  keysAtTheStart,
} from "hanji-relay/keys";
import { lengthInBytes } from "hanji-relay/kinds-of-numbers";
import { textFor } from "hanji-relay/texts";

const BYTE_OF_A_KIND = {
  holder: 1,
  viewer: 2,
} as const satisfies Record<KindOfAConnection, 1 | 2>;

export type Challenged = Pick<
  AskedConnection,
  "challenge" | "group" | "device" | "kind"
>;

export function textOfAChallenge(challenged: Challenged) {
  return textFor(
    "challenge of the relay",
    joined([
      Uint8Array.fromHex(challenged.challenge),
      Uint8Array.fromHex(challenged.group),
      Uint8Array.fromHex(challenged.device),
      new Uint8Array([BYTE_OF_A_KIND[challenged.kind]]),
    ]),
  );
}

async function answerIn(content: Uint8Array) {
  const reader = new Reader(content);
  try {
    const keys = await keysAtTheStart(reader);
    const signature = reader.take(lengthInBytes.of(BYTES_OF_A_SIGNATURE));
    reader.end();
    return { keys, signature };
  } catch (error) {
    if (error instanceof Unreadable) return undefined;
    throw error;
  }
}

export async function holdsTheDeviceKey(
  challenged: Challenged,
  content: Uint8Array,
) {
  const answer = await answerIn(content);
  return (
    answer !== undefined &&
    answer.keys.identity === challenged.device &&
    (await isSignedBy(answer.keys.device, {
      text: textOfAChallenge(challenged),
      signature: answer.signature,
    }))
  );
}
