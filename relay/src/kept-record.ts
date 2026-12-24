import { GroupRecord } from "hanji-relay/record";
import { readableAmong, type Statement } from "hanji-relay/statement";
import * as z from "zod";

const bytesSchema = z.instanceof(Uint8Array);

const PREFIX = "statement ";

function keyOf({ identity }: Statement) {
  return `${PREFIX}${identity}` as const;
}

export class KeptRecord {
  readonly #storage: DurableObjectStorage;
  #record: Promise<GroupRecord | undefined> | undefined;

  constructor(storage: DurableObjectStorage) {
    this.#storage = storage;
  }

  get isThere() {
    return this.#entries().length > 0;
  }

  async read() {
    this.#record ??= this.#readKept();
    return await this.#record;
  }

  async take(group: string, statements: readonly Statement[]) {
    const record =
      (await this.read()) ??
      (await GroupRecord.foundedAmong(group, statements));
    if (record === undefined) return [];
    const taken = await record.take(statements);
    this.#record = Promise.resolve(record);
    this.#write(record.statements);
    return taken;
  }

  async delete() {
    this.#record = Promise.resolve(undefined);
    await this.#storage.deleteAlarm();
    await this.#storage.deleteAll();
  }

  #entries() {
    return [...this.#storage.kv.list({ prefix: PREFIX })];
  }

  async #readKept() {
    const parts = this.#entries().map(([, bytes]) => bytesSchema.parse(bytes));
    return GroupRecord.ofCheckedStatements(await readableAmong(parts));
  }

  #write(statements: readonly Statement[]) {
    const before = new Set(this.#entries().map(([key]) => key));
    const keys = new Set<string>(statements.map(keyOf));
    for (const statement of statements)
      if (!before.has(keyOf(statement)))
        this.#storage.kv.put(keyOf(statement), statement.bytes);
    for (const key of before.difference(keys)) this.#storage.kv.delete(key);
  }
}
