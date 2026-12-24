import {
  identitySchema,
  type KindOfAConnection,
  kindSchema,
} from "hanji-relay/doors";
import type { OpenedRoom } from "hanji-relay/envelope";
import { lengthInBytes } from "hanji-relay/kinds-of-numbers";
import { moment } from "hanji-relay/moments";
import * as z from "zod";

const who = {
  group: identitySchema,
  device: identitySchema,
  kind: kindSchema,
};

const beforeTheProof = {
  since: z.unknown().refine(moment.is),
  bytes: z.unknown().refine(lengthInBytes.is),
};

const roomSchema = z.object({
  digits: z.string(),
  ticket: identitySchema,
}) satisfies z.ZodType<OpenedRoom>;

const connectionSchema = z.discriminatedUnion("standing", [
  z.object({
    standing: z.literal("asked"),
    ...who,
    ...beforeTheProof,
    challenge: identitySchema,
  }),
  z.object({
    standing: z.enum(["bringing statements", "handing removals over"]),
    ...who,
    ...beforeTheProof,
  }),
  z.object({
    standing: z.literal("member"),
    ...who,
    room: roomSchema.optional(),
  }),
]);

export type Connection = z.infer<typeof connectionSchema>;
export type AskedConnection = Extract<Connection, { standing: "asked" }>;
export type MemberConnection = Extract<Connection, { standing: "member" }>;
export type UnprovenConnection = Exclude<Connection, MemberConnection>;

export function connectionOf(socket: WebSocket) {
  return connectionSchema.parse(socket.deserializeAttachment());
}

export function keepConnection(socket: WebSocket, connection: Connection) {
  socket.serializeAttachment(connection);
}

export function tagOf<Kind extends KindOfAConnection>(
  kind: Kind,
  device: string,
) {
  return `${kind} ${device}` as const;
}
