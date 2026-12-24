import { admissionOf } from "hanji-relay/admission";
import { doorOfAGroup, doorOfARoom } from "hanji-relay/doors";
import { refusedAtTheDoor } from "hanji-relay/refusals";

export { Entrance } from "hanji-relay/entrance";
export { Group } from "hanji-relay/group";
export { Room } from "hanji-relay/room";

async function enterAGroup(request: Request, env: Cloudflare.Env) {
  const door = doorOfAGroup(request);
  if (door === undefined) return refusedAtTheDoor("request not valid");
  const admission = await admissionOf(door.group, env);
  if (admission === "not admitted")
    return refusedAtTheDoor("group not admitted");
  const group = env.GROUPS.getByName(door.group);
  if (admission === "not answered" && !(await group.holdsARecord()))
    return refusedAtTheDoor("group not admitted");
  return await group.fetch(request);
}

async function nameOfTheEntranceFor(address: string) {
  const digest = await crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(address),
  );
  return new Uint8Array(digest).toHex();
}

async function enterARoom(request: Request, env: Cloudflare.Env) {
  const door = doorOfARoom(request);
  if (door === undefined) return refusedAtTheDoor("request not valid");
  const entrance = env.ENTRANCES.getByName(
    await nameOfTheEntranceFor(door.address ?? ""),
  );
  if (!(await entrance.takesAnother()))
    return refusedAtTheDoor("too many attempts");
  return await env.ROOMS.getByName(door.digits).fetch(request);
}

export default {
  async fetch(request: Request, env: Cloudflare.Env) {
    const { pathname, search } = new URL(request.url);
    const upgrade = request.headers.get("upgrade")?.toLowerCase();
    if (upgrade !== "websocket" || search !== "")
      return refusedAtTheDoor("request not valid");
    if (pathname === "/group") return await enterAGroup(request, env);
    if (pathname === "/room") return await enterARoom(request, env);
    return refusedAtTheDoor("request not valid");
  },
} satisfies ExportedHandler<Cloudflare.Env>;
