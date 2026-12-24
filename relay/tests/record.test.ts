import { plain } from "code-checks/values/kind";
import { joined } from "hanji-relay/bytes";
import {
  type LengthInBytes,
  lengthInBytes,
} from "hanji-relay/kinds-of-numbers";
import { GroupRecord } from "hanji-relay/record";
import { readableAmong } from "hanji-relay/statement";
import {
  approvalBy,
  DAY,
  type Device,
  foundingBy,
  type GroupKind,
  type Mark,
  momentInSeconds,
  newDevice,
  removalBy,
  renewalBy,
  signedBy,
  type Signed,
  START,
} from "hanji-relay/tests/devices";
import { describe, expect, it } from "vitest";

const LATER = BigInt(START + DAY);

async function groupBy(groupKind: GroupKind) {
  const founder = await newDevice("집 맥북");
  const founding = await foundingBy(founder, groupKind);
  const group = founding.identity;
  const record = await GroupRecord.foundedAmong(
    group,
    await readableAmong([founding.bytes]),
  );
  if (record === undefined) throw new Error("nothing founds the group");
  const take = async (...statements: Signed[]) =>
    await record.take(
      await readableAmong(statements.map(({ bytes }) => bytes)),
    );
  return { founder, group, record, take };
}

function unknownKindBy(signer: Device, group: string, mark: Mark) {
  return signedBy(signer, {
    kind: 99,
    mark,
    group,
    at: momentInSeconds.of(START + 1),
    content: new Uint8Array([1, 2, 3]),
  });
}

describe("a statement that does not verify changes nothing", () => {
  it("whichever byte of it was changed", async () => {
    const { founder, group, record, take } = await groupBy("personal");
    const device = await newDevice("회사 맥");
    const approval = await approvalBy(founder, device, {
      group,
      at: momentInSeconds.of(START + 1),
    });
    for (const place of approval.bytes.keys()) {
      const bytes = approval.bytes.slice();
      bytes[place] ^= 1;
      await take({ bytes, identity: "" });
    }
    expect(record.judgement.membersAt(LATER)).toEqual([founder.identity]);
  });

  it("when a device outside the group signed it", async () => {
    const { group, record, take } = await groupBy("personal");
    const stranger = await newDevice("낯선 맥");
    await take(
      await approvalBy(stranger, stranger, {
        group,
        at: momentInSeconds.of(START + 1),
      }),
    );
    expect(record.statements).toHaveLength(1);
    expect(record.countOfWaiting).toBe(1);
  });

  it("when a device key signed it in the place of the approval key", async () => {
    const { founder, group, record, take } = await groupBy("personal");
    const signer = { ...founder, approvalKey: founder.deviceKey };
    await take(
      await approvalBy(signer, founder, {
        group,
        at: momentInSeconds.of(START + 1),
      }),
    );
    expect(record.statements).toHaveLength(1);
  });

  it("when it is longer than 4 KiB", async () => {
    const { founder, group, record, take } = await groupBy("personal");
    const lengthOf = (length: LengthInBytes) =>
      signedBy(founder, {
        kind: 99,
        mark: 1,
        group,
        at: momentInSeconds.of(START + 1),
        content: new Uint8Array(plain(length) - 90 - 64),
      });
    await take(await lengthOf(lengthInBytes.of(4_097)));
    expect(record.statements).toHaveLength(1);
    await take(await lengthOf(lengthInBytes.of(4_096)));
    expect(record.statements).toHaveLength(2);
  });

  it("when a member that is no administrator of an organisation signed it", async () => {
    const { founder, group, record, take } = await groupBy("organisation");
    const member = await newDevice("회사 맥");
    const other = await newDevice("맥 미니");
    await take(
      await approvalBy(founder, member, {
        group,
        at: momentInSeconds.of(START + 1),
      }),
    );
    await take(
      await approvalBy(member, other, {
        group,
        at: momentInSeconds.of(START + 2),
      }),
      await renewalBy(member, member, {
        group,
        at: momentInSeconds.of(START + 3),
      }),
      await removalBy(member, founder, {
        group,
        at: momentInSeconds.of(START + 4),
      }),
    );
    expect(record.judgement.membersAt(LATER)).toEqual([
      founder.identity,
      member.identity,
    ]);
    expect(record.statements).toHaveLength(2);
  });
});

describe("a founding", () => {
  it("founds no group whose identity is not its digest", async () => {
    const founder = await newDevice("집 맥북");
    const founding = await foundingBy(founder, "personal");
    const statements = await readableAmong([founding.bytes]);
    expect(
      await GroupRecord.foundedAmong("00".repeat(32), statements),
    ).toBeUndefined();
  });

  it("founds nothing when the founder did not sign it", async () => {
    const founder = await newDevice("집 맥북");
    const founding = await foundingBy(founder, "personal");
    const bytes = joined([founding.bytes.slice(0, -64), new Uint8Array(64)]);
    const statements = await readableAmong([bytes]);
    expect(statements).toHaveLength(1);
    expect(
      await GroupRecord.foundedAmong(founding.identity, statements),
    ).toBeUndefined();
  });
});

it("a place in an organisation ends ninety days after its signing, and a removed device stays removed", async () => {
  const { founder, group, record, take } = await groupBy("organisation");
  const member = await newDevice("회사 맥");
  await take(
    await approvalBy(founder, member, { group, at: momentInSeconds.of(START) }),
  );
  const { identity } = member;
  const end = BigInt(START + 90 * DAY);
  expect(record.judgement.endOfThePlaceOf(identity)).toBe(end);
  expect(record.judgement.standingAt(identity, end - 1n)).toBe("member");
  expect(record.judgement.standingAt(identity, end)).toBe("place ended");
  await take(
    await removalBy(founder, member, {
      group,
      at: momentInSeconds.of(START + 1),
    }),
  );
  await take(
    await approvalBy(founder, member, {
      group,
      at: momentInSeconds.of(START + 2),
    }),
  );
  expect(record.judgement.standingAt(identity, LATER)).toBe("removed");
  expect(record.removalsOfOrBy(identity)).toHaveLength(1);
});

it("a statement of a kind that the relay does not know is kept, so that a device gets it", async () => {
  const { founder, group, record, take } = await groupBy("personal");
  const taken = await take(
    await unknownKindBy(founder, group, 1),
    await unknownKindBy(founder, group, 0),
  );
  expect(taken).toHaveLength(2);
  expect(record.statements).toHaveLength(3);
  expect(record.judgement.membersAt(LATER)).toEqual([founder.identity]);
});

it("what waits and the record have no more statements together than a record may have", async () => {
  const { founder, group, record, take } = await groupBy("personal");
  const stranger = await newDevice("낯선 맥");
  const waiting = await Promise.all(
    Array.from({ length: 1_100 }, (_, place) =>
      approvalBy(stranger, stranger, {
        group,
        at: momentInSeconds.of(START + place),
      }),
    ),
  );
  await take(...waiting);
  expect(record.countOfWaiting).toBe(1_023);
  await take(
    await removalBy(founder, stranger, {
      group,
      at: momentInSeconds.of(START + 1),
    }),
  );
  expect(record.countOfWaiting).toBe(1_022);
  expect(record.judgement.standingAt(stranger.identity, LATER)).toBe("removed");
});

it("of too many statements the removals stay, and of the others those that were signed first", async () => {
  const { founder, group, record, take } = await groupBy("personal");
  const device = await newDevice("회사 맥");
  const approvals = await Promise.all(
    Array.from({ length: 770 }, (_, place) =>
      approvalBy(founder, device, {
        group,
        at: momentInSeconds.of(START + 1 + place),
      }),
    ),
  );
  await take(...approvals.toReversed());
  expect(record.statements).toHaveLength(769);
  const removals = await Promise.all(
    Array.from({ length: 300 }, (_, place) =>
      removalBy(founder, device, {
        group,
        at: momentInSeconds.of(START + 1 + place),
      }),
    ),
  );
  await take(...removals);
  const held = new Set(record.statements.map(({ identity }) => identity));
  const countHeld = (statements: readonly Signed[]) =>
    statements.filter(({ identity }) => held.has(identity)).length;
  expect(held.size).toBe(1_024);
  expect(countHeld(removals)).toBe(300);
  expect(countHeld(approvals.slice(0, 723))).toBe(723);
});

it("the 64 devices that were approved first are members", async () => {
  const { founder, group, record, take } = await groupBy("personal");
  const devices = await Promise.all(
    Array.from({ length: 65 }, (_, place) => newDevice(`맥 ${place}`)),
  );
  const approvals = devices.map((device, place) =>
    approvalBy(founder, device, {
      group,
      at: momentInSeconds.of(START + 1 + place),
    }),
  );
  await take(...(await Promise.all(approvals)).toReversed());
  const members = devices.slice(0, 63).map(({ identity }) => identity);
  expect(record.judgement.membersAt(LATER)).toEqual([
    founder.identity,
    ...members,
  ]);
  expect(record.judgement.standingAt(devices[64].identity, LATER)).toBe(
    "beyond the bound",
  );
});
