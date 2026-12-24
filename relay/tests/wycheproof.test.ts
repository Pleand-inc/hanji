import { env } from "cloudflare:workers";
import { joined, Reader } from "hanji-relay/bytes";
import { isSignedBy, keysAtTheStart } from "hanji-relay/keys";
import { newDevice } from "hanji-relay/tests/devices";
import { expect, it } from "vitest";

const cases = env.CASES_OF_SIGNATURES.trimEnd()
  .split("\n")
  .map((line) => {
    const [key, text, signature, holds] = line.split(" ");
    return {
      key: Uint8Array.fromHex(key),
      text: Uint8Array.fromHex(text),
      signature: Uint8Array.fromHex(signature),
      holds: holds === "yes",
    };
  });

it("a signature holds in the public cases that say so and in no other", async () => {
  const device = await newDevice("집 맥북");
  const found = await Promise.all(
    cases.map(async ({ key, text, signature }) => {
      const keys = joined([key, device.keys.slice(key.length)]);
      const read = await keysAtTheStart(new Reader(keys));
      return await isSignedBy(read.device, { text, signature });
    }),
  );
  expect(found).toHaveLength(218);
  expect(found.filter(Boolean)).toHaveLength(147);
  expect(found).toEqual(cases.map(({ holds }) => holds));
});
