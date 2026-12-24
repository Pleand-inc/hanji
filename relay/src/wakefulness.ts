import { plain } from "code-checks/values/kind";
import type { Milliseconds } from "code-checks/values/time";

export class Wakefulness {
  #timer: ReturnType<typeof setTimeout> | null = null;

  keepFor(length: Milliseconds) {
    this.end();
    this.#timer = setTimeout(() => {
      this.#timer = null;
    }, plain(length));
  }

  end() {
    clearTimeout(this.#timer);
    this.#timer = null;
  }
}
