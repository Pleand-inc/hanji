import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const RELEASE = "1.25.261218001";
const PACKAGE = "microsoft.windows.console.conpty";
const ADDRESS =
  `https://api.nuget.org/v3-flatcontainer/${PACKAGE}/${RELEASE}/${PACKAGE}.${RELEASE}.nupkg` as const;
const SHA_256 =
  "86e2d70f26646b6d717471d31d3c66651de9c2d96fd3e893a798e1682c9054ed";
const NAME_OF_THE_CLIENT = "console-host-for-windows";
const TAR_OF_WINDOWS = "C:\\Windows\\System32\\tar.exe";
const UNPACKED = join(process.env["RUNNER_TEMP"] ?? tmpdir(), "console-host");
const LICENSE = "LICENSE-of-the-console-host.txt";
const PLACES_IN_THE_PACKAGE = {
  "conpty.dll": join("runtimes", "win-x64", "native"),
  "OpenConsole.exe": join("build", "native", "runtimes", "x64"),
};

async function fetchThePackage() {
  const answer = await fetch(ADDRESS, {
    headers: { "user-agent": NAME_OF_THE_CLIENT },
  });
  if (!answer.ok) {
    throw new Error(`${ADDRESS} answered with ${answer.status}`);
  }
  return new Uint8Array(await answer.arrayBuffer());
}

function refuseAnotherFile(file: Uint8Array) {
  const found = createHash("sha256").update(file).digest("hex");
  if (found !== SHA_256) {
    throw new Error(`the SHA-256 is ${found}, and ${SHA_256} was expected`);
  }
}

function unpack(archive: string) {
  const ended = spawnSync(TAR_OF_WINDOWS, ["-xf", archive, "-C", UNPACKED], {
    stdio: "inherit",
  });
  if (ended.status !== 0) {
    throw new Error(`tar ended with ${ended.status}`);
  }
}

async function putTheConsoleHostInto(folder: string) {
  const fetched = await fetchThePackage();
  refuseAnotherFile(fetched);
  mkdirSync(UNPACKED, { recursive: true });
  const archive = join(UNPACKED, "package.zip");
  writeFileSync(archive, fetched);
  unpack(archive);
  for (const [name, place] of Object.entries(PLACES_IN_THE_PACKAGE)) {
    copyFileSync(join(UNPACKED, place, name), join(folder, name));
  }
  copyFileSync(join(import.meta.dirname, LICENSE), join(folder, LICENSE));
}

const folder = process.argv[2];
if (folder === undefined) {
  throw new Error("the folder of the holder is missing");
}
await putTheConsoleHostInto(folder);
