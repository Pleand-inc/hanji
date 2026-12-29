import { spawn, spawnSync } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";

import { outputOf } from "hanji-bundle/command";
import { informationOf } from "hanji-bundle/information";
import { propertyListOf } from "hanji-bundle/information";
import { placeOfAProgram, placeOfTheInformation } from "hanji-bundle/layout";
import { makeThePackage } from "hanji-bundle/package";
import { identifierOf, PROGRAMS } from "hanji-bundle/programs";

const work = mkdtempSync(join(tmpdir(), "hanji-probe-"));
const APP = "/Applications/Hanji.app";

function shell(command: string) {
  const ran = spawnSync("/bin/bash", ["-c", command], {
    encoding: "utf8",
    maxBuffer: 1e9,
  });
  console.log(`$ ${command}\n${ran.stdout}${ran.stderr}[${ran.status}]`);
  return ran.stdout;
}

function appOf(version: string, count: number) {
  const app = join(work, version, "Hanji.app");
  const code = join(work, `${version}.c`);
  writeFileSync(
    code,
    `#include <stdio.h>\n#include <unistd.h>\nint main(int n, char **w) { if (n > 1) return puts("${version}") < 0; return (int)sleep(900); }\n`,
  );
  for (const program of PROGRAMS) {
    const place = placeOfAProgram(app, program);
    mkdirSync(dirname(place), { recursive: true });
    outputOf({
      program: "/usr/bin/cc",
      words: ["-arch", "arm64", "-arch", "x86_64", "-o", place, code],
    });
  }
  mkdirSync(join(app, "Contents", "Resources"));
  for (let number = 0; number < count; number += 1) {
    writeFileSync(
      join(app, "Contents", "Resources", `r${number}`),
      randomBytes(200_000),
    );
  }
  writeFileSync(
    placeOfTheInformation(app),
    propertyListOf(informationOf({ version, commit: "0123abc" })),
  );
  for (const program of PROGRAMS.toReversed()) {
    outputOf({
      program: "/usr/bin/codesign",
      words: [
        "--force",
        "--sign",
        "-",
        "--identifier",
        identifierOf(program),
        program === "hanji" ? app : placeOfAProgram(app, program),
      ],
    });
  }
  return app;
}

function marksOf(folder: string) {
  return new Map(
    readdirSync(folder, { recursive: true, encoding: "utf8" })
      .filter((name) => statSync(join(folder, name)).isFile())
      .toSorted()
      .map((name) => [
        name,
        createHash("sha256")
          .update(readFileSync(join(folder, name)))
          .digest("hex"),
      ]),
  );
}

function differences(one: Map<string, string>, other: Map<string, string>) {
  return [...new Set([...one.keys(), ...other.keys()])].filter(
    (name) => one.get(name) !== other.get(name),
  );
}

function watched() {
  const file = join(work, "watched");
  writeFileSync(file, "");
  const code = `
    const fs = require("node:fs");
    let before = "";
    const at = (f) => { try { return f(); } catch (e) { return e.code; } };
    for (;;) {
      const ino = at(() => fs.statSync("${APP}").ino);
      const plist = at(() => /ShortVersionString<\\/key>\\s*<string>([^<]*)/.exec(fs.readFileSync("${APP}/Contents/Info.plist", "utf8"))[1]);
      const programs = ${JSON.stringify(PROGRAMS)}.map((p) => at(() => fs.statSync("${APP}/Contents/MacOS/" + p).ino)).join(",");
      const count = at(() => fs.readdirSync("${APP}/Contents/Resources").length);
      const now = [ino, plist, programs, count].join(" ");
      if (now !== before) fs.appendFileSync("${file}", Date.now() + " " + now + "\\n");
      before = now;
      fs.appendFileSync("${file}.count", ".");
    }`;
  const child = spawn(process.execPath, ["-e", code], { stdio: "inherit" });
  return () => {
    child.kill("SIGKILL");
    console.log(`watched ${statSync(`${file}.count`).size} times`);
    console.log(readFileSync(file, "utf8"));
  };
}

const old = appOf("0.0.1", 210);
const fresh = appOf("0.4.1", 200);
const packageOfTheOld = makeThePackage(old, join(work, "packages"), outputOf);
const packageOfTheNew = makeThePackage(fresh, join(work, "packages"), outputOf);
appendFileSync(join(work, "note"), work);

shell(
  `pkgutil --expand-full ${packageOfTheNew} ${work}/expanded; cat ${work}/expanded/Distribution ${work}/expanded/hanji.pkg/PackageInfo; pkgutil --payload-files ${packageOfTheNew} | head -20; find ${work}/expanded -name '._*' | head`,
);
shell(`stat -f '%Su %Sg %Lp %N' /Applications; ls -la /Applications | head -50`);
shell(
  `xattr -w com.apple.quarantine '0083;00000000;Safari;' ${packageOfTheOld}`,
);
shell(`sudo installer -verboseR -pkg ${packageOfTheOld} -target /`);
console.log(
  "differs from the old app:",
  differences(marksOf(old), marksOf(APP)),
);
shell(
  `ls -laRe@ ${APP} | head -60; find ${APP} -name '._*'; stat -f '%Su %Sg %Lp %N' /Applications ${APP}`,
);
const running = [1, 2].map(() =>
  spawn(placeOfAProgram(APP, "hanji"), { stdio: "ignore" }),
);
await pause(1000);
const paths = () =>
  shell(
    `lsof -a -p ${running.map(({ pid }) => pid).join(",")} -d txt -Fpn | grep -E '^p|hanji'`,
  );
paths();
const stop = watched();
await pause(1000);
shell(`time sudo installer -pkg ${packageOfTheNew} -target /`);
await pause(1000);
stop();
console.log("differs from the new app:", differences(marksOf(fresh), marksOf(APP)));
for (const wait of [0, 30_000, 60_000, 120_000]) {
  await pause(wait);
  const told = paths();
  const place = /^n(.*)$/m.exec(told)?.[1] ?? "";
  const bundle = dirname(dirname(dirname(place)));
  console.log("the folder of the running app", bundle, existsSync(bundle));
  if (existsSync(bundle)) {
    console.log(
      "differs from the old app:",
      differences(marksOf(old), marksOf(bundle)),
    );
  }
  console.log(running.map(({ exitCode, signalCode }) => [exitCode, signalCode]));
}
shell(`sudo installer -pkg ${packageOfTheOld} -target /`);
console.log("a lower version:", differences(marksOf(old), marksOf(APP)));
shell(
  `grep -v -i 'softwareupdate' /var/log/install.log | tail -150; pkgutil --files kr.co.salesmaker.hanji.package | head -5; pkgutil --pkg-info kr.co.salesmaker.hanji.package`,
);
shell(
  `osascript -e 'tell application "System Events" to get UI elements enabled'; open -a TextEdit; sleep 5; osascript -e 'tell application "System Events" to get name of every process whose visible is true'; osascript -e 'tell application "System Events" to tell process "TextEdit" to get entire contents of windows'; launchctl managername; id; sudo sqlite3 "/Library/Application Support/com.apple.TCC/TCC.db" "select service, client, auth_value from access" ; csrutil status; ps -axo pid,ppid,comm | grep -i -E 'runner|hosted' | head`,
);
for (const child of running) {
  child.kill();
}
