import { type Kind, kindOf } from "code-checks/values/kind";
import { count, type SetOf } from "code-checks/values/sets";

const LAST_NUMBER_OF_ONE_BYTE = 0xff;
const LAST_NUMBER_OF_TWO_BYTES = 0xff_ff;

const oneByte = {
  names: count.names,
  holds: (value) => count.holds(value) && value <= LAST_NUMBER_OF_ONE_BYTE,
} satisfies SetOf<"whole" | "fromZero">;

const twoBytes = {
  names: count.names,
  holds: (value) => count.holds(value) && value <= LAST_NUMBER_OF_TWO_BYTES,
} satisfies SetOf<"whole" | "fromZero">;

export const lengthInBytes = kindOf(["lengthInBytes"], count);

export type LengthInBytes = Kind<typeof lengthInBytes>;

export const numberOfTwoBytes = kindOf(["numberOfTwoBytes"], twoBytes);

export type NumberOfTwoBytes = Kind<typeof numberOfTwoBytes>;

export const kindOfAStatement = kindOf(["kindOfAStatement"], oneByte);

export type KindOfAStatement = Kind<typeof kindOfAStatement>;

export const drawnNumber = kindOf(["drawnNumber"], twoBytes);

export type DrawnNumber = Kind<typeof drawnNumber>;

export const countOfAttempts = kindOf(["countOfAttempts"], count);

export type CountOfAttempts = Kind<typeof countOfAttempts>;

export const countOfIdentities = kindOf(["countOfIdentities"], count);

export type CountOfIdentities = Kind<typeof countOfIdentities>;

export const countOfRefusals = kindOf(["countOfRefusals"], count);

export type CountOfRefusals = Kind<typeof countOfRefusals>;
