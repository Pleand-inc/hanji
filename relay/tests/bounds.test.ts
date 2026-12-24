import { plain } from "code-checks/values/kind";
import { Attempts } from "hanji-relay/attempts";
import { withItsLength } from "hanji-relay/bytes";
import { envelopeFromADevice } from "hanji-relay/envelope";
import {
  drawnNumber,
  type LengthInBytes,
  lengthInBytes,
} from "hanji-relay/kinds-of-numbers";
import { type Moment, moment } from "hanji-relay/moments";
import { Pace } from "hanji-relay/pace";
import { digitsOf } from "hanji-relay/rooms";
import { describe, expect, it } from "vitest";

const FIRST = moment.of(0);
const JUST_BEFORE_A_MINUTE = moment.of(59_999);

function openedBy(addresses: readonly string[]) {
  const attempts = new Attempts();
  const connections = addresses.map((address) => {
    const connection = {};
    attempts.note(connection, { address, at: FIRST });
    return connection;
  });
  return { attempts, connections };
}

function ones(length: LengthInBytes) {
  return Array.from({ length: plain(length) }, () => 1);
}

describe("the attempts to get in", () => {
  it("hold four unproven connections of one address and eight of all", () => {
    const { attempts } = openedBy(["a", "a", "a"]);
    expect(attempts.takesAnother({ address: "a", at: FIRST })).toBe(true);
    attempts.note({}, { address: "a", at: FIRST });
    expect(attempts.takesAnother({ address: "a", at: FIRST })).toBe(false);
    for (const address of ["b", "c", "d"])
      attempts.note({}, { address, at: FIRST });
    expect(attempts.takesAnother({ address: "e", at: FIRST })).toBe(true);
    attempts.note({}, { address: "e", at: FIRST });
    expect(attempts.takesAnother({ address: "f", at: FIRST })).toBe(false);
  });

  it("count thirty of one address and sixty of all within a minute, also after they left", () => {
    const { attempts, connections } = openedBy(Array(30).fill("a"));
    for (const connection of connections) attempts.left(connection);
    expect(
      attempts.takesAnother({ address: "a", at: JUST_BEFORE_A_MINUTE }),
    ).toBe(false);
    expect(
      attempts.takesAnother({ address: "b", at: JUST_BEFORE_A_MINUTE }),
    ).toBe(true);
    expect(attempts.takesAnother({ address: "a", at: moment.of(60_000) })).toBe(
      true,
    );
    for (let count = 0; count < 30; count += 1) {
      const connection = {};
      attempts.note(connection, { address: `b ${count}`, at: moment.of(1) });
      attempts.left(connection);
    }
    expect(
      attempts.takesAnother({ address: "c", at: JUST_BEFORE_A_MINUTE }),
    ).toBe(false);
  });

  it("do not count a connection that proved itself", () => {
    const { attempts, connections } = openedBy(["a", "a", "a", "a"]);
    for (const connection of connections) attempts.proved(connection);
    expect(attempts.takesAnother({ address: "a", at: FIRST })).toBe(true);
    expect(attempts.isEmpty).toBe(true);
  });
});

it("a connection sends 200 frames within a second and not 201", () => {
  const pace = new Pace();
  const takenAt = (now: Moment) =>
    Array.from({ length: 200 }, () => pace.takes(now)).every(Boolean);
  expect(takenAt(FIRST)).toBe(true);
  expect(pace.takes(moment.of(999))).toBe(false);
  expect(takenAt(moment.of(2_000))).toBe(true);
  expect(pace.takes(moment.of(3_000))).toBe(true);
});

it("a draw names a room of four digits, each as often as any other", () => {
  expect(digitsOf(drawnNumber.of(7))).toBe("0007");
  expect(digitsOf(drawnNumber.of(59_999))).toBe("9999");
  expect(digitsOf(drawnNumber.of(60_000))).toBeUndefined();
});

it("a part carries a length of two bytes, and one byte more is refused", () => {
  expect(withItsLength(new Uint8Array(0xff_ff)).slice(0, 2)).toEqual(
    new Uint8Array([0xff, 0xff]),
  );
  expect(() => withItsLength(new Uint8Array(0x1_00_00))).toThrow();
});

describe("a frame that no device sends is not read", () => {
  it.each([
    ["nothing", []],
    ["half a kind", [0]],
    ["a kind that is not there", [0, 11]],
    [
      "a kind that the relay alone sends",
      [0, 2, ...ones(lengthInBytes.of(32))],
    ],
    ["a receiver that is cut short", [0, 1, ...ones(lengthInBytes.of(31))]],
    ["a request for a room with something after it", [0, 9, 1]],
  ])("%s", (_, bytes) => {
    expect(envelopeFromADevice(new Uint8Array(bytes))).toBeUndefined();
  });
});
