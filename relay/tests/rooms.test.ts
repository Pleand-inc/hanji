import { runDurableObjectAlarm } from "cloudflare:test";
import { env } from "cloudflare:workers";
import { momentInSeconds } from "hanji-relay/tests/devices";
import {
  approvedIn,
  askForAGroup,
  askForARoom,
  type Client,
  clientOf,
  connect,
  KIND,
  listedGroup,
  newAddress,
  NOW,
  openedRoom,
  refusalOf,
  setTheClock,
} from "hanji-relay/tests/world";
import { describe, expect, it, onTestFinished, vi } from "vitest";

async function memberWithARoom() {
  const world = await listedGroup("personal");
  const member = await connect(world, world.founder, "viewer");
  const room = await openedRoom(member);
  const approving = clientOf(await askForARoom(room));
  return { world, member, room, approving };
}

async function pairInARoom() {
  const opened = await memberWithARoom();
  const { digits } = opened.room;
  const joining = clientOf(await askForARoom({ digits }));
  expect(await opened.approving.next()).toBe("other end entered");
  return { ...opened, joining };
}

async function passed(from: Client, to: Client, bytes: Uint8Array) {
  from.sendAsItIs(bytes);
  expect(await to.next()).toEqual(bytes);
}

function drawFirst(digits: string) {
  const draw = crypto.getRandomValues.bind(crypto);
  const drawing = vi
    .spyOn(crypto, "getRandomValues")
    .mockImplementation((numbers) => {
      const drawn = draw(numbers);
      if (drawn instanceof Uint16Array) drawn[0] = Number(digits);
      return drawn;
    });
  onTestFinished(() => {
    drawing.mockRestore();
  });
}

describe("only a proven member opens a pairing room", () => {
  it("and a device that proved nothing gets none", async () => {
    const world = await listedGroup("personal");
    const client = clientOf(
      await askForAGroup({ group: world.group, device: world.founder }),
    );
    client.send(KIND.openARoom);
    expect((await client.ended).reason).toBe("not proven");
  });

  it("and nobody enters its side without its ticket", async () => {
    const { room } = await memberWithARoom();
    const response = await askForARoom({
      digits: room.digits,
      ticket: "ab".repeat(32),
    });
    expect(response.status).toBe(403);
    expect(refusalOf(response)).toBe("not proven");
  });

  it("and has one at a time, over both of its connections", async () => {
    const world = await listedGroup("personal");
    const work = await approvedIn(world, "회사 맥");
    const viewer = await connect(world, world.founder, "viewer");
    const holder = await connect(world, world.founder, "holder");
    const rooms = [await openedRoom(holder)];
    for (let count = 1; count < 100; count += 1)
      rooms.push(await openedRoom(viewer));
    const last = rooms.at(-1) ?? { digits: "", ticket: "" };
    for (const room of rooms.slice(0, -1))
      expect((await askForARoom(room)).status).not.toBe(101);
    expect((await askForARoom(last)).status).toBe(101);
    const other = await openedRoom(await connect(world, work, "viewer"));
    expect((await askForARoom(other)).status).toBe(101);
  });

  it("and gets other digits when those of an open room are drawn first", async () => {
    const { world, room, approving, joining } = await pairInARoom();
    const work = await approvedIn(world, "회사 맥");
    const other = await connect(world, work, "viewer");
    drawFirst(room.digits);
    const ofTheOther = await openedRoom(other);
    expect(ofTheOther.digits).not.toBe(room.digits);
    expect((await askForARoom(ofTheOther)).status).toBe(101);
    await passed(approving, joining, new Uint8Array([1]));
  });

  it("and a new one ends the one before it for both of its devices", async () => {
    const { member, approving, joining } = await pairInARoom();
    await openedRoom(member);
    expect((await approving.ended).reason).toBe("other end left");
    expect((await joining.ended).reason).toBe("other end left");
  });

  it("and it ends when the connection that opened it ends", async () => {
    const { member, approving } = await memberWithARoom();
    member.leave();
    expect((await approving.ended).reason).toBe("other end left");
  });
});

describe("a pairing room takes one approving and one new device", () => {
  it("and passes what one sends to the other as it is", async () => {
    const { approving, joining } = await pairInARoom();
    await passed(approving, joining, new Uint8Array([1, 2, 3]));
    await passed(joining, approving, new Uint8Array([3, 0, 255]));
  });

  it("and a third device gets room in use", async () => {
    const { room, approving, joining } = await pairInARoom();
    const third = await askForARoom({ digits: room.digits });
    expect(refusalOf(third)).toBe("room in use");
    expect(refusalOf(await askForARoom(room))).toBe("room in use");
    await passed(approving, joining, new Uint8Array([1]));
  });

  it("and lets nobody in before the approving device is there", async () => {
    const world = await listedGroup("personal");
    const member = await connect(world, world.founder, "viewer");
    const { digits } = await openedRoom(member);
    const response = await askForARoom({ digits });
    expect(response.status).toBe(404);
    expect(refusalOf(response)).toBe("no such code");
  });

  it("and is gone when the new device leaves", async () => {
    const { room, approving, joining } = await pairInARoom();
    joining.leave();
    expect(await approving.ended).toEqual({
      code: 4008,
      reason: "other end left",
    });
    const later = await askForARoom({ digits: room.digits });
    expect(refusalOf(later)).toBe("no such code");
  });

  it("and is gone when the approving device leaves, as it does after the code served", async () => {
    const { room, approving, joining } = await pairInARoom();
    approving.leave();
    expect((await joining.ended).reason).toBe("other end left");
    const later = await askForARoom({ digits: room.digits });
    expect(refusalOf(later)).toBe("no such code");
  });
});

describe("a pairing room is short and small", () => {
  it("and holds a waiting device for four minutes and passes a record of 100 KiB then", async () => {
    const { room, approving, joining } = await pairInARoom();
    const object = env.ROOMS.getByName(room.digits);
    setTheClock(momentInSeconds.of(NOW + 240));
    await runDurableObjectAlarm(object);
    await passed(approving, joining, new Uint8Array(65_536).fill(3));
    await passed(approving, joining, new Uint8Array(36_864).fill(3));
  });

  it("and is gone five minutes after it was opened", async () => {
    const { room, approving, joining } = await pairInARoom();
    setTheClock(momentInSeconds.of(NOW + 300));
    await runDurableObjectAlarm(env.ROOMS.getByName(room.digits));
    const end = { code: 4009, reason: "code expired" };
    expect(await approving.ended).toEqual(end);
    expect(await joining.ended).toEqual(end);
  });

  it("and is gone when more than 8 MiB came from both together", async () => {
    const { approving, joining } = await pairInARoom();
    const frame = new Uint8Array(65_536).fill(3);
    for (let count = 0; count < 64; count += 1) {
      await passed(approving, joining, frame);
      await passed(joining, approving, frame);
    }
    joining.sendAsItIs(new Uint8Array([3]));
    const end = { code: 4010, reason: "pairing broken" };
    expect(await approving.ended).toEqual(end);
    expect(await joining.ended).toEqual(end);
    expect(approving.countOfArrived).toBe(0);
  });

  it.each([
    ["a frame of 65,600 bytes", [new Uint8Array(65_600)], "frame too large"],
    [
      "201 frames within a second",
      Array.from({ length: 201 }, () => new Uint8Array([1])),
      "too many frames",
    ],
    ["a text", ["안녕"], "frame not valid"],
  ])("and is gone after %s", async (_, messages, reason) => {
    const { approving, joining } = await pairInARoom();
    for (const message of messages) joining.sendAsItIs(message);
    expect((await joining.ended).reason).toBe(reason);
    expect((await approving.ended).reason).toBe("other end left");
  });
});

it("one address enters ten rooms within a minute and not eleven", async () => {
  const { room } = await memberWithARoom();
  const entry = { digits: room.digits, address: newAddress() };
  expect((await askForARoom(entry)).status).toBe(101);
  for (let count = 1; count < 10; count += 1)
    expect(refusalOf(await askForARoom(entry))).toBe("room in use");
  const refused = await askForARoom(entry);
  expect(refused.status).toBe(429);
  expect(refusalOf(refused)).toBe("too many attempts");
  setTheClock(momentInSeconds.of(NOW + 60));
  expect(refusalOf(await askForARoom(entry))).toBe("room in use");
});
