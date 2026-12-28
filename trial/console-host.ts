import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  mkdirSync,
  readdirSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";

const RELEASE = "1.25.261218001";
const PACKAGE = "microsoft.windows.console.conpty";
const ADDRESS =
  `https://api.nuget.org/v3-flatcontainer/${PACKAGE}/${RELEASE}/${PACKAGE}.${RELEASE}.nupkg` as const;
const NAME_OF_THE_CLIENT = "trial-of-the-console-host";
const TAR_OF_WINDOWS = "C:\\Windows\\System32\\tar.exe";
const FOLDER = join(process.env["RUNNER_TEMP"] ?? tmpdir(), "console-host");
const NAMES = ["conpty.dll", "OpenConsole.exe"] as const;

async function fetchThePackage() {
  const answer = await fetch(ADDRESS, {
    headers: { "user-agent": NAME_OF_THE_CLIENT },
  });
  if (!answer.ok) {
    throw new Error(`${ADDRESS} answered with ${answer.status}`);
  }
  return new Uint8Array(await answer.arrayBuffer());
}

function filesUnder(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      return filesUnder(path);
    }
    return [path];
  });
}

function oneForThisMachine(files: string[], name: (typeof NAMES)[number]) {
  const found = files.filter(
    (file) =>
      basename(file).toLowerCase() === name.toLowerCase() && /x64/i.test(file),
  );
  const [only] = found;
  if (found.length !== 1 || only === undefined) {
    throw new Error(`${name} for x64 is in ${found.length} places`);
  }
  return only;
}

const target = process.argv[2];
if (target === undefined) {
  throw new Error("the folder of the holder is missing");
}
const file = await fetchThePackage();
console.log(
  `${file.length} bytes, sha256 ${createHash("sha256").update(file).digest("hex")}`,
);
mkdirSync(FOLDER, { recursive: true });
const archive = join(FOLDER, "package.zip");
writeFileSync(archive, file);
const unpacked = spawnSync(TAR_OF_WINDOWS, ["-xf", archive, "-C", FOLDER], {
  encoding: "utf8",
});
if (unpacked.status !== 0) {
  throw new Error(`tar ended with ${unpacked.status}: ${unpacked.stderr}`);
}
const files = filesUnder(FOLDER);
for (const path of files) {
  if (
    NAMES.some((name) => basename(path).toLowerCase() === name.toLowerCase())
  ) {
    console.log(`${statSync(path).size} ${path.slice(FOLDER.length)}`);
  }
}
for (const name of NAMES) {
  const from = oneForThisMachine(files, name);
  copyFileSync(from, join(target, name));
  console.log(`${from.slice(FOLDER.length)} is beside the holder`);
}
