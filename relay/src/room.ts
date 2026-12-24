import { DurableObject } from "cloudflare:workers";
import { plain } from "code-checks/values/kind";
import { millisecondsOfMinutes, minutes } from "code-checks/values/time";
import { doorOfARoom, identitySchema } from "hanji-relay/doors";
import { MOST_BYTES_OF_AN_ENVELOPE } from "hanji-relay/envelope";
import { lengthInBytes } from "hanji-relay/kinds-of-numbers";
import { moment, momentAfter, momentNow } from "hanji-relay/moments";
import { Paces } from "hanji-relay/pace";
import { type End, endWith, refusedAtTheDoor } from "hanji-relay/refusals";
import {
  acceptedWith,
  answerTheClose,
  isOpen,
  sendTo,
} from "hanji-relay/sockets";
import * as z from "zod";

export const MILLISECONDS_OF_A_ROOM = millisecondsOfMinutes(minutes.of(5));
export const THE_OTHER_END_ENTERED = "other end entered";

const MOST_BYTES_OF_A_ROOM = 8 * 1_024 * 1_024;
const NO_BYTES = lengthInBytes.of(0);

const endOfARoomSchema = z.object({
  side: z.enum(["approving", "joining"]),
  ticket: identitySchema,
  until: z.unknown().refine(moment.is),
  bytes: z.unknown().refine(lengthInBytes.is),
});

type EndOfARoom = z.infer<typeof endOfARoomSchema>;
type Opened = Pick<EndOfARoom, "ticket" | "until">;

function endAt(socket: WebSocket) {
  return endOfARoomSchema.parse(socket.deserializeAttachment());
}

export class Room extends DurableObject {
  readonly #paces = new Paces();
  #opened: Opened | undefined;

  async openWith(ticket: string) {
    if (this.#present() !== undefined) return false;
    const until = momentAfter(MILLISECONDS_OF_A_ROOM, momentNow());
    this.#opened = { ticket, until };
    await this.ctx.storage.setAlarm(plain(until));
    return true;
  }

  async endOf(ticket: string) {
    if (this.#present()?.ticket === ticket) await this.#end("other end left");
  }

  override fetch(request: Request) {
    const door = doorOfARoom(request);
    if (door === undefined) return refusedAtTheDoor("request not valid");
    const present = this.#present();
    if (present === undefined) return refusedAtTheDoor("no such code");
    if (door.ticket === undefined) return this.#letTheNewDeviceIn(present);
    if (door.ticket !== present.ticket) return refusedAtTheDoor("not proven");
    if (this.#socketOf("approving") !== undefined)
      return refusedAtTheDoor("room in use");
    return this.#letIn("approving", present);
  }

  override async webSocketMessage(
    socket: WebSocket,
    message: string | ArrayBuffer,
  ) {
    if (!isOpen(socket)) return;
    if (typeof message === "string")
      await this.#cutOff(socket, "frame not valid");
    else if (message.byteLength > MOST_BYTES_OF_AN_ENVELOPE)
      await this.#cutOff(socket, "frame too large");
    else if (!this.#paces.takes(socket, momentNow()))
      await this.#cutOff(socket, "too many frames");
    else await this.#pass(socket, message);
  }

  override async webSocketClose(socket: WebSocket) {
    this.#paces.forget(socket);
    answerTheClose(socket);
    await this.endOf(endAt(socket).ticket);
  }

  override async webSocketError(socket: WebSocket) {
    await this.webSocketClose(socket);
  }

  override async alarm() {
    const present = this.#present();
    if (present === undefined) return;
    const until = plain(present.until);
    if (until <= Date.now()) await this.#end("code expired");
    else await this.ctx.storage.setAlarm(until);
  }

  async #pass(socket: WebSocket, message: ArrayBuffer) {
    const sender = endAt(socket);
    const bytes = lengthInBytes.sum([
      sender.bytes,
      lengthInBytes.of(message.byteLength),
    ]);
    const other = this.#otherThan(socket);
    const bytesOfTheOther = other === undefined ? NO_BYTES : endAt(other).bytes;
    if (plain(bytes) + plain(bytesOfTheOther) > MOST_BYTES_OF_A_ROOM) {
      await this.#end("pairing broken");
      return;
    }
    socket.serializeAttachment({
      side: sender.side,
      ticket: sender.ticket,
      until: sender.until,
      bytes,
    } satisfies EndOfARoom);
    if (other !== undefined) sendTo(other, new Uint8Array(message));
  }

  #present() {
    const socket = this.#sockets().at(0);
    return socket === undefined ? this.#opened : endAt(socket);
  }

  #sockets() {
    return this.ctx.getWebSockets().filter(isOpen);
  }

  #socketOf(side: EndOfARoom["side"]) {
    return this.#sockets().find((socket) => endAt(socket).side === side);
  }

  #otherThan(socket: WebSocket) {
    return this.#sockets().find((other) => other !== socket);
  }

  #letTheNewDeviceIn(present: Opened) {
    const approving = this.#socketOf("approving");
    if (approving === undefined) return refusedAtTheDoor("no such code");
    if (this.#socketOf("joining") !== undefined)
      return refusedAtTheDoor("room in use");
    const response = this.#letIn("joining", present);
    sendTo(approving, THE_OTHER_END_ENTERED);
    return response;
  }

  #letIn(side: EndOfARoom["side"], { ticket, until }: Opened) {
    const { 0: outer, 1: inner } = new WebSocketPair();
    this.ctx.acceptWebSocket(inner);
    inner.serializeAttachment({
      side,
      ticket,
      until,
      bytes: NO_BYTES,
    } satisfies EndOfARoom);
    return acceptedWith(outer);
  }

  async #cutOff(socket: WebSocket, end: End) {
    endWith(socket, end);
    await this.#end("other end left");
  }

  async #end(end: End) {
    this.#opened = undefined;
    for (const socket of this.#sockets()) endWith(socket, end);
    await this.ctx.storage.deleteAlarm();
  }
}
