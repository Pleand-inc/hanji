import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { count } from "code-checks/values/sets";
import {
  deviceWith,
  drawnKeys,
  foundingBy,
  type KeysOfADevice,
} from "hanji-relay/tests/devices";

export const countOfFounders = kindOf(["countOfFounders"], count);

type CountOfFounders = Kind<typeof countOfFounders>;

export type WrittenFounder = KeysOfADevice;

export async function drawnFounders(length: CountOfFounders) {
  return await Promise.all(Array.from({ length: plain(length) }, drawnKeys));
}

export async function founderFrom(written: WrittenFounder) {
  return await deviceWith(written, "집 맥북");
}

export async function listOf(founders: readonly WrittenFounder[]) {
  const listed = founders.map(async (written) => {
    const founder = await founderFrom(written);
    const personal = await foundingBy(founder, "personal");
    const organisation = await foundingBy(founder, "organisation");
    return [personal.identity, organisation.identity];
  });
  return (await Promise.all(listed)).flat();
}
