import { env } from "cloudflare:workers";
import { lengthInBytes } from "hanji-relay/kinds-of-numbers";
import { GroupRecord } from "hanji-relay/record";
import { packed, readableAmong, statementsIn } from "hanji-relay/statement";
import { describe, expect, it } from "vitest";

function casesIn(text: string) {
  return text
    .trim()
    .split("\n\n")
    .map((part) => {
      const lines = part.split("\n").map((line) => {
        const [kind] = line.split(" ", 1);
        return { kind, value: line.slice(kind.length + 1) };
      });
      const valuesOf = (kind: string) =>
        lines.filter((line) => line.kind === kind).map(({ value }) => value);
      return {
        name: valuesOf("case").join(),
        statements: valuesOf("statement").map((hex) => Uint8Array.fromHex(hex)),
        at: BigInt(valuesOf("at").join()),
        members: valuesOf("member"),
      };
    });
}

const cases = casesIn(env.CASES_OF_MEMBERS);

async function recordOf(parts: readonly Uint8Array[]) {
  const statements = await readableAmong(parts);
  const founding = statements.find(({ body }) => body.kind === "founding");
  const record = await GroupRecord.foundedAmong(
    founding?.identity ?? "",
    statements,
  );
  if (record === undefined) throw new Error("nothing founds the group");
  await record.take(statements);
  return record;
}

describe("the cases that the Rust crate runs too", () => {
  it("are eight", () => {
    expect(cases).toHaveLength(8);
  });

  it.each(cases)("$name", async ({ statements, at, members }) => {
    const record = await recordOf(statements);
    expect(record.judgement.membersAt(at).toSorted()).toEqual(members);
  });

  it.each(cases)(
    "$name, from last to first and each twice",
    async ({ statements, at, members }) => {
      const record = await recordOf(
        [...statements, ...statements].toReversed(),
      );
      expect(record.judgement.membersAt(at).toSorted()).toEqual(members);
    },
  );

  it.each(cases)("$name, packed and read again", async ({ statements, at }) => {
    const record = await recordOf(statements);
    const packs = packed(record.statements, lengthInBytes.of(1_000));
    const read = await Promise.all(packs.map(statementsIn));
    const kept = GroupRecord.ofCheckedStatements(read.flat());
    expect(kept?.judgement.membersAt(at)).toEqual(
      record.judgement.membersAt(at),
    );
    expect(Math.max(...packs.map(({ length }) => length))).toBeLessThan(1_001);
  });
});
