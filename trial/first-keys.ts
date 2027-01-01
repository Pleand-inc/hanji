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

const [order = ""] = process.argv.slice(2);
const WINDOW_PROGRAM = "^/Applications/Hanji.app/Contents/MacOS/hanji$";

async function startTheApp(wait: number) {
  execFileSync("open", ["-a", APP]);
  await waitFor(wait);
}

async function firstWord(what: string) {
  await gets("the first word " + what, "탭 ", () => type("xoq "));
  await gets("the second word " + what, "탭 ", () => type("xoq "));
}

mkdirSync(BUILT, { recursive: true });
standInForClaude();
execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
if (order === "latin-first") {
  useLatin();
} else {
  use(KOREAN);
}
await waitFor(1500);
if (order === "another-app-first") {
  writeFileSync("/tmp/letters.txt", "");
  execFileSync("open", ["-a", "TextEdit", "/tmp/letters.txt"]);
  await waitFor(7000);
  await type("xoq ");
  await waitFor(500);
  console.log("TextEdit: " + tool("text", "com.apple.TextEdit"));
}
await startTheApp(7000);
tool("resize", HANJI, "1000", "720");
await waitFor(1500);
await press("enter");
await waitFor(order === "after-a-minute" ? 60000 : 4000);
console.log(tool("look"));
if (order === "latin-first") {
  await gets("Latin", "hi. ", () => type("hi. "));
  use(KOREAN);
  await waitFor(300);
}
await firstWord("after the first start");
for (const round of [1, 2, 3]) {
  console.log("ended " + String(spawnSync("pkill", ["-f", WINDOW_PROGRAM]).status));
  await waitFor(3000);
  await startTheApp(round === 3 ? 20000 : 5000);
  console.log(tool("look"));
  await firstWord("after start " + String(round + 1));
}
picture(order);
printWhatTheViewSaid();
console.log("wrong: " + String(counts.wrong));
