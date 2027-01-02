import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const APP = "/Applications/Hanji.app";
const HANJI = "kr.co.salesmaker.hanji";
const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const TYPED = "/tmp/typed";
const KOREAN = ["com.apple.inputmethod.Korean", "com.apple.inputmethod.Korean.2SetKorean"];
const CODES: Record<string, string> = {
  a: "0", s: "1", d: "2", f: "3", h: "4", g: "5", z: "6", x: "7", c: "8", v: "9", b: "11",
  q: "12", w: "13", "2": "19", e: "14", r: "15", y: "16", t: "17", "1": "18", o: "31", u: "32", i: "34",
  p: "35", l: "37", j: "38", k: "40", "/": "44", n: "45", m: "46", ".": "47", " ": "49",
  enter: "36", tab: "48", back: "51", escape: "53", left: "123", down: "125",
};
const [part = ""] = process.argv.slice(2);
const counts = { picture: 0, wrong: 0 };

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

function picture(name: string) {
  counts.picture += 1;
  const number = String(counts.picture).padStart(2, "0");
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `${part}-${number}-${name}.png`)]);
}

async function press(key: string, held = "-") {
  tool("press", CODES[key] ?? "", held);
  await waitFor(180);
}

async function type(letters: string) {
  for (const letter of letters) {
    await (letter === ">" ? press(".", "s") : press(letter));
  }
}

function textOf(file: string) {
  return existsSync(file) ? readFileSync(file, "utf8") : "";
}

function judge(what: string, got: string, expected: string) {
  const isRight = got === expected;
  counts.wrong += isRight ? 0 : 1;
  const wanted = isRight ? "" : `, wanted ${JSON.stringify(expected)}`;
  console.log(`${isRight ? "right" : "WRONG"} ${what}: ${JSON.stringify(got)}${wanted}`);
}

async function gets(what: string, expected: string, act: () => Promise<void>) {
  const before = textOf(TYPED).length;
  await act();
  await waitFor(600);
  judge(what, textOf(TYPED).slice(before), expected);
}

function use([bundle, source]: string[]) {
  console.log(`source ${source}: ${tool("source", bundle ?? "", source ?? "")}`);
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

async function start() {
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
  await gets("the first word after the start", "탭 ", () => type("xoq "));
}

async function typing() {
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
  await gets("the rest of a composition", "한 ", async () => {
    await type("gks");
    picture("composition");
    await press(" ");
  });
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
}

async function openTheChoices(letters: string, name: string) {
  await type(letters);
  await press("enter", "o");
  await waitFor(1000);
  picture(name);
}

async function hanja() {
  await gets("the first choice", "韓", async () => {
    await openTheChoices("gks", "first-choice");
    await press("enter");
  });
  await gets("the second choice", "寒 ", async () => {
    await openTheChoices("gks", "choices");
    await press("down", "f");
    await waitFor(300);
    picture("second-choice");
    await press("enter");
    await press(" ");
  });
  await gets("no choice", "한 ", async () => {
    await openTheChoices("gks", "before-escape");
    await press("escape");
    await waitFor(300);
    picture("after-escape");
    await press(" ");
  });
  await gets("the second syllable", "한契 ", async () => {
    await openTheChoices("gksrmf", "second-syllable");
    await press("enter");
    await press(" ");
  });
  await gets("typing on while the choices are open", "한글 ", async () => {
    await openTheChoices("gks", "before-typing-on");
    await type("rmf");
    picture("typed-on");
    await press(" ");
  });
  await gets("a space while the choices are open", "한 ", async () => {
    await openTheChoices("gks", "before-a-space");
    await press(" ");
    picture("after-a-space");
    await press("enter");
  });
  await gets("the number of a choice", "寒 ", async () => {
    await openTheChoices("gks", "before-a-number");
    await press("2");
    picture("after-a-number");
    await press(" ");
  });
  await press("r", "ms");
  await waitFor(500);
  await openTheChoices("gks", "escape-in-the-name");
  await press("escape");
  await waitFor(400);
  picture("after-escape-in-the-name");
  await type("xoq");
  await press("enter");
  await waitFor(500);
  picture("name-after-escape");
  await press("r", "ms");
  await waitFor(500);
  await openTheChoices("gks", "in-the-name-of-a-tab");
  await press("enter");
  await press("enter");
  await waitFor(500);
  picture("name-with-hanja");
  await gets("after the name", "탭 ", () => type("xoq "));
}

async function inAShell(name: string) {
  const file = `/tmp/${name}`;
  useLatin();
  await waitFor(500);
  await type(`cat>${file}`);
  await press("enter");
  use(KOREAN);
  await waitFor(500);
  await type("xoqgksrmf");
  picture(name);
  await press("enter");
  await press("d", "c");
  await waitFor(500);
  judge(name, textOf(file), "탭한글\n");
}

async function places() {
  await press("r", "ms");
  await waitFor(500);
  await type("xoqgksrmf");
  picture("name");
  await press("back");
  await press("back");
  await press("back");
  picture("name-after-backspace");
  await press("enter");
  await waitFor(500);
  picture("name-given");
  await gets("after the name", "탭 ", () => type("xoq "));
  await press("p", "ms");
  await waitFor(500);
  await type("xoq");
  picture("palette");
  await press("escape");
  await press("escape");
  await gets("after the palette", "탭 ", () => type("xoq "));
  await press("j", "m");
  await waitFor(2500);
  await inAShell("drawer");
  await press("j", "m");
  await waitFor(1000);
  tool("notify", `${HANJI}.quick-terminal`);
  await waitFor(3500);
  picture("quick-terminal-shown");
  await inAShell("quick");
}

const PARTS: Record<string, () => Promise<void>> = { typing, switches, hanja, places };
mkdirSync(BUILT, { recursive: true });
await start();
await PARTS[part]?.();
picture("end");
console.log(`wrong: ${counts.wrong}`);
