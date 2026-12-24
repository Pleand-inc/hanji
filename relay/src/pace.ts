import { milliseconds } from "code-checks/values/time";
import { isWithin, type Moment } from "hanji-relay/moments";

const MOST_FRAMES_WITHIN_A_SECOND = 200;
const SECOND = milliseconds.of(1_000);

export class Pace {
  readonly #times = new Array<Moment>();

  takes(now: Moment) {
    this.#times.push(now);
    if (this.#times.length <= MOST_FRAMES_WITHIN_A_SECOND) return true;
    const before = this.#times.shift() ?? now;
    return !isWithin(SECOND, { from: before, to: now });
  }
}

export class Paces {
  readonly #paces = new Map<WebSocket, Pace>();

  takes(socket: WebSocket, now: Moment) {
    const pace = this.#paces.get(socket) ?? new Pace();
    this.#paces.set(socket, pace);
    return pace.takes(now);
  }

  forget(socket: WebSocket) {
    this.#paces.delete(socket);
  }
}
