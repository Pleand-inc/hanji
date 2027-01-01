import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";

const SWIFT = ["-swift-version", "6", "-warnings-as-errors", "-strict-memory-safety"];

function files(...folders: string[]) {
  return execFileSync("find", [...folders, "-name", "*.swift"], { encoding: "utf8" })
    .trim()
    .split("\n");
}

function build(name: string, chosen: string[], more: string[]) {
  execFileSync("swiftc", [...more, ...SWIFT, "-o", `target/window/${name}`, ...chosen], {
    stdio: "inherit",
  });
}

const SOURCES = "swift/hanji/Sources";
const tests = () =>
  files(SOURCES, "swift/hanji/Tests").filter((file) => file !== `${SOURCES}/main.swift`);

mkdirSync("target/window", { recursive: true });
build("hanji", files(SOURCES), ["-O"]);
build("as-it-is", tests(), []);
for (const way of ["entered", "moved"]) {
  execFileSync("node", ["trial/set-the-shape.ts", way], { stdio: "inherit" });
  build(way, tests(), []);
  execFileSync("git", ["checkout", `${SOURCES}/Canvas.swift`]);
}
