import { runDurableObjectAlarm, runInDurableObject } from "cloudflare:test";
import { env } from "cloudflare:workers";
import { admissionOf } from "hanji-relay/admission";
import { Group } from "hanji-relay/group";
import { foundingBy, newDevice } from "hanji-relay/tests/devices";
import {
  askAt,
  askForAGroup,
  askTheObject,
  clientOf,
  connect,
  listedGroup,
  newAddress,
  prove,
  refusalOf,
  startTheClock,
} from "hanji-relay/tests/world";
import worker from "hanji-relay/worker";
import { afterEach, describe, expect, it, vi } from "vitest";

const SIGN_IN = "https://sign-in.example/groups";
const GROUP = "ab".repeat(32);

afterEach(() => {
  vi.restoreAllMocks();
});

function signInAnswers(answer: () => Promise<Response>) {
  return vi.spyOn(globalThis, "fetch").mockImplementation(answer);
}

function askWithASignIn(group: string, device: string) {
  return worker.fetch(
    new Request("https://relay.example/group", {
      headers: {
        upgrade: "websocket",
        "hanji-group": group,
        "hanji-device": device,
        "hanji-connection": "viewer",
        "cf-connecting-ip": newAddress(),
      },
    }),
    { ...env, SIGN_IN },
  );
}

async function unlistedGroup() {
  startTheClock();
  const founder = await newDevice("집 맥북");
  const founding = await foundingBy(founder, "personal");
  return { group: founding.identity, founder, statements: [founding] };
}

function keptBy(object: DurableObjectStub<Group>) {
  return runInDurableObject(object, async (_, { storage }) => ({
    entries: (await storage.list()).size,
    alarm: await storage.getAlarm(),
  }));
}

describe("the relay takes the groups that its operator listed", () => {
  it("and connects a member of a listed group", async () => {
    const world = await listedGroup("personal");
    const client = await connect(world, world.founder, "holder");
    expect(client.countOfArrived).toBe(0);
  });

  it("and refuses a group that is not on the list before it stores anything", async () => {
    const { group, founder } = await unlistedGroup();
    const response = await askForAGroup({ group, device: founder });
    expect(response.status).toBe(403);
    expect(refusalOf(response)).toBe("group not admitted");
    expect(await env.GROUPS.getByName(group).holdsARecord()).toBe(false);
  });

  it("and refuses a group that left the list at once, and then ends its connections and deletes its record", async () => {
    const { group, founder, statements } = await unlistedGroup();
    const caller = { group, device: founder };
    const client = clientOf(await askTheObject(caller));
    await prove(client, caller);
    await client.nextFrame();
    client.bring(statements);
    await client.nextFrame();
    await client.everyStatement();
    const object = env.GROUPS.getByName(group);
    expect(refusalOf(await askForAGroup(caller))).toBe("group not admitted");
    expect(await object.holdsARecord()).toBe(true);
    await runDurableObjectAlarm(object);
    expect((await client.ended).reason).toBe("group not admitted");
    expect(await keptBy(object)).toEqual({ entries: 0, alarm: null });
  });

  it("and looks at the list within ten minutes", async () => {
    const world = await listedGroup("personal");
    await connect(world, world.founder, "holder");
    const object = env.GROUPS.getByName(world.group);
    await runDurableObjectAlarm(object);
    const alarm = await runInDurableObject(object, (_, { storage }) =>
      storage.getAlarm(),
    );
    expect(alarm).toBe(Date.now() + 600_000);
  });
});

describe("the sign-in, where one is configured", () => {
  const settings = { LISTED_GROUPS: [GROUP], SIGN_IN };

  it("names the groups in the place of the list", async () => {
    signInAnswers(async () => Response.json({ groups: [GROUP] }));
    expect(await admissionOf(GROUP, { LISTED_GROUPS: [], SIGN_IN })).toBe(
      "admitted",
    );
    signInAnswers(async () => Response.json({ groups: [] }));
    expect(await admissionOf(GROUP, settings)).toBe("not admitted");
  });

  it("is asked for the groups and told nothing", async () => {
    const asked = signInAnswers(async () => Response.json({ groups: [] }));
    await admissionOf(GROUP, settings);
    expect(asked).toHaveBeenCalledTimes(1);
    const [address, options] = asked.mock.calls[0];
    expect(address).toBe(SIGN_IN);
    expect(Object.keys(options ?? {}).toSorted()).toEqual([
      "redirect",
      "signal",
    ]);
  });

  it.each([
    ["fails", () => Promise.reject(new Error("no answer"))],
    ["answers with a fault", async () => new Response("", { status: 503 })],
    ["answers with something else", async () => Response.json(["groups"])],
    ["answers with no JSON", async () => new Response("groups")],
    ["redirects", async () => Response.redirect("https://other.example/")],
  ])("gave no answer when it %s", async (_, answer) => {
    signInAnswers(answer);
    expect(await admissionOf(GROUP, settings)).toBe("not answered");
  });

  it("stops naming a group: the relay refuses it at once, and then ends its connections and deletes its record", async () => {
    const world = await listedGroup("personal");
    const { group, founder } = world;
    const client = await connect(world, founder, "holder");
    const object = env.GROUPS.getByName(group);
    signInAnswers(async () => Response.json({ groups: [group] }));
    const taken = await askWithASignIn(group, founder.identity);
    expect(taken.status).toBe(101);
    signInAnswers(async () => Response.json({ groups: [] }));
    const refused = await askWithASignIn(group, founder.identity);
    expect(refusalOf(refused)).toBe("group not admitted");
    expect(await object.holdsARecord()).toBe(true);
    await runInDurableObject(object, async (_, state) => {
      await new Group(state, { ...env, SIGN_IN }).alarm();
    });
    expect((await client.ended).reason).toBe("group not admitted");
    expect(client.countOfArrived).toBe(0);
    expect(await keptBy(object)).toEqual({ entries: 0, alarm: null });
  });

  it("does not answer: the relay goes on with a group that it holds, and takes no other", async () => {
    const held = await listedGroup("personal");
    await connect(held, held.founder, "holder");
    const other = await listedGroup("personal");
    signInAnswers(() => Promise.reject(new Error("no answer")));
    const taken = await askWithASignIn(held.group, held.founder.identity);
    expect(taken.status).toBe(101);
    const refused = await askWithASignIn(other.group, other.founder.identity);
    expect(refusalOf(refused)).toBe("group not admitted");
  });
});

describe("a request that is not valid is refused", () => {
  const headers = {
    "hanji-group": GROUP,
    "hanji-device": GROUP,
    "hanji-connection": "holder",
  };

  it.each([
    ["to another path", "/", headers],
    ["with an identity in its address", `/group?group=${GROUP}`, headers],
    ["without an upgrade", "/group", { ...headers, upgrade: "" }],
    ["of another kind", "/group", { ...headers, "hanji-connection": "app" }],
    ["with a short group", "/group", { ...headers, "hanji-group": "ab" }],
    ["with a short device", "/group", { ...headers, "hanji-device": "ab" }],
    ["to a room of three digits", "/room", { "hanji-room": "123" }],
    [
      "to a room with a ticket that is none",
      "/room",
      { "hanji-room": "1234", "hanji-ticket": "ab" },
    ],
  ])("%s", async (_, path, given) => {
    const response = await askAt(path, given);
    expect(response.status).toBe(400);
    expect(refusalOf(response)).toBe("request not valid");
  });
});
