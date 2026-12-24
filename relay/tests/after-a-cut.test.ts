import { runInDurableObject } from "cloudflare:test";
import { env } from "cloudflare:workers";
import type { KindOfAConnection } from "hanji-relay/doors";
import type { Device } from "hanji-relay/tests/devices";
import {
  afterWhatWasSent,
  approvedIn,
  askForAGroup,
  type Client,
  clientOf,
  connect,
  listedGroup,
  newAddress,
  prove,
  refusalOf,
  type World,
} from "hanji-relay/tests/world";
import { expect, it } from "vitest";

const SECOND = 1_000;
const MINUTE = 60 * SECOND;
const DEVICES_OF_A_FULL_GROUP = 64;
const CONNECTIONS_OF_A_FULL_GROUP = 2 * DEVICES_OF_A_FULL_GROUP;

type Place = { device: Device; kind: KindOfAConnection; address: string };

async function connectAgain({ group }: World, place: Place) {
  const caller = { group, ...place };
  for (let longest = SECOND; ; longest = Math.min(2 * longest, MINUTE)) {
    await scheduler.wait((longest * (1 + Math.random())) / 2);
    const response = await askForAGroup(caller);
    if (response.status !== 101) {
      expect(refusalOf(response)).toBe("too many attempts");
      continue;
    }
    const client = clientOf(response);
    await prove(client, caller);
    expect((await client.nextFrame()).content).toEqual(new Uint8Array([1]));
    await client.everyStatement();
    await afterWhatWasSent(client);
    return client;
  }
}

function socketsOf(group: string) {
  return runInDurableObject(
    env.GROUPS.getByName(group),
    (_, ctx) =>
      ctx
        .getWebSockets()
        .filter(({ readyState }) => readyState === WebSocket.OPEN).length,
  );
}

it(
  "a full group is connected again within a minute after the relay cut all of it",
  { timeout: 3 * MINUTE },
  async () => {
    const world = await listedGroup("personal");
    const devices = [world.founder];
    while (devices.length < DEVICES_OF_A_FULL_GROUP)
      devices.push(await approvedIn(world, `맥 ${devices.length}`));
    const places = devices.flatMap((device) => {
      const address = newAddress();
      return (["holder", "viewer"] as const).map((kind) => ({
        device,
        kind,
        address,
      }));
    });
    const before = new Array<Client>();
    for (const { device, kind } of places)
      before.push(await connect(world, device, kind));
    expect(await socketsOf(world.group)).toBe(CONNECTIONS_OF_A_FULL_GROUP);

    await runInDurableObject(env.GROUPS.getByName(world.group), (_, ctx) => {
      for (const socket of ctx.getWebSockets())
        socket.close(1012, "the relay is replaced");
    });
    await Promise.all(before.map(({ ended }) => ended));
    expect(await socketsOf(world.group)).toBe(0);

    const everyOne = Promise.all(
      places.map((place) => connectAgain(world, place)),
    );
    const again = await Promise.race([everyOne, scheduler.wait(MINUTE)]);
    expect(again).toHaveLength(CONNECTIONS_OF_A_FULL_GROUP);
    expect(await socketsOf(world.group)).toBe(CONNECTIONS_OF_A_FULL_GROUP);
  },
);
