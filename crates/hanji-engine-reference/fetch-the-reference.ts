import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";

const VERSION = "1.1.0";
const ARCHIVE = `ghostty-vt-${VERSION}.xcframework.zip` as const;
const ADDRESS =
  `https://release.files.ghostty.org/libghostty-vt/${VERSION}/${ARCHIVE}` as const;
const SHA_256 =
  "b5f38b438b152a9814ecb17b97b8303e61a56533613034f4486af4395def236a";
const NAME_OF_THE_CLIENT = "fetch-the-reference";

const SLICE = "ghostty-vt.xcframework/macos-arm64_x86_64";
const PLACE = join(import.meta.dirname, "../../target/libghostty-vt", VERSION);

async function fetchTheArchive() {
  const answer = await fetch(ADDRESS, {
    headers: { "user-agent": NAME_OF_THE_CLIENT },
    redirect: "error",
  });
  if (!answer.ok) {
    throw new Error(`${ADDRESS} answered with ${answer.status}`);
  }
  return new Uint8Array(await answer.arrayBuffer());
}

function refuseAnotherFile(archive: Uint8Array) {
  const found = createHash("sha256").update(archive).digest("hex");
  if (found !== SHA_256) {
    throw new Error(`the SHA-256 is ${found}, and ${SHA_256} was expected`);
  }
}

function unpack(archive: string, folder: string) {
  const unpacked = spawnSync(
    "/usr/bin/unzip",
    ["-q", archive, `${SLICE}/*`, "-d", folder],
    { encoding: "utf8" },
  );
  if (unpacked.status !== 0) {
    throw new Error(`unzip failed\n${unpacked.stderr}`);
  }
}

function layOut(folder: string) {
  const prefix = join(folder, "prefix");
  mkdirSync(join(prefix, "lib"), { recursive: true });
  cpSync(
    join(folder, SLICE, "libghostty-vt.a"),
    join(prefix, "lib/libghostty-vt.a"),
  );
  cpSync(
    join(folder, SLICE, "Headers/ghostty"),
    join(prefix, "include/ghostty"),
    { recursive: true },
  );
  return prefix;
}

async function putTheReferenceInItsPlace() {
  mkdirSync(dirname(PLACE), { recursive: true });
  const folder = mkdtempSync(join(dirname(PLACE), "unpacking-"));
  try {
    const archive = await fetchTheArchive();
    refuseAnotherFile(archive);
    const file = join(folder, ARCHIVE);
    writeFileSync(file, archive);
    unpack(file, folder);
    renameSync(layOut(folder), PLACE);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

if (!existsSync(PLACE)) {
  await putTheReferenceInItsPlace();
}
console.log(PLACE);
