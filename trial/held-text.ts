import { execFileSync, spawn, spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const KOREAN = ["com.apple.inputmethod.Korean", "com.apple.inputmethod.Korean.2SetKorean"];
const CODES: Record<string, string> = {
  g: "5", k: "40", s: "1", r: "15", m: "46", f: "3", z: "6", x: "7", o: "31", q: "12", " ": "49",
};
const [variants = ""] = process.argv.slice(2);
const counts = { picture: 0 };

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

function picture(name: string) {
  counts.picture += 1;
  const number = String(counts.picture).padStart(2, "0");
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `held-${number}-${name}.png`)]);
}

async function press(code: string, held = "-") {
  tool("press", code, held);
  await waitFor(200);
}

async function type(letters: string) {
  for (const letter of letters) {
    await press(CODES[letter] ?? "");
  }
}

function bundleOfTheView() {
  const contents = join(BUILT, "View.app/Contents");
  mkdirSync(join(contents, "MacOS"), { recursive: true });
  cpSync(join(BUILT, "held"), join(contents, "MacOS/view"));
  writeFileSync(
    join(contents, "Info.plist"),
    `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>test.hanji.view</string>
<key>CFBundleExecutable</key><string>view</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
`,
  );
  return join(contents, "MacOS/view");
}

async function look(program: string, variant: string) {
  const name = variant.replaceAll(" ", "-");
  const log = join(BUILT, `${name}.log`);
  rmSync(log, { force: true });
  const mark = (what: string) => {
    writeFileSync(log, `${existsSync(log) ? readFileSync(log, "utf8") : ""}== ${what}\n`);
  };
  const view = spawn(program, [], { env: { ...process.env, VARIANT: variant, LOG: log } });
  await waitFor(2500);
  mark("a word and a space");
  await type("xoq ");
  mark("two syllables");
  await type("gksrmf ");
  mark("letters meant alone");
  await type("zzz ");
  mark("Backspace");
  await type("gks");
  for (const _ of [1, 2, 3, 4]) {
    await press("51");
  }
  mark("Option-Return, then Return");
  await type("gks");
  await press("36", "o");
  await waitFor(1200);
  picture(`${name}-choices`);
  await press("36");
  await waitFor(400);
  mark("Option-Return, the arrow down, then Return");
  await type("gks");
  await press("36", "o");
  await waitFor(900);
  await press("125", "f");
  await waitFor(300);
  picture(`${name}-second-choice`);
  await press("36");
  await waitFor(400);
  mark("Option-Return, then Escape, then a space");
  await type("gks");
  await press("36", "o");
  await waitFor(900);
  await press("53");
  await waitFor(300);
  picture(`${name}-escape`);
  await type(" ");
  mark("Option-Return at the second syllable, then Return");
  await type("gksrmf");
  await press("36", "o");
  await waitFor(900);
  picture(`${name}-second-syllable`);
  await press("36");
  await waitFor(400);
  console.log(`\n######## ${variant}: ${tool("look")}`);
  console.log(readFileSync(log, "utf8"));
  view.kill();
  await waitFor(700);
}

mkdirSync(BUILT, { recursive: true });
console.log(tool("source", KOREAN[0] ?? "", KOREAN[1] ?? ""));
await waitFor(1500);
const program = bundleOfTheView();
for (const variant of variants.split(",")) {
  await look(program, variant);
}
