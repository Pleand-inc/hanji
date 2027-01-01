import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const [scenes = ""] = process.argv.slice(2);
const APP = "/Applications/Hanji.app";
const HANJI = "kr.co.salesmaker.hanji";
const TEXT_EDIT = "com.apple.TextEdit";
const HOME = homedir();
const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const KOREAN = "com.apple.inputmethod.Korean";
const KEYS = {
  enter: "36",
  escape: "53",
  comma: "43",
  space: "49",
  down: "125",
  p: "35",
  o: "31",
  x: "7",
  q: "12",
  f: "3",
  j: "38",
};
const numbers = { picture: 0 };

function say(words: string) {
  console.log(`\n== ${words}`);
}

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

function picture(name: string) {
  numbers.picture += 1;
  const number = String(numbers.picture).padStart(2, "0");
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `${scenes}-${number}-${name}.png`)]);
}

async function press(key: keyof typeof KEYS, held: string) {
  tool("press", KEYS[key], held);
  await waitFor(500);
}

async function typeTheWord() {
  for (const key of ["x", "o", "q"] as const) {
    tool("press", KEYS[key], "-");
    await waitFor(180);
  }
  await press("space", "-");
}

async function words(app: string, when: string) {
  for (const round of [1, 2]) {
    await typeTheWord();
    console.log(`${when}, round ${round}: ${tool("text", app)}`);
  }
}

function programs() {
  const { stdout } = spawnSync("ps", ["-axo", "pid,etime,comm"], { encoding: "utf8" });
  const found = stdout.split("\n").filter((line) => /Korean|TextInput|imklaunch/iu.test(line));
  console.log(found.join("\n"));
}

function useKorean() {
  console.log(tool("source", KOREAN, `${KOREAN}.2SetKorean`));
}

function useLatin() {
  console.log(tool("source", "com.apple.keylayout.US", "com.apple.keylayout.US"));
  console.log(tool("source", "com.apple.keylayout.ABC", "com.apple.keylayout.ABC"));
}

async function openTextEdit() {
  const file = join(BUILT, "page.txt");
  writeFileSync(file, "");
  execFileSync("open", ["-a", "TextEdit", file]);
  await waitFor(5000);
  console.log(tool("look"));
}

function writeAStandInForClaude() {
  const place = join(HOME, "stand-in");
  mkdirSync(place, { recursive: true });
  const program = join(place, "claude");
  writeFileSync(program, "#!/bin/sh\nexec cat\n");
  chmodSync(program, 0o755);
  execFileSync("sudo", ["ln", "-sf", program, "/usr/local/bin/claude"]);
}

async function openHanji() {
  writeAStandInForClaude();
  execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
  useKorean();
  await waitFor(1500);
  execFileSync("open", ["-a", APP]);
  await waitFor(7000);
  programs();
  console.log(tool("resize", HANJI, "1000", "720"));
  await waitFor(1500);
  await press("enter", "-");
  await waitFor(4000);
}

async function lookAtTextEditAlone() {
  say("TextEdit, the source chosen just before the first letter");
  programs();
  await openTextEdit();
  useKorean();
  await words(TEXT_EDIT, "at once");
  programs();
  await waitFor(5000);
  await words(TEXT_EDIT, "5 s later");
  await press("f", "m");
  await press("escape", "-");
  await words(TEXT_EDIT, "after the find bar");
  tool("click", "60", "12");
  await waitFor(800);
  picture("menu-of-the-system");
  await press("escape", "-");
  await words(TEXT_EDIT, "after a menu");
  picture("text-edit");

  say("TextEdit opened anew after the source was chosen");
  spawnSync("pkill", ["-x", "TextEdit"]);
  await waitFor(1500);
  await openTextEdit();
  await words(TEXT_EDIT, "opened anew");
  programs();
  useLatin();
  await words(TEXT_EDIT, "in Latin");
  useKorean();
  await words(TEXT_EDIT, "in Korean again");
  picture("text-edit-anew");
}

async function lookAtTheLetters() {
  say("hanji, opened after the source was chosen");
  await words(HANJI, "at once");
  programs();
  picture("first-letters");
  await waitFor(5000);
  await words(HANJI, "5 s later");
  await press("enter", "-");

  say("after a menu that Escape closed");
  await press("o", "m");
  await waitFor(800);
  picture("menu");
  await press("escape", "-");
  await words(HANJI, "after the menu");
  await press("enter", "-");

  say("after a menu in which the source was chosen");
  useLatin();
  await press("o", "m");
  await waitFor(800);
  useKorean();
  await press("escape", "-");
  await words(HANJI, "after the choice in the menu");
  picture("after-the-choice-in-the-menu");
  await waitFor(5000);
  await words(HANJI, "5 s later");
  await press("enter", "-");

  say("in the palette and after it");
  await press("p", "ms");
  tool("press", KEYS.x, "-");
  await waitFor(700);
  picture("palette-one-letter");
  tool("press", KEYS.o, "-");
  await waitFor(700);
  picture("palette-half-a-syllable");
  tool("press", KEYS.q, "-");
  await waitFor(700);
  picture("palette-the-syllable");
  await press("escape", "-");
  picture("palette-after-escape");
  await press("escape", "-");
  await words(HANJI, "after the palette");
  await press("enter", "-");

  say("after the settings, the find bar and the drawer");
  await press("comma", "m");
  await waitFor(800);
  await press("escape", "-");
  await words(HANJI, "after the settings");
  await press("f", "m");
  await press("escape", "-");
  await words(HANJI, "after the find bar");
  await press("j", "m");
  await waitFor(1500);
  await words(HANJI, "in the drawer");
  picture("drawer");
  await press("j", "m");

  say("TextEdit after hanji, and hanji after TextEdit");
  await openTextEdit();
  await words(TEXT_EDIT, "after hanji");
  execFileSync("open", ["-a", APP]);
  await waitFor(1500);
  await words(HANJI, "after TextEdit");
  picture("after-text-edit");

  say("the source chosen while hanji is in front, ten times");
  for (const round of Array.from({ length: 10 }, (_, place) => place + 1)) {
    useLatin();
    await waitFor(400);
    useKorean();
    await typeTheWord();
    console.log(`choice ${round}: ${tool("text", HANJI)}`);
  }
}

async function moves(when: string) {
  for (const [where, x, y] of [
    ["terminal", "600", "500"],
    ["side", "120", "400"],
    ["the row of a tab", "120", "142"],
    ["title", "420", "110"],
    ["rows", "700", "300"],
    ["edge", "980", "420"],
  ] as const) {
    tool("scroll", x, y, "0");
    await waitFor(600);
    const first = tool("cursor");
    tool("scroll", String(Number(x) + 3), y, "0");
    await waitFor(600);
    console.log(`${when}, ${where}: ${first}, then ${tool("cursor")}`);
  }
}

async function lookAtTheShapes() {
  say("the shape of the mouse");
  useLatin();
  await moves("without the settings");
  tool("scroll", "600", "500", "0");
  await waitFor(600);
  await press("comma", "m");
  await waitFor(1000);
  console.log(`opened with the pointer over the terminal: ${tool("cursor")}`);
  await moves("settings opened over a pointer in the terminal");
  picture("settings-opened-over-the-terminal");
  await press("escape", "-");
  console.log(`closed: ${tool("cursor")}`);
  tool("scroll", "120", "400", "0");
  await waitFor(600);
  await press("comma", "m");
  await waitFor(1000);
  await moves("settings opened over a pointer in the side");
  await press("escape", "-");
  await press("comma", "m");
  await waitFor(1000);
  await moves("settings opened once more");
  await press("escape", "-");
  await moves("without the settings again");
  await press("p", "ms");
  await moves("with the palette");
  await press("escape", "-");
  await press("comma", "m");
  await waitFor(1000);
  await moves("settings after the palette");
  picture("settings-after-the-palette");
}

mkdirSync(BUILT, { recursive: true });
if (scenes === "control") {
  await lookAtTextEditAlone();
} else {
  await openHanji();
  await lookAtTheLetters();
  await lookAtTheShapes();
  spawnSync("pkill", ["-x", "hanji"]);
  spawnSync("pkill", ["-x", "hanji-holder"]);
}
