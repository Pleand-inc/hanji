import { execFileSync, spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const TOOL = join(process.cwd(), "trial/built/tool");
const TEXT_EDIT = "com.apple.TextEdit";
const DOCUMENT = "/tmp/letters.txt";
const SOURCES = {
  korean: ["com.apple.inputmethod.Korean", "com.apple.inputmethod.Korean.2SetKorean"],
  japanese: [
    "com.apple.inputmethod.Kotoeri.RomajiTyping",
    "com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese",
  ],
  vietnamese: [
    "com.apple.inputmethod.VietnameseIM",
    "com.apple.inputmethod.VietnameseIM.VietnameseTelex",
  ],
};
const CODES: Record<string, string> = {
  x: "7", o: "31", q: "12", n: "45", i: "34", h: "4", g: "5", t: "17", e: "14", s: "1",
  " ": "49", enter: "36",
};

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

async function press(key: string) {
  tool("press", CODES[key] ?? "", "-");
  await waitFor(200);
}

async function types(what: string, letters: string, ends: string[] = []) {
  for (const letter of letters) {
    await press(letter);
  }
  for (const key of ends) {
    await press(key);
  }
  await waitFor(700);
  console.log(what + ": " + tool("text", TEXT_EDIT));
  execFileSync("screencapture", ["-x", join("trial/built", what.replaceAll(" ", "-") + ".png")]);
  await press("enter");
}

function use(name: keyof typeof SOURCES) {
  console.log(name + " " + tool("source", ...SOURCES[name]));
}

writeFileSync(DOCUMENT, "");
use("korean");
await waitFor(1500);
execFileSync("open", ["-a", "TextEdit", DOCUMENT]);
await waitFor(7000);
console.log(tool("look"));
await types("the first Korean word", "xoq ");
await types("the second Korean word", "xoq ");
use("japanese");
await waitFor(700);
await types("the first Japanese word", "nihongo", [" ", " ", "enter"]);
await waitFor(10000);
await types("the second Japanese word", "nihongo", [" ", " ", "enter"]);
use("vietnamese");
await waitFor(700);
await types("the first Vietnamese word", "tieengs ");
await waitFor(10000);
await types("the second Vietnamese word", "tieengs ");
