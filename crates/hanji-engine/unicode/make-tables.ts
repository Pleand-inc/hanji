import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { type Place, place } from "code-checks/values/places";
import { count } from "code-checks/values/sets";

const VERSION = "18.0.0";
const CODE_POINTS = 0x11_00_00;
const CELLS_OF_A_BLOCK = 0x1_00;
const TABLES = join(import.meta.dirname, "../src/unicode/tables.rs");

const CODE_POINT = kindOf(["codePoint"], {
  names: count.names,
  holds: (value) => count.holds(value) && value < CODE_POINTS,
});

type CodePoint = Kind<typeof CODE_POINT>;

const BOUNDARIES = {
  CR: "CarriageReturn",
  LF: "LineFeed",
  Control: "Control",
  Extend: "Extend",
  ZWJ: "Joiner",
  SpacingMark: "SpacingMark",
  Prepend: "Prepend",
  L: "Leading",
  V: "Vowel",
  T: "Trailing",
  LV: "OpenSyllable",
  LVT: "ClosedSyllable",
  Regional_Indicator: "RegionalIndicator",
} as const;

const CONJUNCTS = {
  "InCB; Linker": "Linker",
  "InCB; Consonant": "Consonant",
  "InCB; Extend": "Extend",
} as const;

const WIDTHS = {
  A: "Narrow",
  F: "Wide",
  H: "Narrow",
  N: "Narrow",
  Na: "Narrow",
  W: "Wide",
} as const;

const RANGE =
  /^(?<first>[0-9A-F]{4,6})(?:\.\.(?<last>[0-9A-F]{4,6}))?\s*;\s*(?<value>[^#]*[^#\s])\s*(?:#.*)?$/u;
const SEQUENCE =
  /^(?<base>[0-9A-F]{4,6}) (?<selector>FE0[EF])\s*;\s*(?:text|emoji) style;/u;

function linesOf(file: string) {
  return readFileSync(join(import.meta.dirname, VERSION, file), "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "" && !line.startsWith("#"));
}

function partsOf(line: string, form: RegExp) {
  const parts = form.exec(line)?.groups;
  if (parts === undefined) {
    throw new Error(`a line has a form that is not known: ${line}`);
  }
  return parts;
}

function rangesOf(file: string) {
  return linesOf(file).map((line) => {
    const { first, last, value } = partsOf(line, RANGE);
    return {
      first: Number.parseInt(first, 16),
      last: Number.parseInt(last ?? first, 16),
      value,
    };
  });
}

type Range = ReturnType<typeof rangesOf>[number];

function nameIn<Name extends string>(
  names: Readonly<Record<string, Name>>,
  value: string,
) {
  if (!Object.hasOwn(names, value)) {
    throw new Error(`a value is not known: ${value}`);
  }
  return names[value];
}

function membersOf(ranges: Range[], value: string) {
  const members = new Set<CodePoint>();
  for (const range of ranges.filter((listed) => listed.value === value)) {
    for (let member = range.first; member <= range.last; member += 1) {
      members.add(CODE_POINT.of(member));
    }
  }
  if (members.size === 0) {
    throw new Error(`no code point is listed as ${value}`);
  }
  return members;
}

function namesOf<Name extends string>(
  ranges: Range[],
  names: Readonly<Record<string, Name>>,
) {
  const nameOfEach = new Map<CodePoint, Name>();
  for (const { first, last, value } of ranges) {
    const name = nameIn(names, value);
    for (let member = first; member <= last; member += 1) {
      nameOfEach.set(CODE_POINT.of(member), name);
    }
  }
  return nameOfEach;
}

type Selector = "FE0E" | "FE0F";

function basesOf(selector: Selector) {
  const bases = linesOf("emoji-variation-sequences.txt")
    .map((line) => partsOf(line, SEQUENCE))
    .filter((sequence) => sequence.selector === selector)
    .map((sequence) => CODE_POINT.of(Number.parseInt(sequence.base, 16)));
  return new Set(bases);
}

function basesOfBothSelectors() {
  const ofText = basesOf("FE0E");
  const ofEmoji = basesOf("FE0F");
  if (ofText.size === 0 || ofText.symmetricDifference(ofEmoji).size > 0) {
    throw new Error("the two selectors have different bases");
  }
  return ofEmoji;
}

function readFacts() {
  const derived = rangesOf("DerivedCoreProperties.txt");
  const emoji = rangesOf("emoji-data.txt");
  return {
    boundaries: namesOf(rangesOf("GraphemeBreakProperty.txt"), BOUNDARIES),
    conjuncts: namesOf(
      derived.filter((range) => range.value.startsWith("InCB;")),
      CONJUNCTS,
    ),
    widths: namesOf(rangesOf("EastAsianWidth.txt"), WIDTHS),
    emojiByDefault: membersOf(emoji, "Emoji_Presentation"),
    pictographs: membersOf(emoji, "Extended_Pictographic"),
    ignorable: membersOf(derived, "Default_Ignorable_Code_Point"),
    selectorBases: basesOfBothSelectors(),
  };
}

const facts = readFacts();

function widthOf(codePoint: CodePoint) {
  return facts.emojiByDefault.has(codePoint)
    ? "EmojiByDefault"
    : (facts.widths.get(codePoint) ?? "Narrow");
}

function factsAsRust(codePoint: CodePoint) {
  return `Facts {
    boundary: Boundary::${facts.boundaries.get(codePoint) ?? "Other"},
    conjunct: Conjunct::${facts.conjuncts.get(codePoint) ?? "Other"},
    width: Width::${widthOf(codePoint)},
    is_a_pictograph: ${facts.pictographs.has(codePoint)},
    is_ignorable: ${facts.ignorable.has(codePoint)},
    takes_a_selector: ${facts.selectorBases.has(codePoint)},
  }` as const;
}

function placeIn(places: Map<string, Place>, entry: string) {
  const placeOfTheEntry = places.get(entry) ?? place.of(places.size);
  places.set(entry, placeOfTheEntry);
  return placeOfTheEntry;
}

function tablesAsRust() {
  const kinds = new Map<string, Place>();
  const blocks = new Map<string, Place>();
  const blockOfEachRow = new Array<Place>();
  for (let start = 0; start < CODE_POINTS; start += CELLS_OF_A_BLOCK) {
    const block = Array.from({ length: CELLS_OF_A_BLOCK }, (_, cell) =>
      placeIn(kinds, factsAsRust(CODE_POINT.of(start + cell))),
    );
    blockOfEachRow.push(placeIn(blocks, `[${block.map(plain).join(", ")}]`));
  }
  const kindsAsRust = [...kinds.keys()].join(", ");
  const blocksAsRust = [...blocks.keys()].join(", ");
  return `use super::facts::{Boundary, Conjunct, Facts, Width};

pub static FACTS: [Facts; ${kinds.size}] = [${kindsAsRust}];

pub static BLOCK_OF_A_ROW: [u8; ${blockOfEachRow.length}] = [${blockOfEachRow.map(plain).join(", ")}];

pub static KINDS_OF_A_BLOCK: [[u8; ${CELLS_OF_A_BLOCK}]; ${blocks.size}] = [${blocksAsRust}];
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

writeFileSync(TABLES, tablesAsRust());
format(TABLES);
