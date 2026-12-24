import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { versions } from "node:process";

import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { count } from "code-checks/values/sets";

const VERSION_OF_UNICODE = "18.0";
const CODE_POINTS = 0x11_00_00;
const TABLE = join(import.meta.dirname, "symbols.rs");
const SYMBOL = /^\p{S}$/u;

const CODE_POINT = kindOf(["codePoint"], {
  names: count.names,
  holds: (value) => count.holds(value) && value < CODE_POINTS,
});

type CodePoint = Kind<typeof CODE_POINT>;

function rangesOfTheSymbols() {
  const starts = new Array<CodePoint>();
  const ends = new Array<CodePoint>();
  let isInARange = false;
  for (let codePoint = 0; codePoint < CODE_POINTS; codePoint += 1) {
    const isASymbol = SYMBOL.test(String.fromCodePoint(codePoint));
    if (isASymbol && !isInARange) {
      starts.push(CODE_POINT.of(codePoint));
    }
    if (!isASymbol && isInARange) {
      ends.push(CODE_POINT.of(codePoint - 1));
    }
    isInARange = isASymbol;
  }
  return starts.map((start, place) => ({ start, end: ends[place] ?? start }));
}

function asRust(codePoint: CodePoint) {
  return `'\\u{${plain(codePoint).toString(16).toUpperCase()}}'` as const;
}

function tableAsRust() {
  const ranges = rangesOfTheSymbols();
  const rows = ranges.map(
    ({ start, end }) => `(${asRust(start)}, ${asRust(end)})` as const,
  );
  return `pub static SYMBOLS: [(char, char); ${ranges.length}] = [${rows.join(", ")}];
` as const;
}

function format(file: string) {
  const formatted = spawnSync("rustfmt", ["--edition", "2024", file], {
    encoding: "utf8",
  });
  if (formatted.status !== 0) {
    throw new Error(`rustfmt failed\n${formatted.stderr}`);
  }
}

if (versions.unicode !== VERSION_OF_UNICODE) {
  throw new Error(`this Node has Unicode ${versions.unicode}`);
}
writeFileSync(TABLE, tableAsRust());
format(TABLE);
