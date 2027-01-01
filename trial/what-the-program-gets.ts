import { execFileSync, spawnSync } from "node:child_process";
import {
  chmodSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const APP = "/Applications/Hanji.app";
const HANJI = "kr.co.salesmaker.hanji";
const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const TYPED = "/tmp/typed";
const KOREAN = ["com.apple.inputmethod.Korean", "com.apple.inputmethod.Korean.2SetKorean"];
const JAPANESE = [
  "com.apple.inputmethod.Kotoeri.RomajiTyping",
  "com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese",
];
const VIETNAMESE = [
  "com.apple.inputmethod.VietnameseIM",
  "com.apple.inputmethod.VietnameseIM.VietnameseTelex",
];
const CODES: Record<string, string> = {
  a: "0", s: "1", d: "2", f: "3", h: "4", g: "5", z: "6", x: "7", c: "8", v: "9", b: "11",
  q: "12", w: "13", e: "14", r: "15", y: "16", t: "17", "1": "18", o: "31", u: "32", i: "34",
  p: "35", l: "37", j: "38", k: "40", n: "45", m: "46", ".": "47", " ": "49", enter: "36",
  tab: "48", back: "51", escape: "53", left: "123",
};
const counts = { picture: 0, wrong: 0 };
const marks: [number, string][] = [];

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

function picture(name: string) {
  counts.picture += 1;
  const number = String(counts.picture).padStart(2, "0");
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `typed-${number}-${name}.png`)]);
}

async function press(key: string, held = "-") {
  tool("press", CODES[key] ?? "", held);
  await waitFor(200);
}

async function type(letters: string) {
  for (const letter of letters) {
    await press(letter);
  }
}

function typed() {
  return existsSync(TYPED) ? readFileSync(TYPED, "utf8") : "";
}

function said() {
  return readdirSync("/tmp")
    .filter((name) => name.startsWith("view-"))
    .map((name) => readFileSync(join("/tmp", name), "utf8"))
    .join("");
}

function mark(what: string) {
  marks.push([said().length, what]);
}

function printWhatTheViewSaid() {
  const all = said();
  marks.forEach(([from, what], index) => {
    console.log(`== ${what}\n${all.slice(from, marks[index + 1]?.[0])}`);
  });
}

async function gets(what: string, expected: string, act: () => Promise<void>) {
  mark(what);
  const before = typed().length;
  await act();
  await waitFor(600);
  const got = typed().slice(before);
  const isRight = got === expected;
  counts.wrong += isRight ? 0 : 1;
  const wanted = isRight ? "" : `, wanted ${JSON.stringify(expected)}`;
  console.log(`${isRight ? "right" : "WRONG"} ${what}: ${JSON.stringify(got)}${wanted}`);
}

function use([bundle, source]: string[]) {
  const answer = tool("source", bundle ?? "", source ?? "");
  mark(`source ${source}`);
  console.log(`source ${source}: ${answer}`);
}

function useLatin() {
  use(["com.apple.keylayout.ABC", "com.apple.keylayout.ABC"]);
}

function standInForClaude() {
  const place = join(homedir(), "stand-in");
  mkdirSync(place, { recursive: true });
  const program = join(place, "claude");
  writeFileSync(program, `#!/bin/sh\nstty raw -echo\nexec tee -a ${TYPED}\n`);
  chmodSync(program, 0o755);
  execFileSync("sudo", ["ln", "-sf", program, "/usr/local/bin/claude"]);
}

async function open() {
  standInForClaude();
  execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
  use(KOREAN);
  await waitFor(1500);
  execFileSync("open", ["-a", APP]);
  await waitFor(7000);
  tool("resize", HANJI, "1000", "720");
  await waitFor(1500);
  await press("enter");
  await waitFor(4000);
  console.log(tool("look"));
  console.log(`sources that are on:\n${tool("sources")}`);
}

async function korean() {
  await gets("the first word after the start", "탭 ", () => type("xoq "));
  await gets("two syllables and Enter", "한글\r", async () => {
    await type("gksrmf");
    await press("enter");
  });
  await gets("a syllable whose last letter moves on", "가나 ", () => type("rksk "));
  await gets("letters meant alone", "ㅋㅋㅋ ", () => type("zzz "));
  await gets("a digit, a full stop and a space", "1. ", () => type("1. "));
  await gets("Shift", "빠 ", async () => {
    await press("q", "s");
    await type("k ");
  });
  await gets("Backspace down to nothing and once more", "\u007F", async () => {
    await type("dks");
    for (const _ of [1, 2, 3, 4]) {
      await press("back");
    }
  });
  await gets("Backspace in a second syllable", "한 ", async () => {
    await type("gksr");
    await press("back");
    await press(" ");
  });
  await gets("an arrow", "한\u001B[D", async () => {
    await type("gks");
    await press("left", "f");
  });
  await gets("Tab", "한\t", async () => {
    await type("gks");
    await press("tab");
  });
  await gets("Escape", "한\u001B", async () => {
    await type("gks");
    await press("escape");
  });
  await gets("Control-C", "한\u0003", async () => {
    await type("gks");
    await press("c", "c");
  });
  await gets("a click in the text", "다하 ", async () => {
    await type("ek");
    tool("click", "700", "400");
    await waitFor(400);
    await type("gk ");
  });
  await type("gks");
  picture("composition");
  await gets("the rest of the composition", "한 ", () => press(" "));
}

async function switches() {
  for (const round of [1, 2, 3]) {
    useLatin();
    await gets(`Latin, round ${round}`, "hi. ", () => type("hi. "));
    use(KOREAN);
    await gets(`Korean at once, round ${round}`, "탭 ", () => type("xoq "));
  }
  execFileSync("open", ["-a", "TextEdit"]);
  await waitFor(4000);
  execFileSync("open", ["-a", APP]);
  await waitFor(1500);
  await gets("after another app", "탭 ", () => type("xoq "));
  await press("t", "m");
  await waitFor(4000);
  await gets("in a new tab", "탭 ", () => type("xoq "));
  await press("p", "ms");
  await type("xoq");
  picture("palette");
  await press("escape");
  await press("escape");
  await gets("after the palette", "탭 ", () => type("xoq "));
}

async function choices() {
  await type("gks");
  await press("enter", "o");
  await waitFor(900);
  picture("hanja");
  await press("escape");
  await press("escape");
  await waitFor(400);
  console.log(`after the choice of Hanja: ${JSON.stringify(typed().slice(-6))}`);

  use(JAPANESE);
  await waitFor(700);
  mark("the letters of Japanese");
  await type("nihongo");
  picture("japanese-letters");
  await press(" ");
  await press(" ");
  await waitFor(700);
  picture("japanese-choices");
  await gets("Japanese", "日本語", () => press("enter"));

  use(VIETNAMESE);
  await waitFor(700);
  await gets("Vietnamese", "tiếng ", () => type("tieengs "));
  useLatin();
}

async function shapes() {
  for (const [where, x, y] of [
    ["the row of a tab", 120, 142],
    ["terminal", 600, 500],
    ["side", 120, 400],
  ] as const) {
    tool("scroll", String(x), String(y), "0");
    await waitFor(600);
    const first = tool("cursor");
    tool("scroll", String(x + 3), String(y), "0");
    await waitFor(600);
    console.log(`${where}: ${first}, then ${tool("cursor")}`);
  }
}

mkdirSync(BUILT, { recursive: true });
await open();
await korean();
await switches();
await choices();
await shapes();
picture("end");
printWhatTheViewSaid();
console.log(`wrong: ${counts.wrong}`);
