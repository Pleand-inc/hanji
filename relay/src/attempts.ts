import { plain } from "code-checks/values/kind";
import {
  type CountOfAttempts,
  countOfAttempts,
} from "hanji-relay/kinds-of-numbers";
import { isWithin, MINUTE, type Moment } from "hanji-relay/moments";

type Bound = { atATime: CountOfAttempts; aMinute: CountOfAttempts };

const BOUND_OF_A_GROUP = {
  atATime: countOfAttempts.of(8),
  aMinute: countOfAttempts.of(60),
} satisfies Bound;

function halfOf(count: CountOfAttempts) {
  return countOfAttempts.of(plain(count) / 2);
}

const BOUND_OF_AN_ADDRESS = {
  atATime: halfOf(BOUND_OF_A_GROUP.atATime),
  aMinute: halfOf(BOUND_OF_A_GROUP.aMinute),
} satisfies Bound;

export type Attempt = { address?: string; at: Moment };

interface NotedAttempt extends Attempt {
  isConnected: boolean;
}

function isWithinAMinute({ at }: Attempt, now: Moment) {
  return isWithin(MINUTE, { from: at, to: now });
}

export class Attempts<Connection extends object> {
  readonly #attempts = new Map<Connection, NotedAttempt>();

  takesAnother({ address, at: now }: Attempt) {
    const attempts = [...this.#attempts.values()];
    const isBelow = (noted: readonly NotedAttempt[], bound: Bound) =>
      noted.filter(({ isConnected }) => isConnected).length <
        plain(bound.atATime) &&
      noted.filter((one) => isWithinAMinute(one, now)).length <
        plain(bound.aMinute);
    return (
      isBelow(attempts, BOUND_OF_A_GROUP) &&
      isBelow(
        attempts.filter((one) => one.address === address),
        BOUND_OF_AN_ADDRESS,
      )
    );
  }

  note(connection: Connection, { address, at }: Attempt) {
    for (const [other, noted] of this.#attempts)
      if (!noted.isConnected && !isWithinAMinute(noted, at))
        this.#attempts.delete(other);
    this.#attempts.set(connection, { address, at, isConnected: true });
  }

  proved(connection: Connection) {
    this.#attempts.delete(connection);
  }

  left(connection: Connection) {
    const noted = this.#attempts.get(connection);
    if (noted !== undefined) noted.isConnected = false;
  }

  get isEmpty() {
    return this.#attempts.size === 0;
  }
}
