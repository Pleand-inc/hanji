import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const APP = "/Applications/Hanji.app";
const NAME_OF_THE_APP = "kr.co.salesmaker.hanji";
const HOME = homedir();
const CONFIGURATION = join(HOME, ".config/hanji");
const SETTINGS = join(CONFIGURATION, "settings.scm");
const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const KOREAN = "com.apple.inputmethod.Korean";
const KEYS = {
  enter: "36",
  escape: "53",
  comma: "43",
  down: "125",
  up: "126",
  p: "35",
  x: "7",
  o: "31",
  q: "12",
  a: "0",
};

function say(words: string) {
  console.log(`\n== ${words}`);
}

function tool(...words: string[]) {
  const { stdout } = spawnSync(TOOL, words, { encoding: "utf8" });
  return stdout.trim();
}

function picture(name: string) {
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `${name}.png`)]);
}

async function press(key: keyof typeof KEYS, held: string) {
  tool("press", KEYS[key], held);
  await waitFor(700);
}

async function type(text: string) {
  tool("type", text);
  await waitFor(900);
}

async function moveTo(x: string, y: string) {
  tool("scroll", x, y, "0");
  await waitFor(700);
}

function script(words: string) {
  const { status, stdout, stderr } = spawnSync("osascript", ["-e", words], {
    encoding: "utf8",
    timeout: 20_000,
  });
  console.log(`status ${status}: ${stdout}${stderr}`.trim());
}

async function chooseTheItem() {
  script(
    'tell application "System Events" to tell process "hanji" to click menu item "명령 찾기" of menu 1 of menu bar item "보기" of menu bar 1',
  );
  await waitFor(1200);
}

function placeOf(title: string) {
  const found = tool("find", NAME_OF_THE_APP, title).split("\n");
  console.log(found.join("\n"));
  const [x = "0", y = "0"] = found.at(-1)?.split(" ") ?? [];
  return { x, y };
}

function writeAStandInForClaude() {
  const place = join(HOME, "stand-in");
  mkdirSync(place, { recursive: true });
  const program = join(place, "claude");
  writeFileSync(
    program,
    '#!/bin/sh\necho "a stand-in for claude in $(pwd): $*"\nexec cat\n',
  );
  chmodSync(program, 0o755);
  execFileSync("sudo", ["ln", "-sf", program, "/usr/local/bin/claude"]);
}

mkdirSync(BUILT, { recursive: true });
writeAStandInForClaude();
execFileSync("ditto", ["target/bundle/Hanji.app", APP]);

say("the first start and the window");
execFileSync("open", ["-a", APP]);
await waitFor(7000);
console.log(tool("resize", NAME_OF_THE_APP, "1000", "720"));
await waitFor(1500);
await press("p", "ms");
picture("00-no-palette-over-the-first-start");
await press("enter", "-");
await waitFor(4000);

say("the palette opens, and a text finds commands");
await press("p", "ms");
picture("01-open");
console.log(tool("list", NAME_OF_THE_APP));
await press("down", "-");
await press("down", "-");
picture("02-the-third-command");
await type("탭");
picture("03-tab");
await type("zzz");
picture("04-nothing");
await press("escape", "-");
picture("05-closed");

say("return runs the chosen command");
await press("p", "ms");
await type("서랍");
await press("enter", "-");
await waitFor(1500);
picture("06-the-drawer");

say("a click runs a command, and a pointer chooses");
await press("p", "ms");
const row = placeOf("새 탭");
await moveTo(row.x, row.y);
picture("07-under-the-pointer");
tool("click", row.x, row.y);
await waitFor(3000);
picture("08-another-tab");

say("a syllable that is being written");
console.log(tool("source", KOREAN, `${KOREAN}.2SetKorean`));
await waitFor(1000);
await press("p", "ms");
await press("x", "-");
picture("09-one-letter");
await press("o", "-");
picture("10-half-a-syllable");
await press("q", "-");
picture("11-the-syllable");
await press("escape", "-");
await press("escape", "-");
picture("12-after-escape");
console.log(tool("source", "com.apple.keylayout.ABC", "com.apple.keylayout.ABC"));
await waitFor(1000);

say("a command of the person comes in while the palette is open");
await press("p", "ms");
await type("리뷰");
picture("13-no-review");
mkdirSync(CONFIGURATION, { recursive: true });
writeFileSync(
  join(CONFIGURATION, "init.scm"),
  '(define-command \'review\n  :title "리뷰 탭 열기"\n  (lambda () (open-tab)))\n(bind-key "cmd+r" \'review)\n',
);
await waitFor(3000);
picture("14-review");
await press("enter", "-");
await waitFor(3000);
picture("15-the-tab-of-review");

say("the item of the menu, also with the window closed");
await chooseTheItem();
picture("16-by-the-item");
await press("escape", "-");
script(
  'tell application "System Events" to tell process "hanji" to click (first button of window 1 whose subrole is "AXCloseButton")',
);
await waitFor(1500);
console.log(tool("look"));
picture("17-the-window-is-closed");
await chooseTheItem();
console.log(tool("look"));
picture("18-the-window-is-back");
await press("escape", "-");

say("a low and narrow window");
console.log(tool("resize", NAME_OF_THE_APP, "480", "320"));
await waitFor(1500);
await press("p", "ms");
picture("19-small");
await press("escape", "-");
console.log(tool("resize", NAME_OF_THE_APP, "1000", "720"));
await waitFor(1500);

say("the dark appearance");
script(
  'tell application "System Events" to tell appearance preferences to set dark mode to true',
);
await waitFor(3000);
await press("p", "ms");
await type("글자");
picture("20-dark");
await press("escape", "-");

say("the shape of the mouse over the settings");
await press("comma", "m");
await waitFor(1000);
for (const [name, x, y] of [
  ["21-over-the-title", "420", "110"],
  ["22-over-the-rows", "700", "300"],
  ["23-over-the-side", "180", "300"],
  ["24-over-the-rows-again", "600", "420"],
  ["25-over-the-edge", "1040", "420"],
] as const) {
  await moveTo(x, y);
  picture(name);
}
await press("down", "-");
picture("26-after-a-key");
console.log(existsSync(SETTINGS) ? readFileSync(SETTINGS, "utf8") : "no settings.scm");
spawnSync("pkill", ["-x", "hanji"]);
spawnSync("pkill", ["-x", "hanji-holder"]);
