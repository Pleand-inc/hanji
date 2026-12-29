import { existsSync, rmSync } from "node:fs";

import { type Command, outputOf } from "hanji-bundle/command";
import { NAME_OF_THE_CERTIFICATE, SECURITY } from "hanji-bundle/signing";
import { IDENTITY, write } from "hanji-bundle/world-of-a-test";

export const KEYCHAIN_OF_THE_COMPUTER = "/Library/of-the-test.keychain-db";

export class KeychainsOfATest {
  readonly started = new Array<Command>();
  list = [KEYCHAIN_OF_THE_COMPUTER];
  identitiesOfTheComputer = new Array<string>();
  private readonly identities = new Map<string, string>();

  readonly start = (command: Command) => {
    this.started.push(command);
    return command.program === SECURITY
      ? this.answerOfSecurity(command.words)
      : outputOf(command);
  };

  wordsOf(action: string) {
    return this.started
      .filter(({ program }) => program === SECURITY)
      .map(({ words }) => words)
      .filter(([first]) => first === action);
  }

  private answerOfSecurity(words: string[]) {
    const last = words.at(-1) ?? "";
    switch (words[0]) {
      case "list-keychains":
        return this.listed(words);
      case "create-keychain":
        write(last, "a keychain");
        return "";
      case "delete-keychain":
        rmSync(last);
        this.identities.delete(last);
        this.list = this.list.filter((place) => place !== last);
        return "";
      case "import":
        return this.imported(words);
      case "find-identity":
        return this.identitiesListed();
      default:
        return "";
    }
  }

  private listed(words: string[]) {
    const place = words.indexOf("-s");
    if (place !== -1) {
      this.list = words.slice(place + 1);
      return "";
    }
    return this.list.map((keychain) => `    "${keychain}"\n` as const).join("");
  }

  private imported(words: string[]) {
    const [, file = ""] = words;
    if (!existsSync(file)) {
      throw new Error(`${file} is not there`);
    }
    this.identities.set(words[words.indexOf("-k") + 1] ?? "", IDENTITY);
    return "";
  }

  private identitiesListed() {
    const found = [
      ...this.identitiesOfTheComputer,
      ...this.list.flatMap((place) => this.identities.get(place) ?? []),
    ];
    return found
      .map(
        (identity, place) =>
          `  ${place + 1}) ${identity} "${NAME_OF_THE_CERTIFICATE}" (CSSMERR_TP_NOT_TRUSTED)\n` as const,
      )
      .join("");
  }
}
