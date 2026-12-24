import { DurableObject } from "cloudflare:workers";
import { isWithin, MINUTE, type Moment, momentNow } from "hanji-relay/moments";
import { Wakefulness } from "hanji-relay/wakefulness";

const MOST_ENTRIES_A_MINUTE = 10;

export class Entrance extends DurableObject {
  readonly #wakefulness = new Wakefulness();
  #entries = new Array<Moment>();

  takesAnother() {
    const now = momentNow();
    this.#entries = this.#entries.filter((at) =>
      isWithin(MINUTE, { from: at, to: now }),
    );
    if (this.#entries.length >= MOST_ENTRIES_A_MINUTE) return false;
    this.#entries.push(now);
    this.#wakefulness.keepFor(MINUTE);
    return true;
  }
}
