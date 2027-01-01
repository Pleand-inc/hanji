import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";

const APP = "/Applications/Hanji.app";
const HANJI = "kr.co.salesmaker.hanji";
const BUILT = join(process.cwd(), "trial/built");
const TOOL = join(BUILT, "tool");
const counts = { picture: 0 };

function tool(...words: string[]) {
  return spawnSync(TOOL, words, { encoding: "utf8" }).stdout.trim();
}

function picture(name: string) {
  counts.picture += 1;
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `quick-${counts.picture}-${name}.png`)]);
}

async function press(code: string, held: string) {
  tool("press", code, held);
  await waitFor(900);
}

async function moves(what: string, x: number, y: number) {
  const seen: string[] = [];
  for (const step of [0, 3, 6, 9]) {
    tool("scroll", String(x + step), String(y), "0");
    await waitFor(500);
    seen.push(tool("cursor").replace(/ at -?\d+ -?\d+$/u, ""));
  }
  console.log(`${what}: ${seen.join(" | ")} (${tool("look")})`);
}

mkdirSync(BUILT, { recursive: true });
const place = join(homedir(), "stand-in");
mkdirSync(place, { recursive: true });
writeFileSync(join(place, "claude"), "#!/bin/sh\nexec cat\n");
chmodSync(join(place, "claude"), 0o755);
execFileSync("sudo", ["ln", "-sf", join(place, "claude"), "/usr/local/bin/claude"]);
const settings = join(homedir(), ".config/hanji");
mkdirSync(settings, { recursive: true });
writeFileSync(
  join(settings, "init.scm"),
  `(set-options! :quick-terminal-autohide #f)\n(bind-key "cmd+y" 'toggle-quick-terminal)\n`,
);
execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
execFileSync("open", ["-a", APP]);
await waitFor(7000);
tool("resize", HANJI, "960", "640");
await waitFor(1500);
await press("36", "-");
await waitFor(4000);
picture("start");
await moves("the terminal of the main window", 600, 560);
await press("16", "m");
await waitFor(4000);
picture("shown");
await moves("the quick terminal while hanji is active", 300, 150);
tool("click", "300", "150");
await waitFor(700);
await moves("the quick terminal after a press", 300, 150);
execFileSync("open", ["-a", "TextEdit"]);
await waitFor(5000);
await press("45", "m");
await waitFor(1500);
tool("notify", `${HANJI}.quick-terminal`);
await waitFor(2500);
picture("by-its-key-over-another-app");
await moves("the quick terminal by its key over another app", 300, 150);
await press("0", "-");
picture("a-letter");
await moves("the quick terminal by its key after a letter", 300, 150);
tool("click", "300", "500");
await waitFor(1500);
picture("another-app");
await moves("the quick terminal without the keyboard", 300, 150);
tool("click", "300", "150");
await waitFor(1500);
picture("with-the-keyboard");
await press("11", "-");
picture("another-letter");
await moves("the quick terminal over another app, with the keyboard", 300, 150);
await moves("outside", 500, 600);
await moves("the quick terminal again", 300, 150);
