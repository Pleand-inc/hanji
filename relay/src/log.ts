import { plain } from "code-checks/values/kind";
import {
  type CountOfRefusals,
  countOfRefusals,
} from "hanji-relay/kinds-of-numbers";

const NO_REFUSAL = countOfRefusals.of(0);

const counts = new Map<string, CountOfRefusals>();

export function countRefusal(reason: string) {
  const count = countOfRefusals.of(plain(counts.get(reason) ?? NO_REFUSAL) + 1);
  counts.set(reason, count);
  console.log(JSON.stringify({ reason, count }));
}
