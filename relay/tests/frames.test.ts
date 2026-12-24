import { evictDurableObject, runInDurableObject } from "cloudflare:test";
import { env } from "cloudflare:workers";
import { statementsIn } from "hanji-relay/statement";
import {
  momentInSeconds,
  newDevice,
  removalBy,
  START,
} from "hanji-relay/tests/devices";
import {
  afterWhatWasSent,
  approvedIn,
  askForAGroup,
  type Client,
  clientOf,
  connect,
  connectBringing,
  KIND,
  listedGroup,
  NOW,
  setTheClock,
} from "hanji-relay/tests/world";
import { afterEach, describe, expect, it, vi } from "vitest";

afterEach(() => {
  vi.restoreAllMocks();
});

async function nextFrom(client: Client) {
  const { kind, content } = await client.nextFrame();
  return {
    kind,
    device: content.slice(0, 32).toHex(),
    text: new TextDecoder().decode(content.slice(32)),
  };
}

async function twoDevices() {
  const world = await listedGroup("personal");
  const home = world.founder;
  const work = await approvedIn(world, "회사 맥");
  return { world, home, work };
}

function inHexAndSorted(parts: readonly Uint8Array[]) {
  return parts.map((bytes) => bytes.toHex()).toSorted();
}

describe("the relay passes frames between two members of one group", () => {
  it("from a viewer to a holder and from a holder to a viewer alone, marked with the sender", async () => {
    const { world, home, work } = await twoDevices();
    const holderOfWork = await connect(world, work, "holder");
    const viewerOfWork = await connect(world, work, "viewer");
    const viewerOfHome = await connect(world, home, "viewer");
    const holderOfHome = await connect(world, home, "holder");
    viewerOfHome.sendTo(work, "하나");
    holderOfHome.sendTo(work, "둘");
    const from = { kind: KIND.fromAMember, device: home.identity };
    expect(await nextFrom(holderOfWork)).toEqual({ ...from, text: "하나" });
    expect(await nextFrom(viewerOfWork)).toEqual({ ...from, text: "둘" });
    expect(holderOfWork.countOfArrived).toBe(0);
    expect(viewerOfWork.countOfArrived).toBe(0);
  });

  it("and keeps none for a member that is not connected", async () => {
    const { world, home, work } = await twoDevices();
    const viewer = await connect(world, home, "viewer");
    viewer.sendTo(work, "안녕");
    expect(await nextFrom(viewer)).toEqual({
      kind: KIND.notConnected,
      device: work.identity,
      text: "",
    });
    const holder = await connect(world, work, "holder");
    expect(holder.countOfArrived).toBe(0);
  });

  it("and answers not connected for a device of another group", async () => {
    const { world, home } = await twoDevices();
    const other = await listedGroup("personal");
    const holder = await connect(other, other.founder, "holder");
    const viewer = await connect(world, home, "viewer");
    viewer.sendTo(other.founder, "안녕");
    expect((await nextFrom(viewer)).kind).toBe(KIND.notConnected);
    await afterWhatWasSent(holder);
    expect(holder.countOfArrived).toBe(0);
  });

  it("and marks a frame with the device that sent it, whomever its content names", async () => {
    const { world, home, work } = await twoDevices();
    const holder = await connect(world, work, "holder");
    const viewer = await connect(world, home, "viewer");
    viewer.send(
      KIND.toAMember,
      Uint8Array.fromHex(work.identity),
      new Uint8Array([0, KIND.fromAMember]),
      Uint8Array.fromHex(work.identity),
    );
    expect(await nextFrom(holder)).toMatchObject({
      kind: KIND.fromAMember,
      device: home.identity,
    });
  });

  it("and takes no frame in which a member writes a sender", async () => {
    const { world, home, work } = await twoDevices();
    const holder = await connect(world, work, "holder");
    const viewer = await connect(world, home, "viewer");
    viewer.send(KIND.fromAMember, new Uint8Array(32), new Uint8Array(8));
    expect(await viewer.ended).toEqual({
      code: 4006,
      reason: "frame not valid",
    });
    await afterWhatWasSent(holder);
    expect(holder.countOfArrived).toBe(0);
  });

  it("also after the object slept", async () => {
    const { world, home, work } = await twoDevices();
    const holder = await connect(world, work, "holder");
    const viewer = await connect(world, home, "viewer");
    await evictDurableObject(env.GROUPS.getByName(world.group));
    viewer.sendTo(work, "안녕");
    expect((await nextFrom(holder)).text).toBe("안녕");
  });
});

describe("statements travel by the relay", () => {
  it("to a computer that was off during a removal, before it is told that every one was given", async () => {
    const { world, home, work } = await twoDevices();
    const lost = await approvedIn(world, "노트북");
    const holder = await connect(world, home, "holder");
    const removal = await removalBy(home, lost, {
      group: world.group,
      at: momentInSeconds.of(START + 9),
    });
    holder.bring([removal]);
    await afterWhatWasSent(holder);
    const { given } = await connectBringing(
      { group: world.group, device: work, kind: "holder" },
      world.statements,
    );
    const identities = (await statementsIn(given)).map(
      ({ identity }) => identity,
    );
    expect(identities).toContain(removal.identity);
  });

  it("from a device that another one gave them to", async () => {
    const { world, home, work } = await twoDevices();
    const holder = await connect(world, home, "holder");
    const added = await approvedIn(world, "맥 미니");
    const viewer = await connect(world, work, "viewer");
    const { content } = await holder.nextFrame();
    expect(await statementsIn(content)).toHaveLength(1);
    await connectBringing({ group: world.group, device: added }, []);
    await afterWhatWasSent(viewer);
  });

  it("and are kept while the object sleeps and its connections are cut", async () => {
    const { world, home, work } = await twoDevices();
    await connect(world, home, "holder");
    const object = env.GROUPS.getByName(world.group);
    await evictDurableObject(object, { webSockets: "close" });
    const { given } = await connectBringing(
      { group: world.group, device: work },
      [],
    );
    expect(await statementsIn(given)).toHaveLength(2);
  });
});

describe("a second connection of a device", () => {
  it("takes the place of the first of its kind after its proof", async () => {
    const { world, home, work } = await twoDevices();
    const first = await connect(world, home, "holder");
    const second = await connect(world, home, "holder");
    expect(await first.ended).toEqual({ code: 4007, reason: "replaced" });
    const viewer = await connect(world, work, "viewer");
    viewer.sendTo(home, "안녕");
    expect((await nextFrom(second)).text).toBe("안녕");
  });

  it("leaves the first alone when it is of the other kind", async () => {
    const { world, home } = await twoDevices();
    const holder = await connect(world, home, "holder");
    await connect(world, home, "viewer");
    await afterWhatWasSent(holder);
  });

  it("leaves the first alone while it did not prove itself", async () => {
    const { world, home } = await twoDevices();
    const holder = await connect(world, home, "holder");
    const other = clientOf(
      await askForAGroup({
        group: world.group,
        device: home,
        kind: "holder",
      }),
    );
    other.send(KIND.answer, new Uint8Array(226));
    expect((await other.ended).reason).toBe("not proven");
    await afterWhatWasSent(holder);
  });
});

describe("the relay closes a connection that sends too much", () => {
  it("with 201 frames within a second, and the others go on", async () => {
    const { world, home, work } = await twoDevices();
    const holder = await connect(world, work, "holder");
    const viewer = await connect(world, home, "viewer");
    setTheClock(momentInSeconds.of(NOW + 2));
    for (let count = 0; count < 201; count += 1) viewer.sendTo(work, "안녕");
    expect(await viewer.ended).toEqual({
      code: 4005,
      reason: "too many frames",
    });
    for (let count = 0; count < 200; count += 1) await holder.nextFrame();
    await afterWhatWasSent(holder);
  });

  it("with a frame of 65,600 bytes, and not with one of 65,599", async () => {
    const { world, home, work } = await twoDevices();
    const holder = await connect(world, work, "holder");
    const viewer = await connect(world, home, "viewer");
    viewer.sendTo(work, "가".repeat((65_599 - 34) / 3));
    expect((await holder.nextFrame()).content).toHaveLength(65_597);
    viewer.sendTo(work, `${"가".repeat((65_599 - 34) / 3)}.`);
    expect(await viewer.ended).toEqual({
      code: 4004,
      reason: "frame too large",
    });
    await afterWhatWasSent(holder);
    expect(holder.countOfArrived).toBe(0);
  });

  it("with a text, which is no frame", async () => {
    const { world, home } = await twoDevices();
    const viewer = await connect(world, home, "viewer");
    viewer.sendAsItIs("안녕");
    expect((await viewer.ended).reason).toBe("frame not valid");
  });
});

it("the storage holds the record and nothing else, and the log names nobody", async () => {
  const log = vi.spyOn(console, "log");
  const { world, home, work } = await twoDevices();
  const holder = await connect(world, work, "holder");
  const viewer = await connect(world, home, "viewer");
  viewer.sendTo(work, "비밀 문장");
  await holder.nextFrame();
  const stranger = clientOf(
    await askForAGroup({
      group: world.group,
      device: await newDevice("낯선 맥"),
      address: "203.0.113.7",
    }),
  );
  stranger.sendTo(work, "비밀 문장");
  await stranger.ended;
  const entries = await runInDurableObject(
    env.GROUPS.getByName(world.group),
    async (_, { storage }) => await storage.list<Uint8Array>(),
  );
  expect(inHexAndSorted([...entries.values()])).toEqual(
    inHexAndSorted(world.statements.map(({ bytes }) => bytes)),
  );
  const lines = log.mock.calls.map(([line]) => String(line));
  expect(lines).toHaveLength(1);
  expect(lines.join()).toMatch(/^\{"reason":"not proven","count":\d+\}$/);
});
