import { plain } from "code-checks/values/kind";
import {
  type LengthInBytes,
  lengthInBytes,
  type NumberOfTwoBytes,
  numberOfTwoBytes,
} from "hanji-relay/kinds-of-numbers";

const ONE_BYTE = lengthInBytes.of(1);
const TWO_BYTES = lengthInBytes.of(2);
const EIGHT_BYTES = lengthInBytes.of(8);
const BYTES_OF_AN_IDENTITY = lengthInBytes.of(32);

export class Unreadable extends Error {}

export function joined(parts: readonly Uint8Array[]) {
  const whole = new Uint8Array(
    parts.reduce((length, part) => length + part.length, 0),
  );
  let place = 0;
  for (const part of parts) {
    whole.set(part, place);
    place += part.length;
  }
  return whole;
}

export function inTwoBytes(value: NumberOfTwoBytes) {
  const written = plain(value);
  return new Uint8Array([written >> 8, written & 0xff]);
}

export function withItsLength(bytes: Uint8Array) {
  return joined([inTwoBytes(numberOfTwoBytes.of(bytes.length)), bytes]);
}

export class Reader {
  readonly #bytes: Uint8Array;
  #place = 0;

  constructor(bytes: Uint8Array) {
    this.#bytes = bytes;
  }

  take(length: LengthInBytes) {
    const end = this.#place + plain(length);
    if (end > this.#bytes.length)
      throw new Unreadable("ends before its last part");
    const taken = this.#bytes.slice(this.#place, end);
    this.#place = end;
    return taken;
  }

  byte() {
    return this.take(ONE_BYTE)[0];
  }

  yesOrNo() {
    const byte = this.byte();
    if (byte > 1) throw new Unreadable(`${byte} stands for nothing here`);
    return byte === 1;
  }

  twoBytes() {
    const [high, low] = this.take(TWO_BYTES);
    return high * 256 + low;
  }

  eightBytes() {
    return new DataView(this.take(EIGHT_BYTES).buffer).getBigUint64(0);
  }

  counted() {
    return this.take(lengthInBytes.of(this.twoBytes()));
  }

  identity() {
    return this.take(BYTES_OF_AN_IDENTITY).toHex();
  }

  rest() {
    return this.take(lengthInBytes.of(this.#bytes.length - this.#place));
  }

  isAtTheEnd() {
    return this.#place === this.#bytes.length;
  }

  end() {
    if (!this.isAtTheEnd()) throw new Unreadable("goes on after its last part");
  }
}
