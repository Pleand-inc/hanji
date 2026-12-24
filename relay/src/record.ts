import { Judgement, type Reached, reachedBy } from "hanji-relay/judgement";
import {
  type Founding,
  inTheOrderOfTime,
  isStatementSignedBy,
  type Statement,
  type StatementWith,
} from "hanji-relay/statement";

export const MOST_STATEMENTS = 1_024;

const MOST_STATEMENTS_THAT_REMOVE_NOTHING = 768;
const THE_FOUNDING = 1;

type Waiting = { statement: Statement; signatureHolds: boolean };

function founds(statement: Statement): statement is StatementWith<Founding> {
  return statement.body.kind === "founding";
}

function isOfAnUnknownKind({ body }: Statement) {
  return body.kind === "unknown";
}

export function isRemovalBy(device: string, { signer, body }: Statement) {
  return body.kind === "removal" && signer === device;
}

function holdsADeviceUp({ body }: Statement) {
  return body.kind === "unknown" && !body.mayGoOnWithoutIt;
}

function thoseThatHoldADeviceUpFirst(one: Statement, other: Statement) {
  return (
    Number(holdsADeviceUp(other)) - Number(holdsADeviceUp(one)) ||
    inTheOrderOfTime(one, other)
  );
}

function partOfTheRecord(statements: readonly Statement[]) {
  const ordered = statements.toSorted(inTheOrderOfTime);
  const removals = ordered
    .filter(({ body }) => body.kind === "removal")
    .slice(0, MOST_STATEMENTS - THE_FOUNDING);
  const others = ordered
    .filter(({ body }) => body.kind !== "removal")
    .slice(
      0,
      Math.min(
        MOST_STATEMENTS - THE_FOUNDING - removals.length,
        MOST_STATEMENTS_THAT_REMOVE_NOTHING,
      ),
    );
  return [...others, ...removals];
}

async function lookAt(one: Waiting, known: Reached, key?: CryptoKey) {
  if (key === undefined) return "waits";
  one.signatureHolds ||= await isStatementSignedBy(one.statement, key);
  if (!one.signatureHolds) return "drops";
  if (known.maySign(one.statement)) return "takes";
  return known.maySignLater(one.statement) ? "waits" : "drops";
}

export class GroupRecord {
  readonly #founded: StatementWith<Founding>;
  #statements: Statement[];
  #ofUnknownKinds: Statement[];
  #waiting = new Array<Waiting>();
  #judgement: Judgement;

  private constructor(
    founded: StatementWith<Founding>,
    others: readonly Statement[],
  ) {
    this.#founded = founded;
    this.#statements = others.filter((one) => !isOfAnUnknownKind(one));
    this.#ofUnknownKinds = others.filter(isOfAnUnknownKind);
    this.#judgement = new Judgement(founded, this.#statements);
  }

  static async foundedAmong(group: string, statements: readonly Statement[]) {
    const founded = statements
      .filter(founds)
      .find(({ identity }) => identity === group);
    if (
      founded === undefined ||
      !(await isStatementSignedBy(founded, founded.body.founder.approval))
    )
      return undefined;
    return new GroupRecord(founded, []);
  }

  static ofCheckedStatements(statements: readonly Statement[]) {
    const founded = statements.find(founds);
    return (
      founded &&
      new GroupRecord(
        founded,
        statements.filter((one) => !founds(one)),
      )
    );
  }

  get group() {
    return this.#founded.identity;
  }

  get statements() {
    return [this.#founded, ...this.#statements, ...this.#ofUnknownKinds];
  }

  get countOfWaiting() {
    return this.#waiting.length;
  }

  get judgement() {
    return this.#judgement;
  }

  removalsOfOrBy(device: string) {
    return this.#statements.filter(
      (statement) =>
        isRemovalBy(device, statement) ||
        (statement.body.kind === "removal" && statement.body.device === device),
    );
  }

  async take(arriving: readonly Statement[]) {
    const before = this.#identities();
    this.#letWait(arriving);
    await this.#lookAgainUntilNothingMoves();
    this.#keepTheBounds();
    this.#statements = this.#statements.toSorted(inTheOrderOfTime);
    this.#judgement = new Judgement(this.#founded, this.#statements);
    return this.statements.filter(({ identity }) => !before.has(identity));
  }

  #identities() {
    return new Set(this.statements.map(({ identity }) => identity));
  }

  #letWait(arriving: readonly Statement[]) {
    const held = this.#identities();
    for (const { statement } of this.#waiting) held.add(statement.identity);
    for (const statement of arriving) {
      if (
        statement.group !== this.#founded.group ||
        held.has(statement.identity)
      )
        continue;
      held.add(statement.identity);
      this.#waiting.push({ statement, signatureHolds: false });
    }
  }

  async #lookAgainUntilNothingMoves() {
    let countBefore = -1;
    while (this.#waiting.length !== countBefore) {
      countBefore = this.#waiting.length;
      const known = reachedBy(this.#founded.body, this.#statements);
      const keys = this.#approvalKeys();
      const stillWaiting = new Array<Waiting>();
      for (const one of this.#waiting) {
        const look = await lookAt(one, known, keys.get(one.statement.signer));
        if (look === "waits") stillWaiting.push(one);
        if (look === "takes") this.#hold(one.statement);
      }
      this.#waiting = stillWaiting;
    }
  }

  #hold(statement: Statement) {
    if (isOfAnUnknownKind(statement)) this.#ofUnknownKinds.push(statement);
    else this.#statements.push(statement);
  }

  #approvalKeys() {
    const { founder } = this.#founded.body;
    const keys = new Map([[founder.identity, founder.approval]]);
    for (const { body } of this.#statements)
      if (body.kind === "approval")
        keys.set(body.approved.identity, body.approved.approval);
    return keys;
  }

  #keepTheBounds() {
    let countBefore = -1;
    while (this.#statements.length !== countBefore) {
      countBefore = this.#statements.length;
      const kept = partOfTheRecord(this.#statements);
      if (kept.length < countBefore) this.#keepThoseWithASigner(kept);
    }
    const room = MOST_STATEMENTS - THE_FOUNDING - this.#statements.length;
    this.#ofUnknownKinds = this.#ofUnknownKinds
      .toSorted(thoseThatHoldADeviceUpFirst)
      .slice(0, Math.max(room, 1));
    const roomToWait = Math.max(room - this.#ofUnknownKinds.length, 0);
    this.#waiting = this.#waiting.slice(
      Math.max(this.#waiting.length - roomToWait, 0),
    );
  }

  #keepThoseWithASigner(kept: readonly Statement[]) {
    const known = reachedBy(this.#founded.body, kept);
    this.#statements = kept.filter((statement) => known.maySign(statement));
    for (const statement of kept)
      if (!known.maySign(statement))
        this.#waiting.push({ statement, signatureHolds: true });
  }
}
