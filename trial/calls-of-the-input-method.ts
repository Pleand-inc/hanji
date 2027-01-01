import { execFileSync, spawn, spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const [what = ""] = process.argv.slice(2);
const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const KOREAN = "com.apple.inputmethod.Korean";
const HANJI = "kr.co.salesmaker.hanji";
const APP = "/Applications/Hanji.app";
const LOG_OF_HANJI = "/tmp/hanji-input.log";
const TWO_WORDS = ["7", "31", "12", "15", "40", "49", "7", "31", "12", "49"];
const VIEWS = [
  "plain",
  "plain clear simple",
  "empties",
  "empties clear simple",
  "empties no-substring",
  "empties no-selection",
  "empties no-substring no-selection",
  "own-client",
];

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

async function typeTheWords() {
  for (const code of TWO_WORDS) {
    tool("press", code, "-");
    await waitFor(200);
  }
  await waitFor(500);
}

function useKorean() {
  console.log(tool("source", KOREAN, `${KOREAN}.2SetKorean`));
}

function makeTheBundle() {
  const app = join(BUILT, "View.app");
  const contents = join(app, "Contents");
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

async function lookAtTheViews() {
  const program = makeTheBundle();
  useKorean();
  await waitFor(1500);
  for (const variant of ["warming up", ...VIEWS]) {
    const log = join(BUILT, `${variant.replaceAll(" ", "-")}.log`);
    rmSync(log, { force: true });
    const view = spawn(program, [], { env: { ...process.env, VARIANT: variant, LOG: log } });
    await waitFor(2500);
    await typeTheWords();
    if (variant === "warming up") {
      await typeTheWords();
    }
    console.log(`\n== ${variant}: ${tool("look")}`);
    console.log(existsSync(log) ? readFileSync(log, "utf8") : "no log");
    view.kill();
    await waitFor(700);
  }
}

function standInForClaude() {
  const place = join(homedir(), "stand-in");
  mkdirSync(place, { recursive: true });
  const program = join(place, "claude");
  writeFileSync(program, "#!/bin/sh\nexec cat\n");
  chmodSync(program, 0o755);
  execFileSync("sudo", ["ln", "-sf", program, "/usr/local/bin/claude"]);
}

async function lookAtHanji() {
  standInForClaude();
  execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
  useKorean();
  for (const variant of ["plain", "keeps", "no-selection", "opaque"]) {
    execFileSync("defaults", ["write", HANJI, "trial", variant]);
    rmSync(LOG_OF_HANJI, { force: true });
    execFileSync("open", ["-a", APP]);
    await waitFor(7000);
    if (variant === "plain") {
      tool("press", "36", "-");
      await waitFor(4000);
    }
    await typeTheWords();
    console.log(`\n== hanji ${variant}: ${tool("text", HANJI)}`);
    console.log(existsSync(LOG_OF_HANJI) ? readFileSync(LOG_OF_HANJI, "utf8") : "no log");
    tool("press", "36", "-");
    await waitFor(500);
    spawnSync("pkill", ["-x", "hanji"]);
    await waitFor(2500);
  }
  spawnSync("pkill", ["-x", "hanji-holder"]);
}

mkdirSync(BUILT, { recursive: true });
if (what === "views") {
  await lookAtTheViews();
} else {
  await lookAtHanji();
}
