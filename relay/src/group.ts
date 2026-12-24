import { DurableObject } from "cloudflare:workers";
import { plain } from "code-checks/values/kind";
import {
  milliseconds,
  millisecondsOfMinutes,
  minutes,
} from "code-checks/values/time";
import { admissionOf } from "hanji-relay/admission";
import {
  type Connection,
  connectionOf,
  keepConnection,
  type MemberConnection,
  type UnprovenConnection,
} from "hanji-relay/connection";
import { Connections } from "hanji-relay/connections";
import { doorOfAGroup, type KindOfAConnection } from "hanji-relay/doors";
import {
  answerToAPing,
  BRING_THE_STATEMENTS,
  carryingStatements,
  challengeOf,
  envelopeFromADevice,
  EVERY_STATEMENT_WAS_GIVEN,
  type FromADevice,
  fromAMember,
  MOST_BYTES_OF_AN_ENVELOPE,
  MOST_BYTES_OF_STATEMENTS,
  NO_ROOM_IS_FREE,
  notConnected,
  roomOpened,
  TAKEN,
} from "hanji-relay/envelope";
import { KeptRecord } from "hanji-relay/kept-record";
import { lengthInBytes } from "hanji-relay/kinds-of-numbers";
import {
  MINUTE,
  type Moment,
  momentAfter,
  momentNow,
} from "hanji-relay/moments";
import { holdsTheDeviceKey } from "hanji-relay/proof";
import { isRemovalBy, MOST_STATEMENTS } from "hanji-relay/record";
import { refusedAtTheDoor } from "hanji-relay/refusals";
import { endRoom, openAFreeRoom } from "hanji-relay/rooms";
import {
  acceptedWith,
  answerTheClose,
  isOpen,
  sendTo,
} from "hanji-relay/sockets";
import {
  MOST_BYTES_OF_A_STATEMENT,
  packed,
  type Statement,
  statementsIn,
} from "hanji-relay/statement";
import { Turns } from "hanji-relay/turns";

const BYTES_OF_A_CHALLENGE = 32;
const MILLISECONDS_BETWEEN_LOOKS_AT_THE_LIST = millisecondsOfMinutes(
  minutes.of(10),
);
const NO_BYTES = lengthInBytes.of(0);

const BOUNDS_OF_A_RECORD = {
  milliseconds: MINUTE,
  bytes: MOST_STATEMENTS * (MOST_BYTES_OF_A_STATEMENT + 2),
} as const;

const BOUNDS_BEFORE_THE_PROOF = {
  asked: { milliseconds: milliseconds.of(15_000), bytes: 8_192 },
  "bringing statements": BOUNDS_OF_A_RECORD,
  "handing removals over": BOUNDS_OF_A_RECORD,
} as const;

const KIND_AT_THE_OTHER_END = {
  holder: "viewer",
  viewer: "holder",
} as const satisfies Record<KindOfAConnection, KindOfAConnection>;

type Frame<Kind extends FromADevice["kind"]> = Extract<
  FromADevice,
  { kind: Kind }
>;

function inSeconds(moment: Moment) {
  return BigInt(Math.floor(plain(moment) / 1_000));
}

function inMilliseconds(seconds: bigint) {
  return Number(seconds) * 1_000;
}

function endOfTheTimeOf({ standing, since }: UnprovenConnection) {
  return plain(
    momentAfter(BOUNDS_BEFORE_THE_PROOF[standing].milliseconds, since),
  );
}

function giveStatements(socket: WebSocket, statements: readonly Statement[]) {
  for (const pack of packed(statements, MOST_BYTES_OF_STATEMENTS))
    sendTo(socket, carryingStatements(pack));
}

export class Group extends DurableObject {
  readonly #record: KeptRecord;
  readonly #connections: Connections;
  readonly #turns = new Turns();

  constructor(ctx: DurableObjectState, env: Cloudflare.Env) {
    super(ctx, env);
    this.#record = new KeptRecord(ctx.storage);
    this.#connections = new Connections(ctx, env);
  }

  holdsARecord() {
    return this.#record.isThere;
  }

  override async fetch(request: Request) {
    const door = doorOfAGroup(request);
    if (door === undefined) return refusedAtTheDoor("request not valid");
    const now = momentNow();
    const attempt = { address: door.address, at: now };
    if (!this.#connections.takesAnother(attempt))
      return refusedAtTheDoor("too many attempts");
    const challenge = crypto.getRandomValues(
      new Uint8Array(BYTES_OF_A_CHALLENGE),
    );
    const connection = {
      standing: "asked",
      group: door.group,
      device: door.device,
      kind: door.kind,
      since: now,
      bytes: NO_BYTES,
      challenge: challenge.toHex(),
    } satisfies Connection;
    const { 0: outer, 1: inner } = new WebSocketPair();
    this.#connections.accept(inner, connection, attempt);
    sendTo(inner, challengeOf(challenge));
    await this.#setTheAlarm();
    return acceptedWith(outer);
  }

  override async webSocketMessage(
    socket: WebSocket,
    message: string | ArrayBuffer,
  ) {
    if (!isOpen(socket)) return;
    const connection = connectionOf(socket);
    const bytes =
      typeof message === "string"
        ? new TextEncoder().encode(message)
        : new Uint8Array(message);
    if (bytes.length > MOST_BYTES_OF_AN_ENVELOPE)
      this.#connections.end(socket, "frame too large");
    else if (!this.#connections.keepsThePace(socket))
      this.#connections.end(socket, "too many frames");
    else if (connection.standing !== "member")
      await this.#hearBeforeTheProof(socket, connection, bytes);
    else if (typeof message === "string")
      this.#connections.end(socket, "frame not valid");
    else await this.#hearAfterTheProof(socket, connection, bytes);
  }

  override webSocketClose(socket: WebSocket) {
    this.#connections.forget(socket);
    answerTheClose(socket);
  }

  override webSocketError(socket: WebSocket) {
    this.webSocketClose(socket);
  }

  override async alarm() {
    await this.#turns.take(async () => {
      await this.#leaveUnlessAdmitted();
      await this.#endThoseOutOfTime();
      await this.#endThoseThatAreNoMembers();
      await this.#setTheAlarm();
    });
  }

  #pass(
    socket: WebSocket,
    { kind, device }: MemberConnection,
    { receiver, content }: Frame<"to a member">,
  ) {
    const other = this.#connections.memberAs(
      KIND_AT_THE_OTHER_END[kind],
      receiver,
    );
    if (
      other === undefined ||
      !sendTo(other.socket, fromAMember(device, content))
    )
      sendTo(socket, notConnected(receiver));
  }

  async #hearBeforeTheProof(
    socket: WebSocket,
    connection: UnprovenConnection,
    message: Uint8Array,
  ) {
    const bytes = lengthInBytes.sum([
      connection.bytes,
      lengthInBytes.of(message.length),
    ]);
    const frame = envelopeFromADevice(message);
    const expected = connection.standing === "asked" ? "answer" : "statements";
    if (
      plain(bytes) > BOUNDS_BEFORE_THE_PROOF[connection.standing].bytes ||
      frame?.kind !== expected
    ) {
      this.#connections.end(socket, "not proven");
      return;
    }
    connection.bytes = bytes;
    keepConnection(socket, connection);
    await this.#turns.take(() =>
      frame.kind === "answer"
        ? this.#hearTheAnswer(socket, frame)
        : this.#hearStatements(socket, frame),
    );
  }

  async #hearTheAnswer(socket: WebSocket, { content }: Frame<"answer">) {
    const connection = connectionOf(socket);
    if (
      connection.standing !== "asked" ||
      !(await holdsTheDeviceKey(connection, content))
    ) {
      this.#connections.end(socket, "not proven");
      return;
    }
    const standing = await this.#standingOf(connection.device);
    if (standing === "member") await this.#letIn(socket);
    else
      await this.#askForTheStatements(
        socket,
        connection,
        standing === "removed"
          ? "handing removals over"
          : "bringing statements",
      );
  }

  async #askForTheStatements(
    socket: WebSocket,
    { group, device, kind }: UnprovenConnection,
    standing: Exclude<UnprovenConnection["standing"], "asked">,
  ) {
    keepConnection(socket, {
      standing,
      group,
      device,
      kind,
      since: momentNow(),
      bytes: NO_BYTES,
    });
    sendTo(socket, BRING_THE_STATEMENTS);
    await this.#setTheAlarm();
  }

  async #hearAfterTheProof(
    socket: WebSocket,
    connection: MemberConnection,
    message: Uint8Array,
  ) {
    const frame = envelopeFromADevice(message);
    if (frame === undefined) this.#connections.end(socket, "frame not valid");
    else if (frame.kind === "to a member")
      this.#pass(socket, connection, frame);
    else await this.#turns.take(() => this.#hearAMember(socket, frame));
  }

  async #hearAMember(
    socket: WebSocket,
    frame: Exclude<FromADevice, Frame<"to a member">>,
  ) {
    switch (frame.kind) {
      case "statements":
        await this.#hearStatements(socket, frame);
        break;
      case "ping":
        sendTo(socket, answerToAPing(frame.content));
        break;
      case "open a room":
        await this.#openARoom(socket);
        break;
      case "answer":
        this.#connections.end(socket, "frame not valid");
        break;
    }
  }

  async #hearStatements(socket: WebSocket, { content }: Frame<"statements">) {
    const { group, device, standing } = connectionOf(socket);
    const brought = await statementsIn(content);
    const taken = await this.#record.take(
      group,
      standing === "handing removals over"
        ? brought.filter((statement) => isRemovalBy(device, statement))
        : brought,
    );
    if (taken.length > 0) {
      await this.#endThoseThatAreNoMembers();
      for (const member of this.#connections.members())
        if (member.socket !== socket) giveStatements(member.socket, taken);
    }
    if (standing === "member") await this.#setTheAlarm();
    else if ((await this.#standingOf(device)) === "member")
      await this.#letIn(socket);
    else if (content.length === 0) await this.#endAsNoMember(socket);
  }

  async #letIn(socket: WebSocket) {
    if (!isOpen(socket)) return;
    this.#connections.becomesAMember(socket, connectionOf(socket));
    sendTo(socket, TAKEN);
    const record = await this.#record.read();
    giveStatements(socket, record?.statements ?? []);
    sendTo(socket, EVERY_STATEMENT_WAS_GIVEN);
    await this.#setTheAlarm();
  }

  async #openARoom(socket: WebSocket) {
    const { group, device, kind } = connectionOf(socket);
    for (const { socket: other, connection } of this.#connections.members())
      if (connection.device === device && connection.room !== undefined) {
        await endRoom(this.env.ROOMS, connection.room);
        connection.room = undefined;
        keepConnection(other, connection);
      }
    const room = await openAFreeRoom(this.env.ROOMS);
    if (room === undefined) {
      sendTo(socket, NO_ROOM_IS_FREE);
      return;
    }
    if (!isOpen(socket)) {
      await endRoom(this.env.ROOMS, room);
      return;
    }
    keepConnection(socket, { standing: "member", group, device, kind, room });
    sendTo(socket, roomOpened(room));
  }

  async #standingOf(device: string) {
    const record = await this.#record.read();
    return record?.judgement.standingAt(device, inSeconds(momentNow()));
  }

  async #endAsNoMember(socket: WebSocket) {
    const record = await this.#record.read();
    const { device } = connectionOf(socket);
    giveStatements(socket, record?.removalsOfOrBy(device) ?? []);
    this.#connections.end(socket, "not a member");
  }

  async #endThoseThatAreNoMembers() {
    for (const { socket, connection } of this.#connections.members())
      if ((await this.#standingOf(connection.device)) !== "member")
        await this.#endAsNoMember(socket);
  }

  async #endThoseOutOfTime() {
    const now = Date.now();
    for (const { socket, connection } of this.#connections.all()) {
      if (connection.standing === "member" || endOfTheTimeOf(connection) > now)
        continue;
      if (connection.standing === "handing removals over")
        await this.#endAsNoMember(socket);
      else this.#connections.end(socket, "not proven");
    }
  }

  async #leaveUnlessAdmitted() {
    const record = await this.#record.read();
    const connections = this.#connections.all();
    const group = record?.group ?? connections.at(0)?.connection.group;
    if (
      group === undefined ||
      (await admissionOf(group, this.env)) !== "not admitted"
    )
      return;
    for (const { socket } of this.#connections.all())
      this.#connections.end(socket, "group not admitted");
    await this.#record.delete();
  }

  async #setTheAlarm() {
    const record = await this.#record.read();
    const connections = this.#connections.all();
    if (record === undefined && connections.length === 0) return;
    const ends = connections.map(({ connection }) => {
      if (connection.standing !== "member") return endOfTheTimeOf(connection);
      const end = record?.judgement.endOfThePlaceOf(connection.device);
      return end === undefined ? Infinity : inMilliseconds(end);
    });
    const next = Math.min(
      plain(momentAfter(MILLISECONDS_BETWEEN_LOOKS_AT_THE_LIST, momentNow())),
      ...ends,
    );
    const alarm = await this.ctx.storage.getAlarm();
    if (alarm === null || next < alarm) await this.ctx.storage.setAlarm(next);
  }
}
