import { identitySchema } from "hanji-relay/doors";
import * as z from "zod";

const MILLISECONDS_OF_THE_SIGN_IN = 3_000;

const groupsSchema = z.array(identitySchema);

const settingsSchema = z.object({
  LISTED_GROUPS: groupsSchema,
  SIGN_IN: z.url().optional(),
});

const answerSchema = z.object({ groups: groupsSchema });

export type Settings = z.input<typeof settingsSchema>;

async function groupsOfTheSignIn(address: string) {
  try {
    const answer = await fetch(address, {
      redirect: "manual",
      signal: AbortSignal.timeout(MILLISECONDS_OF_THE_SIGN_IN),
    });
    if (!answer.ok) return undefined;
    return answerSchema.safeParse(await answer.json()).data?.groups;
  } catch {
    return undefined;
  }
}

export async function admissionOf(group: string, settings: Settings) {
  const { LISTED_GROUPS, SIGN_IN } = settingsSchema.parse(settings);
  const groups =
    SIGN_IN === undefined ? LISTED_GROUPS : await groupsOfTheSignIn(SIGN_IN);
  if (groups === undefined) return "not answered";
  return groups.includes(group) ? "admitted" : "not admitted";
}
