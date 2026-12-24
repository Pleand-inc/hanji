import { plain } from "code-checks/values/kind";
import type { OpenedRoom } from "hanji-relay/envelope";
import { type DrawnNumber, drawnNumber } from "hanji-relay/kinds-of-numbers";

const ROOMS = 10_000;
const DRAWS_THAT_GIVE_EACH_ROOM_AS_OFTEN = 60_000;
const MOST_DRAWS = 50;
const BYTES_OF_A_TICKET = 32;

type Rooms = Cloudflare.Env["ROOMS"];

export function digitsOf(draw: DrawnNumber) {
  const drawn = plain(draw);
  return drawn < DRAWS_THAT_GIVE_EACH_ROOM_AS_OFTEN
    ? String(drawn % ROOMS).padStart(4, "0")
    : undefined;
}

export async function openAFreeRoom(rooms: Rooms) {
  const ticket = crypto
    .getRandomValues(new Uint8Array(BYTES_OF_A_TICKET))
    .toHex();
  for (const draw of crypto.getRandomValues(new Uint16Array(MOST_DRAWS))) {
    const digits = digitsOf(drawnNumber.of(draw));
    if (
      digits !== undefined &&
      (await rooms.getByName(digits).openWith(ticket))
    )
      return { digits, ticket } satisfies OpenedRoom;
  }
  return undefined;
}

export async function endRoom(rooms: Rooms, { digits, ticket }: OpenedRoom) {
  await rooms.getByName(digits).endOf(ticket);
}
