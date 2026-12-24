import {
  type Founding,
  inTheOrderOfTime,
  type PlaceInTime,
  type Removal,
  type Statement,
  type StatementWith,
} from "hanji-relay/statement";

const MOST_MEMBERS = 64;
const SECONDS_OF_A_PLACE = 7_776_000n;
const AFTER_EVERY_STATEMENT = 2n ** 64n - 1n;
const BEFORE_EVERY_STATEMENT = -1n;

type Removals = Map<string, Set<string>>;

export class Reached {
  readonly groupKind: Founding["groupKind"];
  readonly #devices: Set<string>;
  readonly #administrators: Set<string>;

  constructor({ groupKind, founder }: Founding) {
    this.groupKind = groupKind;
    this.#devices = new Set([founder.identity]);
    this.#administrators = new Set(
      groupKind === "organisation" ? [founder.identity] : [],
    );
  }

  holds(device: string) {
    return this.#devices.has(device);
  }

  isAdministrator(device: string) {
    return this.holds(device) && this.#administrators.has(device);
  }

  maySign({ signer, body }: Statement) {
    switch (body.kind) {
      case "founding":
        return false;
      case "approval":
        return this.#mayDecide(signer);
      case "administrator":
      case "renewal":
        return this.isAdministrator(signer);
      case "removal":
        return (
          this.#mayDecide(signer) ||
          (body.device === signer && this.holds(signer))
        );
      case "unknown":
        return this.holds(signer);
      default:
        throw new TypeError("no kind of statement", {
          cause: body satisfies never,
        });
    }
  }

  maySignLater({ signer }: Statement) {
    return this.groupKind === "organisation" || !this.holds(signer);
  }

  counts(statement: Statement, removals: Removals) {
    const kept = removals.get(statement.signer);
    return (
      this.maySign(statement) &&
      (kept === undefined || kept.has(statement.identity))
    );
  }

  growBy({ body }: Statement) {
    const before = this.#devices.size + this.#administrators.size;
    if (body.kind === "approval") {
      this.#devices.add(body.approved.identity);
      if (body.administrator && this.groupKind === "organisation")
        this.#administrators.add(body.approved.identity);
    }
    if (body.kind === "administrator") this.#administrators.add(body.device);
    return this.#devices.size + this.#administrators.size > before;
  }

  #mayDecide(device: string) {
    return this.groupKind === "personal"
      ? this.holds(device)
      : this.isAdministrator(device);
  }
}

export function reachedBy(
  founding: Founding,
  statements: readonly Statement[],
  removals: Removals = new Map(),
) {
  const reached = new Reached(founding);
  let hasGrown = true;
  while (hasGrown) {
    hasGrown = false;
    for (const statement of statements)
      if (reached.counts(statement, removals) && reached.growBy(statement))
        hasGrown = true;
  }
  return reached;
}

function narrow(removals: Removals, { device, kept }: Removal) {
  const before = removals.get(device);
  removals.set(
    device,
    new Set(before ? kept.filter((statement) => before.has(statement)) : kept),
  );
}

function removalsAmong(statements: readonly Statement[], known: Reached) {
  const removals = new Map<string, Set<string>>();
  for (const statement of statements)
    if (statement.body.kind === "removal" && known.maySign(statement))
      narrow(removals, statement.body);
  return removals;
}

type Place = { order: PlaceInTime; heldFrom: bigint };

class Places {
  readonly #places = new Map<string, Place>();

  constructor(founded: StatementWith<Founding>) {
    this.#places.set(founded.body.founder.identity, {
      order: { signedAt: BEFORE_EVERY_STATEMENT, identity: founded.identity },
      heldFrom: founded.signedAt,
    });
  }

  heldFrom(device: string) {
    return this.#places.get(device)?.heldFrom;
  }

  devicesInOrder() {
    return [...this.#places]
      .toSorted(([, one], [, other]) =>
        inTheOrderOfTime(one.order, other.order),
      )
      .map(([device]) => device);
  }

  holdBy({ identity, signedAt, body }: Statement) {
    if (body.kind === "approval")
      this.#hold(body.approved.identity, {
        order: { signedAt, identity },
        heldFrom: signedAt,
      });
    if (body.kind === "renewal")
      for (const device of body.devices)
        this.#hold(device, {
          order: { signedAt: AFTER_EVERY_STATEMENT, identity },
          heldFrom: signedAt,
        });
  }

  #hold(device: string, { order, heldFrom }: Place) {
    const before = this.#places.get(device);
    const isEarlier =
      before === undefined || inTheOrderOfTime(order, before.order) < 0;
    this.#places.set(device, {
      order: isEarlier ? order : before.order,
      heldFrom:
        before === undefined || heldFrom > before.heldFrom
          ? heldFrom
          : before.heldFrom,
    });
  }
}

export class Judgement {
  readonly #known: Reached;
  readonly #approved: Reached;
  readonly #removals: Removals;
  readonly #places: Places;
  #newestOfAnAdministrator: bigint;

  constructor(
    founded: StatementWith<Founding>,
    statements: readonly Statement[],
  ) {
    this.#known = reachedBy(founded.body, statements);
    this.#removals = removalsAmong(statements, this.#known);
    this.#approved = reachedBy(founded.body, statements, this.#removals);
    this.#places = new Places(founded);
    this.#newestOfAnAdministrator = founded.signedAt;
    for (const statement of statements)
      if (this.#countsForTheTime(statement)) {
        if (statement.signedAt > this.#newestOfAnAdministrator)
          this.#newestOfAnAdministrator = statement.signedAt;
        this.#places.holdBy(statement);
      }
  }

  standingAt(device: string, now: bigint) {
    if (this.#removals.has(device)) return "removed";
    if (!this.#known.holds(device)) return "stranger";
    if (!this.#approved.holds(device)) return "no longer approved";
    if (!this.#holdsAPlace(device, now)) return "place ended";
    return this.membersAt(now).includes(device) ? "member" : "beyond the bound";
  }

  endOfThePlaceOf(device: string) {
    const heldFrom = this.#places.heldFrom(device);
    if (
      heldFrom === undefined ||
      this.#approved.groupKind === "personal" ||
      this.#approved.isAdministrator(device)
    )
      return undefined;
    return heldFrom + SECONDS_OF_A_PLACE;
  }

  membersAt(now: bigint) {
    return this.#places
      .devicesInOrder()
      .filter((device) => this.#holdsAPlace(device, now))
      .slice(0, MOST_MEMBERS);
  }

  #countsForTheTime(statement: Statement) {
    return statement.body.kind === "removal"
      ? this.#known.maySign(statement) &&
          this.#known.isAdministrator(statement.signer)
      : this.#approved.counts(statement, this.#removals);
  }

  #holdsAPlace(device: string, now: bigint) {
    const end = this.endOfThePlaceOf(device);
    const moment =
      now > this.#newestOfAnAdministrator ? now : this.#newestOfAnAdministrator;
    return (
      this.#approved.holds(device) &&
      !this.#removals.has(device) &&
      (end === undefined || moment < end)
    );
  }
}
