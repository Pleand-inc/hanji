import { countRefusal } from "hanji-relay/log";

export const HEADER_OF_A_REFUSAL = "hanji-refusal";

const STATUS_AT_THE_DOOR = {
  "request not valid": 400,
  "group not admitted": 403,
  "not proven": 403,
  "no such code": 404,
  "room in use": 409,
  "too many attempts": 429,
} as const;

const CODE_OF_AN_END = {
  "group not admitted": 4001,
  "not proven": 4002,
  "not a member": 4003,
  "frame too large": 4004,
  "too many frames": 4005,
  "frame not valid": 4006,
  replaced: 4007,
  "other end left": 4008,
  "code expired": 4009,
  "pairing broken": 4010,
} as const;

export type RefusalAtTheDoor = keyof typeof STATUS_AT_THE_DOOR;
export type End = keyof typeof CODE_OF_AN_END;

export function refusedAtTheDoor(refusal: RefusalAtTheDoor) {
  countRefusal(refusal);
  return new Response(refusal, {
    status: STATUS_AT_THE_DOOR[refusal],
    headers: { [HEADER_OF_A_REFUSAL]: refusal },
  });
}

export function endWith(socket: WebSocket, end: End) {
  if (socket.readyState !== WebSocket.OPEN) return;
  countRefusal(end);
  socket.close(CODE_OF_AN_END[end], end);
}
