import * as z from "zod";

export const identitySchema = z
  .string()
  .toLowerCase()
  .regex(/^[0-9a-f]{64}$/);

export const kindSchema = z.enum(["holder", "viewer"]);

export type KindOfAConnection = z.infer<typeof kindSchema>;

const addressSchema = z.string().optional();

const doorOfAGroupSchema = z
  .object({
    "hanji-group": identitySchema,
    "hanji-device": identitySchema,
    "hanji-connection": kindSchema,
    "cf-connecting-ip": addressSchema,
  })
  .transform((headers) => ({
    group: headers["hanji-group"],
    device: headers["hanji-device"],
    kind: headers["hanji-connection"],
    address: headers["cf-connecting-ip"],
  }));

const doorOfARoomSchema = z
  .object({
    "hanji-room": z.string().regex(/^[0-9]{4}$/),
    "hanji-ticket": identitySchema.optional(),
    "cf-connecting-ip": addressSchema,
  })
  .transform((headers) => ({
    digits: headers["hanji-room"],
    ticket: headers["hanji-ticket"],
    address: headers["cf-connecting-ip"],
  }));

export type DoorOfAGroup = z.infer<typeof doorOfAGroupSchema>;

export function doorOfAGroup({ headers }: Request) {
  return doorOfAGroupSchema.safeParse(Object.fromEntries(headers)).data;
}

export function doorOfARoom({ headers }: Request) {
  return doorOfARoomSchema.safeParse(Object.fromEntries(headers)).data;
}
