import { runDurableObjectAlarm, runInDurableObject } from "cloudflare:test";
import { env } from "cloudflare:workers";
import { statementsIn } from "hanji-relay/statement";
import {
  approvalBy,
  DAY,
  type Device,
  foundingBy,
  momentInSeconds,
  newDevice,
  removalBy,
  renewalBy,
  setOf,
  START,
} from "hanji-relay/tests/devices";
import {
  afterWhatWasSent,
  answerOf,
  approvedIn,
  askForAGroup,
  type Client,
  clientOf,
  connect,
  connectBringing,
  KIND,
  listedGroup,
  newAddress,
  NOW,
  prove,
  refusalOf,
  setTheClock,
} from "hanji-relay/tests/world";
import { describe, expect, it } from "vitest";

const NO_MEMBER = { code: 4003, reason: "not a member" };
const BRING_THE_STATEMENTS = {
  kind: KIND.proven,
  content: new Uint8Array([0]),
};

function withinASecond<Value>(awaited: Promise<Value>) {
  return Promise.race([awaited, scheduler.wait(1_000)]);
}

async function identitiesIn(content: Uint8Array) {
  const statements = await statementsIn(content);
  return statements.map(({ identity }) => identity);
}

async function askedForStatements(group: string, device: Device) {
  const caller = { group, device };
  const client = clientOf(await askForAGroup(caller));
  await prove(client, caller);
  expect(await client.nextFrame()).toEqual(BRING_THE_STATEMENTS);
  return client;
}

async function groupWithARemovedDevice() {
  const world = await listedGroup("personal");
  const lost = await approvedIn(world, "회사 맥");
  const kept = await approvedIn(world, "맥 미니");
  const removal = await removalBy(world.founder, lost, {
    group: world.group,
    at: momentInSeconds.of(START + 9),
  });
  world.statements.push(removal);
  await connect(world, world.founder, "holder");
  return { world, lost, kept, removal };
}

describe("a connecting device proves its key to the relay", () => {
  it("and the first device of a listed group brings the record", async () => {
    const world = await listedGroup("personal");
    const { client, given } = await connectBringing(
      { group: world.group, device: world.founder },
      world.statements,
    );
    expect(await identitiesIn(given)).toEqual([world.group]);
    await afterWhatWasSent(client);
    expect(await env.GROUPS.getByName(world.group).holdsARecord()).toBe(true);
  });

  it("and a stranger that brings a record of its own is no member", async () => {
    const { group } = await listedGroup("personal");
    const stranger = await newDevice("낯선 맥");
    const client = clientOf(await askForAGroup({ group, device: stranger }));
    await prove(client, { group, device: stranger });
    await client.nextFrame();
    client.bring([
      await foundingBy(stranger, "personal"),
      await approvalBy(stranger, stranger, {
        group,
        at: momentInSeconds.of(START + 1),
      }),
    ]);
    expect(await client.ended).toEqual({ code: 4003, reason: "not a member" });
    expect(await env.GROUPS.getByName(group).holdsARecord()).toBe(false);
  });

  it("and a statement that an unknown device brings counts although the device is refused", async () => {
    const world = await listedGroup("personal");
    await connect(world, world.founder, "holder");
    const other = await approvedIn(world, "회사 맥");
    const stranger = await newDevice("낯선 맥");
    const caller = { group: world.group, device: stranger };
    const client = clientOf(await askForAGroup(caller));
    await prove(client, caller);
    await client.nextFrame();
    client.bring(world.statements);
    expect((await client.ended).reason).toBe("not a member");
    const { given } = await connectBringing(
      { group: world.group, device: other },
      [],
    );
    expect(await identitiesIn(given)).toHaveLength(2);
  });

  it("and a signature of another key is not proven", async () => {
    const world = await listedGroup("personal");
    const other = await newDevice("낯선 맥");
    const caller = { group: world.group, device: world.founder };
    const client = clientOf(await askForAGroup(caller));
    await prove(client, {
      group: world.group,
      device: { ...world.founder, deviceKey: other.deviceKey },
    });
    expect(await client.ended).toEqual({ code: 4002, reason: "not proven" });
  });

  it("and the keys of another device are not proven under the name of a member", async () => {
    const world = await listedGroup("personal");
    const other = await newDevice("낯선 맥");
    const caller = { group: world.group, device: world.founder };
    const client = clientOf(await askForAGroup(caller));
    await prove(client, {
      group: world.group,
      device: { ...other, identity: world.founder.identity },
    });
    expect((await client.ended).reason).toBe("not proven");
  });

  it("and an answer that was made for an earlier challenge is not proven", async () => {
    const world = await listedGroup("personal");
    const caller = { group: world.group, device: world.founder };
    const earlier = clientOf(await askForAGroup(caller));
    const { content } = await earlier.nextFrame();
    const client = clientOf(await askForAGroup(caller));
    client.send(KIND.answer, await answerOf(caller, content));
    expect((await client.ended).reason).toBe("not proven");
  });

  it("and an answer for the other kind of connection is not proven", async () => {
    const world = await listedGroup("personal");
    const caller = { group: world.group, device: world.founder };
    const client = clientOf(await askForAGroup({ ...caller, kind: "holder" }));
    await prove(client, { ...caller, kind: "viewer" });
    expect((await client.ended).reason).toBe("not proven");
  });

  it.each([
    ["brought nothing", async (client: Client) => client.bring([])],
    [
      "said nothing for a minute",
      async (_: Client, group: string) => {
        setTheClock(momentInSeconds.of(NOW + 60));
        await runDurableObjectAlarm(env.GROUPS.getByName(group));
      },
    ],
  ])(
    "and a removed device that %s gets its removal and is no member",
    async (_, goOn) => {
      const { world, lost, removal } = await groupWithARemovedDevice();
      const caller = { group: world.group, device: lost };
      const client = clientOf(await askForAGroup(caller));
      await prove(client, caller);
      expect(await client.nextFrame()).toEqual(BRING_THE_STATEMENTS);
      await goOn(client, world.group);
      const { kind, content } = await client.nextFrame();
      expect(kind).toBe(KIND.statements);
      expect(await identitiesIn(content)).toEqual([removal.identity]);
      expect((await client.ended).reason).toBe("not a member");
    },
  );

  it("and a removed device hands over the removals that it signed itself, and nothing else", async () => {
    const { world, lost, kept, removal } = await groupWithARemovedDevice();
    const { group } = world;
    const holder = await connect(world, world.founder, "holder");
    const late = await newDevice("낯선 맥");
    const own = await removalBy(lost, kept, {
      group,
      at: momentInSeconds.of(START + 5),
    });
    const ofAnother = await removalBy(kept, world.founder, {
      group,
      at: momentInSeconds.of(START + 6),
    });
    const caller = { group, device: lost };
    for (const attempt of ["the first", "one after a cut"]) {
      const client = clientOf(await askForAGroup(caller));
      await prove(client, caller);
      expect(await client.nextFrame()).toEqual(BRING_THE_STATEMENTS);
      client.bring([
        ...world.statements,
        await approvalBy(lost, late, {
          group,
          at: momentInSeconds.of(START + 4),
        }),
        ofAnother,
        own,
      ]);
      const { content } = await client.nextFrame();
      expect(await identitiesIn(content), attempt).toEqual([
        own.identity,
        removal.identity,
      ]);
      expect(await client.ended).toEqual(NO_MEMBER);
      expect(client.countOfArrived).toBe(0);
    }
    const { content } = await holder.nextFrame();
    expect(await identitiesIn(content)).toEqual([own.identity]);
    await afterWhatWasSent(holder);
  });

  it("and a frame that comes before the proof reaches no member", async () => {
    const world = await listedGroup("personal");
    const other = await approvedIn(world, "회사 맥");
    const holder = await connect(world, world.founder, "holder");
    const client = clientOf(
      await askForAGroup({ group: world.group, device: other }),
    );
    client.sendTo(world.founder, "안녕");
    expect((await client.ended).reason).toBe("not proven");
    await afterWhatWasSent(holder);
    expect(holder.countOfArrived).toBe(0);
  });
});

describe("the relay ends the connections of a device that is no member any longer", () => {
  it("when its removal arrives", async () => {
    const world = await listedGroup("personal");
    const lost = await approvedIn(world, "회사 맥");
    const kept = await approvedIn(world, "맥 미니");
    const holder = await connect(world, world.founder, "holder");
    const ofTheLost = [
      await connect(world, lost, "holder"),
      await connect(world, lost, "viewer"),
    ];
    const ofTheKept = await connect(world, kept, "holder");
    const removal = await removalBy(world.founder, lost, {
      group: world.group,
      at: momentInSeconds.of(START + 9),
    });
    const ends = Promise.all(ofTheLost.map(({ ended }) => ended));
    holder.bring([removal]);
    expect(await withinASecond(ends)).toEqual([NO_MEMBER, NO_MEMBER]);
    for (const client of ofTheLost) {
      const { content } = await client.nextFrame();
      expect(await identitiesIn(content)).toEqual([removal.identity]);
    }
    const { content } = await ofTheKept.nextFrame();
    expect(await identitiesIn(content)).toEqual([removal.identity]);
    await afterWhatWasSent(holder);
  });

  it("when the removal of the device that approved it arrives and keeps nothing", async () => {
    const world = await listedGroup("personal");
    const lost = await approvedIn(world, "회사 맥");
    const second = await newDevice("맥 미니");
    const { group } = world;
    world.statements.push(
      await approvalBy(lost, second, {
        group,
        at: momentInSeconds.of(START + 5),
      }),
    );
    const holder = await connect(world, world.founder, "holder");
    const client = await connect(world, second, "viewer");
    const removal = await removalBy(world.founder, lost, {
      group,
      at: momentInSeconds.of(START + 9),
    });
    holder.bring([removal]);
    expect(await withinASecond(client.ended)).toEqual(NO_MEMBER);
  });

  it("when its ninety days pass, by an alarm at that second", async () => {
    const world = await listedGroup("organisation");
    const member = await approvedIn(world, "회사 맥");
    const end = START + 1 + 90 * DAY;
    setTheClock(momentInSeconds.of(end - 60));
    const administrator = await connect(world, world.founder, "holder");
    const client = await connect(world, member, "holder");
    const object = env.GROUPS.getByName(world.group);
    await runDurableObjectAlarm(object);
    await afterWhatWasSent(client);
    const alarm = await runInDurableObject(object, (_, { storage }) =>
      storage.getAlarm(),
    );
    expect(alarm).toBe(end * 1_000);
    setTheClock(momentInSeconds.of(end));
    const isEnded = withinASecond(client.ended);
    expect(await runDurableObjectAlarm(object)).toBe(true);
    expect(await isEnded).toEqual(NO_MEMBER);
    await afterWhatWasSent(administrator);
  });

  it("and a renewal that a device brings itself takes it in again", async () => {
    const world = await listedGroup("organisation");
    const member = await approvedIn(world, "회사 맥");
    const { group } = world;
    setTheClock(momentInSeconds.of(START + 95 * DAY));
    await connect(world, world.founder, "holder");
    world.statements.push(
      await renewalBy(world.founder, member, {
        group,
        at: momentInSeconds.of(START + 94 * DAY),
      }),
    );
    const client = await connect(world, member, "holder");
    expect(client.countOfArrived).toBe(0);
  });
});

describe("a connection that did not prove itself", () => {
  it("is closed after 15 seconds and not before", async () => {
    const world = await listedGroup("personal");
    const client = clientOf(
      await askForAGroup({ group: world.group, device: world.founder }),
    );
    await client.nextFrame();
    const object = env.GROUPS.getByName(world.group);
    setTheClock(momentInSeconds.of(NOW + 14));
    await runDurableObjectAlarm(object);
    setTheClock(momentInSeconds.of(NOW + 15));
    expect(await runDurableObjectAlarm(object)).toBe(true);
    expect((await client.ended).reason).toBe("not proven");
  });

  it("is closed when it brings no member within a minute after its signature", async () => {
    const { group } = await listedGroup("personal");
    const stranger = await newDevice("낯선 맥");
    const caller = { group, device: stranger };
    const client = clientOf(await askForAGroup(caller));
    await prove(client, caller);
    await client.nextFrame();
    setTheClock(momentInSeconds.of(NOW + 60));
    await runDurableObjectAlarm(env.GROUPS.getByName(group));
    expect((await client.ended).reason).toBe("not proven");
  });

  it("is taken when it brings the statements that admit it 59 seconds after its signature", async () => {
    const world = await listedGroup("personal");
    const caller = { group: world.group, device: world.founder };
    const client = clientOf(await askForAGroup(caller));
    await prove(client, caller);
    await client.nextFrame();
    setTheClock(momentInSeconds.of(NOW + 59));
    await runDurableObjectAlarm(env.GROUPS.getByName(world.group));
    client.bring(world.statements);
    expect(await client.nextFrame()).toEqual({
      kind: KIND.proven,
      content: new Uint8Array([1]),
    });
  });

  it("is taken when it brings 100 KiB of statements that admit it", async () => {
    const world = await listedGroup("personal");
    await connect(world, world.founder, "holder");
    const withALongName = await newDevice("a".repeat(1_024));
    const signed = Array.from({ length: 80 }, (_, seconds) =>
      approvalBy(world.founder, withALongName, {
        group: world.group,
        at: momentInSeconds.of(START + 1 + seconds),
      }),
    );
    const approvals = await Promise.all(signed);
    expect(setOf(approvals).length).toBeGreaterThan(100 * 1_024);
    const device = await newDevice("회사 맥");
    const approval = await approvalBy(world.founder, device, {
      group: world.group,
      at: momentInSeconds.of(START + 100),
    });
    const client = await askedForStatements(world.group, device);
    client.send(KIND.statements, setOf(approvals.slice(0, 40)));
    client.send(KIND.statements, setOf([...approvals.slice(40), approval]));
    expect(await client.nextFrame()).toEqual({
      kind: KIND.proven,
      content: new Uint8Array([1]),
    });
  });

  it("is closed when it brings more bytes than 1,024 statements of 4 KiB take", async () => {
    const world = await listedGroup("personal");
    await connect(world, world.founder, "holder");
    const client = await askedForStatements(
      world.group,
      await newDevice("낯선 맥"),
    );
    const bytesOfTheKind = 2;
    const bytesOfAFrame = 65_536;
    const noStatement = new Uint8Array(bytesOfAFrame - bytesOfTheKind).fill(
      255,
    );
    const most = 1_024 * (4_096 + 2);
    for (let sent = 0; sent + bytesOfAFrame <= most; sent += bytesOfAFrame)
      client.send(KIND.statements, noStatement);
    client.send(
      KIND.statements,
      noStatement.slice(0, (most % bytesOfAFrame) - bytesOfTheKind),
    );
    expect(await withinASecond(client.ended)).toBeUndefined();
    client.send(KIND.statements, new Uint8Array([255]));
    expect((await client.ended).reason).toBe("not proven");
  });

  it("is closed when it sent more than 8 KiB", async () => {
    const world = await listedGroup("personal");
    const client = clientOf(
      await askForAGroup({ group: world.group, device: world.founder }),
    );
    client.sendAsItIs(new Uint8Array(8_193));
    expect((await client.ended).reason).toBe("not proven");
  });
});

describe("the relay bounds the attempts to get in", () => {
  it("refuses the fifth unproven connection of an address and takes a member at another", async () => {
    const world = await listedGroup("personal");
    const address = newAddress();
    const caller = { group: world.group, device: world.founder, address };
    for (let count = 0; count < 4; count += 1)
      clientOf(await askForAGroup(caller));
    const refused = await askForAGroup(caller);
    expect(refused.status).toBe(429);
    expect(refusalOf(refused)).toBe("too many attempts");
    await connect(world, world.founder, "holder");
  });

  it("refuses the ninth unproven connection of a group, and the proven ones go on", async () => {
    const world = await listedGroup("personal");
    const caller = { group: world.group, device: world.founder };
    const holder = await connect(world, world.founder, "holder");
    for (let count = 0; count < 8; count += 1)
      clientOf(await askForAGroup(caller));
    expect(refusalOf(await askForAGroup(caller))).toBe("too many attempts");
    await afterWhatWasSent(holder);
  });

  it("refuses the sixty-first connection of a minute that did not prove itself", async () => {
    const world = await listedGroup("personal");
    const caller = { group: world.group, device: world.founder };
    const holder = await connect(world, world.founder, "holder");
    for (let count = 0; count < 60; count += 1) {
      const client = clientOf(await askForAGroup(caller));
      client.sendTo(world.founder, "안녕");
      await client.ended;
    }
    expect(refusalOf(await askForAGroup(caller))).toBe("too many attempts");
    await afterWhatWasSent(holder);
    setTheClock(momentInSeconds.of(NOW + 60));
    clientOf(await askForAGroup(caller));
  });

  it("takes a full group again within one minute", async () => {
    const world = await listedGroup("personal");
    const devices = [world.founder];
    while (devices.length < 64)
      devices.push(await approvedIn(world, `맥 ${devices.length}`));
    for (const device of devices) {
      await connect(world, device, "holder");
      await connect(world, device, "viewer");
    }
  });
});
