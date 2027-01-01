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
  execFileSync("screencapture", ["-x", "-C", join(BUILT, `hand-${counts.picture}-${name}.png`)]);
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
  console.log(`${what}: ${seen.join(" | ")}`);
}

mkdirSync(BUILT, { recursive: true });
const place = join(homedir(), "stand-in");
mkdirSync(place, { recursive: true });
writeFileSync(join(place, "claude"), "#!/bin/sh\nexec cat\n");
chmodSync(join(place, "claude"), 0o755);
execFileSync("sudo", ["ln", "-sf", join(place, "claude"), "/usr/local/bin/claude"]);
execFileSync("ditto", ["target/bundle/Hanji.app", APP]);
execFileSync("open", ["-a", APP]);
await waitFor(7000);
tool("resize", HANJI, "960", "640");
await waitFor(1500);
await press("36", "-");
await waitFor(4000);
await moves("the row of a tab", 120, 142);
await moves("the button for a new tab", 60, 87);
await moves("the terminal", 600, 400);
await moves("the empty part of the list", 120, 400);
await moves("the title", 420, 46);
await moves("outside the window", 985, 400);
await moves("the row of a tab again", 120, 142);
tool("click", "120", "142");
await waitFor(500);
await moves("the row after a press", 120, 142);
await press("31", "m");
picture("menu");
await moves("a menu of macOS", 285, 99);
await press("53", "-");
await moves("the terminal after the menu", 600, 400);
picture("end");
