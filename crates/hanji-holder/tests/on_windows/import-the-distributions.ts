import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const RELEASE = "3.25.1";
const FILE = `alpine-minirootfs-${RELEASE}-x86_64.tar.gz` as const;
const ADDRESS =
  `https://dl-cdn.alpinelinux.org/alpine/v3.25/releases/x86_64/${FILE}` as const;
const SHA_256 =
  "b1382140c8e6c1b83d2aa7a1e2f1ea96d049110e9e75f79ea64af63ec0fa5a53";
const NAME_OF_THE_CLIENT = "import-the-distributions";
const SECONDS_THAT_OUTLAST_THE_TESTS = "3600";

const FIRST = "hanji-first";
const DEFAULT = "hanji-second";
const FOLDER = process.env["RUNNER_TEMP"] ?? tmpdir();

const WRITES_ITS_NAME = 'echo "$0" > /etc/name-of-the-distribution';
const WRITES_THE_FILES_OF_THE_STARTUP = `set -e
mkdir -p "$HOME/of-a-login" "$HOME/of-an-interactive-shell"
printf '#!/bin/sh\\necho from-the-profile\\n' > "$HOME/of-a-login/only-in-the-profile"
printf '#!/bin/sh\\necho from-the-interactive-file\\n' > "$HOME/of-an-interactive-shell/only-when-interactive"
chmod +x "$HOME/of-a-login/only-in-the-profile" "$HOME/of-an-interactive-shell/only-when-interactive"
printf 'PATH="$HOME/of-a-login:$PATH"\\nENV="$HOME/.read-when-interactive"\\nexport PATH ENV\\n' > "$HOME/.profile"
printf 'PATH="$HOME/of-an-interactive-shell:$PATH"\\n' > "$HOME/.read-when-interactive"
`;

async function fetchTheFile() {
  const answer = await fetch(ADDRESS, {
    headers: { "user-agent": NAME_OF_THE_CLIENT },
    redirect: "error",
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

function wsl(words: string[]) {
  const ended = spawnSync("wsl.exe", words, {
    env: { ...process.env, WSL_UTF8: "1" },
    stdio: "inherit",
  });
  if (ended.status !== 0) {
    throw new Error(`wsl.exe ${words.join(" ")} ended with ${ended.status}`);
  }
}

function runIn(name: string, script: string) {
  wsl(["--distribution", name, "--exec", "/bin/sh", "-c", script, name]);
}

function keepRunning(name: string) {
  const words = ["--exec", "sleep", SECONDS_THAT_OUTLAST_THE_TESTS];
  const program = spawn("wsl.exe", ["--distribution", name, ...words], {
    detached: true,
    stdio: "ignore",
    windowsHide: true,
  });
  program.unref();
}

function importAs(name: string, file: string) {
  wsl(["--import", name, join(FOLDER, name), file, "--version", "1"]);
  runIn(name, WRITES_ITS_NAME);
}

async function importTheDistributions() {
  const fetched = await fetchTheFile();
  refuseAnotherFile(fetched);
  const file = join(FOLDER, FILE);
  writeFileSync(file, fetched);
  importAs(FIRST, file);
  importAs(DEFAULT, file);
  wsl(["--set-default", DEFAULT]);
  runIn(DEFAULT, WRITES_THE_FILES_OF_THE_STARTUP);
  keepRunning(FIRST);
  keepRunning(DEFAULT);
  wsl(["--list", "--verbose"]);
}

await importTheDistributions();
