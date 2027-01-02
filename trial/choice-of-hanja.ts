import { execFileSync, spawn, spawnSync } from "node:child_process";
import {
  chmodSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync,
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
const LETTERS = ["5", "40", "45"];
const counts = { picture: 0 };

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

function picture(name: string) {
  counts.picture += 1;
  const number = String(counts.picture).padStart(2, "0");
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `hanja-${number}-${name}.png`)]);
}

async function press(code: string, held = "-") {
  tool("press", code, held);
  await waitFor(250);
}

async function choose(name: string, text: () => string) {
  for (const code of LETTERS) {
    await press(code);
  }
  picture(`${name}-composition`);
  await press("36", "o");
  await waitFor(1500);
  picture(`${name}-choices`);
  console.log(`${name}, after Option-Return: ${tool("look")}; ${text()}`);
  await press("36");
  await waitFor(700);
  picture(`${name}-chosen`);
  console.log(`${name}, after Return: ${text()}`);
}

function bundleOfTheView() {
  const contents = join(BUILT, "View.app/Contents");
  mkdirSync(join(contents, "MacOS"), { recursive: true });
  cpSync(join(BUILT, "view"), join(contents, "MacOS/view"));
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

async function inTheView(program: string, variant: string) {
  const log = join(BUILT, `${variant.replaceAll(" ", "-")}.log`);
  rmSync(log, { force: true });
  const view = spawn(program, [], { env: { ...process.env, VARIANT: variant, LOG: log } });
  await waitFor(2500);
  await choose(variant.replaceAll(" ", "-"), () => "");
  console.log(existsSync(log) ? readFileSync(log, "utf8") : "no log");
  view.kill();
  await waitFor(700);
}

function standInForClaude() {
  const place = join(homedir(), "stand-in");
  mkdirSync(place, { recursive: true });
  const program = join(place, "claude");
  writeFileSync(program, `#!/bin/sh\nstty raw -echo\nexec tee -a ${TYPED}\n`);
  chmodSync(program, 0o755);
  execFileSync("sudo", ["ln", "-sf", program, "/usr/local/bin/claude"]);
}

async function inHanji() {
  standInForClaude();
  execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
  execFileSync("open", ["-a", APP]);
  await waitFor(7000);
  tool("resize", HANJI, "1000", "720");
  await waitFor(1500);
  await press("36");
  await waitFor(4000);
  await choose("hanji", () =>
    JSON.stringify(existsSync(TYPED) ? readFileSync(TYPED, "utf8") : ""));
  for (const name of readdirSync("/tmp").filter((file) => file.startsWith("view-"))) {
    console.log(readFileSync(join("/tmp", name), "utf8"));
  }
}

mkdirSync(BUILT, { recursive: true });
console.log(tool("source", KOREAN[0] ?? "", KOREAN[1] ?? ""));
await waitFor(1500);
writeFileSync("/tmp/letters.txt", "");
execFileSync("open", ["-a", "TextEdit", "/tmp/letters.txt"]);
await waitFor(7000);
for (const code of [...LETTERS, "49"]) {
  await press(code);
}
await choose("textedit", () => tool("text", "com.apple.TextEdit"));
const program = bundleOfTheView();
await inTheView(program, "plain");
await inTheView(program, "own-client");
await inHanji();
