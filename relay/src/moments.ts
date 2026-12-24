import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { whole } from "code-checks/values/sets";
import {
  type Milliseconds,
  millisecondsOfMinutes,
  minutes,
} from "code-checks/values/time";

export const MINUTE = millisecondsOfMinutes(minutes.of(1));

export const moment = kindOf(["moment"], whole);

export type Moment = Kind<typeof moment>;

export function momentNow() {
  return moment.of(Date.now());
}

export function momentAfter(length: Milliseconds, start: Moment) {
  return moment.of(plain(start) + plain(length));
}

export function isWithin(
  length: Milliseconds,
  { from, to }: { from: Moment; to: Moment },
) {
  return plain(to) - plain(from) < plain(length);
}
