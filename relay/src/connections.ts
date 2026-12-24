import { type Attempt, Attempts } from "hanji-relay/attempts";
import {
  type Connection,
  connectionOf,
  keepConnection,
  type MemberConnection,
  tagOf,
} from "hanji-relay/connection";
import type { KindOfAConnection } from "hanji-relay/doors";
import { MINUTE, momentNow } from "hanji-relay/moments";
import { Paces } from "hanji-relay/pace";
import { type End, endWith } from "hanji-relay/refusals";
import { endRoom } from "hanji-relay/rooms";
import { isOpen } from "hanji-relay/sockets";
import { Wakefulness } from "hanji-relay/wakefulness";

type At<Kept extends Connection> = { socket: WebSocket; connection: Kept };

function isOfAMember(at: At<Connection>): at is At<MemberConnection> {
  return at.connection.standing === "member";
}

export class Connections {
  readonly #ctx: DurableObjectState;
  readonly #env: Pick<Cloudflare.Env, "ROOMS">;
  readonly #attempts = new Attempts<WebSocket>();
  readonly #paces = new Paces();
  readonly #wakefulness = new Wakefulness();

  constructor(ctx: DurableObjectState, env: Pick<Cloudflare.Env, "ROOMS">) {
    this.#ctx = ctx;
    this.#env = env;
    for (const { socket, connection } of this.all())
      if (connection.standing !== "member")
        this.#noteAttempt(socket, { at: connection.since });
  }

  takesAnother(attempt: Attempt) {
    return this.#attempts.takesAnother(attempt);
  }

  accept(socket: WebSocket, connection: Connection, attempt: Attempt) {
    this.#ctx.acceptWebSocket(socket, [
      tagOf(connection.kind, connection.device),
    ]);
    keepConnection(socket, connection);
    this.#noteAttempt(socket, attempt);
  }

  keepsThePace(socket: WebSocket) {
    return this.#paces.takes(socket, momentNow());
  }

  all() {
    return this.#open(this.#ctx.getWebSockets());
  }

  members() {
    return this.all().filter(isOfAMember);
  }

  memberAs(kind: KindOfAConnection, device: string) {
    return this.#open(this.#ctx.getWebSockets(tagOf(kind, device))).find(
      isOfAMember,
    );
  }

  becomesAMember(socket: WebSocket, { group, device, kind }: Connection) {
    const before = this.memberAs(kind, device);
    if (before !== undefined) this.end(before.socket, "replaced");
    keepConnection(socket, { standing: "member", group, device, kind });
    this.#attempts.proved(socket);
    if (this.#attempts.isEmpty) this.#wakefulness.end();
  }

  end(socket: WebSocket, end: End) {
    if (!isOpen(socket)) return;
    this.forget(socket);
    endWith(socket, end);
  }

  forget(socket: WebSocket) {
    this.#paces.forget(socket);
    this.#attempts.left(socket);
    const connection = connectionOf(socket);
    if (connection.standing === "member" && connection.room !== undefined)
      this.#ctx.waitUntil(endRoom(this.#env.ROOMS, connection.room));
  }

  #open(sockets: readonly WebSocket[]) {
    return sockets.filter(isOpen).map((socket) => ({
      socket,
      connection: connectionOf(socket),
    }));
  }

  #noteAttempt(socket: WebSocket, attempt: Attempt) {
    this.#attempts.note(socket, attempt);
    this.#wakefulness.keepFor(MINUTE);
  }
}
