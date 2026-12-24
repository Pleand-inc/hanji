import { plain } from "code-checks/values/kind";
import { joined, Reader, Unreadable, withItsLength } from "hanji-relay/bytes";
import {
  BYTES_OF_A_SIGNATURE,
  isSignedBy,
  type Keys,
  keysAtTheStart,
} from "hanji-relay/keys";
import {
  type CountOfIdentities,
  countOfIdentities,
  type KindOfAStatement,
  kindOfAStatement,
  type LengthInBytes,
  lengthInBytes,
} from "hanji-relay/kinds-of-numbers";
import { digestFor, textFor } from "hanji-relay/texts";

export const MOST_BYTES_OF_A_STATEMENT = 4_096;

const MOST_BYTES_OF_A_NAME = 1_024;
const MOST_DEVICES_OF_A_RENEWAL = 64;
const BYTES_OF_A_NUMBER = lengthInBytes.of(16);
const GROUP_OF_A_FOUNDING = "00".repeat(32);

export type Founding = {
  kind: "founding";
  groupKind: "personal" | "organisation";
  founder: Keys;
};
export type Approval = {
  kind: "approval";
  administrator: boolean;
  approved: Keys;
};
export type Removal = { kind: "removal"; device: string; kept: string[] };
export type Body =
  | Founding
  | Approval
  | Removal
  | { kind: "administrator"; device: string }
  | { kind: "renewal"; devices: string[] }
  | { kind: "unknown"; mayGoOnWithoutIt: boolean };

export interface StatementWith<Content extends Body> {
  identity: string;
  group: string;
  signer: string;
  signedAt: bigint;
  body: Content;
  bytes: Uint8Array;
}

export type Statement = StatementWith<Body>;

export type PlaceInTime = Pick<Statement, "signedAt" | "identity">;

export function inTheOrderOfTime(one: PlaceInTime, other: PlaceInTime) {
  if (one.signedAt !== other.signedAt)
    return one.signedAt < other.signedAt ? -1 : 1;
  if (one.identity === other.identity) return 0;
  return one.identity < other.identity ? -1 : 1;
}

function bytesOfANameIn(reader: Reader) {
  const name = reader.counted();
  try {
    new TextDecoder("utf-8", { fatal: true }).decode(name);
  } catch (cause) {
    throw new Unreadable("a name is no text", { cause });
  }
  if (name.length > MOST_BYTES_OF_A_NAME)
    throw new Unreadable("a name is too long");
  return name.length;
}

async function cardIn(reader: Reader) {
  const keys = await keysAtTheStart(reader);
  if (bytesOfANameIn(reader) === 0) throw new Unreadable("a name is empty");
  return keys;
}

function groupKindIn(reader: Reader) {
  switch (reader.byte()) {
    case 1:
      return "personal";
    case 2:
      return "organisation";
    default:
      throw new Unreadable("no kind of group");
  }
}

async function foundingIn(reader: Reader) {
  const groupKind = groupKindIn(reader);
  const isNamed = bytesOfANameIn(reader) > 0;
  if (isNamed !== (groupKind === "organisation"))
    throw new Unreadable("an organisation alone has a name");
  return {
    kind: "founding",
    groupKind,
    founder: await cardIn(reader),
  } satisfies Founding;
}

async function approvalIn(reader: Reader) {
  return {
    kind: "approval",
    administrator: reader.yesOrNo(),
    approved: await cardIn(reader),
  } satisfies Approval;
}

function identitiesIn(reader: Reader, count: CountOfIdentities) {
  return Array.from({ length: plain(count) }, () => reader.identity());
}

function renewalIn(reader: Reader) {
  const count = reader.byte();
  if (count === 0 || count > MOST_DEVICES_OF_A_RENEWAL)
    throw new Unreadable("a list is empty or too long");
  return {
    kind: "renewal",
    devices: identitiesIn(reader, countOfIdentities.of(count)),
  } satisfies Body;
}

function removalIn(reader: Reader) {
  const device = reader.identity();
  return {
    kind: "removal",
    device,
    kept: identitiesIn(reader, countOfIdentities.of(reader.twoBytes())),
  } satisfies Removal;
}

type KindAndMark = { kind: KindOfAStatement; mayGoOnWithoutIt: boolean };

async function bodyIn(reader: Reader, { kind, mayGoOnWithoutIt }: KindAndMark) {
  switch (plain(kind)) {
    case 1:
      return await foundingIn(reader);
    case 2:
      return await approvalIn(reader);
    case 3:
      return {
        kind: "administrator",
        device: reader.identity(),
      } satisfies Body;
    case 4:
      return renewalIn(reader);
    case 5:
      return removalIn(reader);
    default:
      reader.rest();
      return { kind: "unknown", mayGoOnWithoutIt } satisfies Body;
  }
}

const MAY_GO_ON_WITHOUT = {
  founding: false,
  removal: false,
  approval: true,
  administrator: true,
  renewal: true,
} as const satisfies Record<Exclude<Body["kind"], "unknown">, boolean>;

function mayGoOnWithout(body: Body) {
  return body.kind === "unknown"
    ? body.mayGoOnWithoutIt
    : MAY_GO_ON_WITHOUT[body.kind];
}

function checkTheFounding(body: Founding, named: PlaceOfAStatement) {
  if (named.group !== GROUP_OF_A_FOUNDING)
    throw new Unreadable("a founding names a group");
  if (named.signer !== body.founder.identity)
    throw new Unreadable("another device than the founder signs the founding");
}

type PlaceOfAStatement = Pick<Statement, "group" | "signer">;

function unsignedPartOf(bytes: Uint8Array) {
  return bytes.slice(0, -BYTES_OF_A_SIGNATURE);
}

export async function readStatement(bytes: Uint8Array) {
  if (bytes.length > MOST_BYTES_OF_A_STATEMENT)
    throw new Unreadable("longer than its bound");
  if (bytes.length < BYTES_OF_A_SIGNATURE)
    throw new Unreadable("ends before its last part");
  const unsigned = unsignedPartOf(bytes);
  const reader = new Reader(unsigned);
  const kindAndMark = {
    kind: kindOfAStatement.of(reader.byte()),
    mayGoOnWithoutIt: reader.yesOrNo(),
  } satisfies KindAndMark;
  const group = reader.identity();
  const signer = reader.identity();
  const signedAt = reader.eightBytes();
  reader.take(BYTES_OF_A_NUMBER);
  const body = await bodyIn(reader, kindAndMark);
  reader.end();
  if (kindAndMark.mayGoOnWithoutIt !== mayGoOnWithout(body))
    throw new Unreadable("the mark is not that of the kind");
  if (body.kind === "founding") checkTheFounding(body, { group, signer });
  const identity = await digestFor("statement", unsigned);
  return {
    identity,
    group: body.kind === "founding" ? identity : group,
    signer,
    signedAt,
    body,
    bytes,
  } satisfies Statement;
}

export function isStatementSignedBy(statement: Statement, key: CryptoKey) {
  return isSignedBy(key, {
    text: textFor("statement", unsignedPartOf(statement.bytes)),
    signature: statement.bytes.slice(-BYTES_OF_A_SIGNATURE),
  });
}

function countedPartsOf(bytes: Uint8Array) {
  const reader = new Reader(bytes);
  const parts = new Array<Uint8Array>();
  try {
    while (!reader.isAtTheEnd()) parts.push(reader.counted());
  } catch (error) {
    if (!(error instanceof Unreadable)) throw error;
  }
  return parts;
}

export async function readableAmong(parts: readonly Uint8Array[]) {
  const statements = new Array<Statement>();
  for (const part of parts) {
    try {
      statements.push(await readStatement(part));
    } catch (error) {
      if (!(error instanceof Unreadable)) throw error;
    }
  }
  return statements;
}

export async function statementsIn(bytes: Uint8Array) {
  return await readableAmong(countedPartsOf(bytes));
}

export function packed(statements: readonly Statement[], most: LengthInBytes) {
  const mostBytes = plain(most);
  const packs = new Array<Uint8Array>();
  let parts = new Array<Uint8Array>();
  let length = 0;
  for (const statement of statements) {
    const part = withItsLength(statement.bytes);
    if (length > 0 && length + part.length > mostBytes) {
      packs.push(joined(parts));
      parts = [];
      length = 0;
    }
    parts.push(part);
    length += part.length;
  }
  if (length > 0) packs.push(joined(parts));
  return packs;
}
