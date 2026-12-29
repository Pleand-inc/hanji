import { createHash } from "node:crypto";
import {
  type BigIntStats,
  lstatSync,
  readdirSync,
  readFileSync,
  readlinkSync,
} from "node:fs";
import { join } from "node:path";

type Kind = "folder" | "file" | "link";

export type Entry = {
  path: string;
  kind: Kind;
  owner: string;
  group: string;
  mode: string;
  node: string;
  content: string;
};

const RIGHTS = 0o7777n;

function kindOfTheEntry(stats: BigIntStats) {
  if (stats.isDirectory()) {
    return "folder" satisfies Kind;
  }
  return stats.isSymbolicLink()
    ? ("link" satisfies Kind)
    : ("file" satisfies Kind);
}

function contentOf(place: string, kind: Kind) {
  if (kind === "folder") {
    return "";
  }
  return kind === "link"
    ? readlinkSync(place)
    : createHash("sha256").update(readFileSync(place)).digest("hex");
}

export function entryAt(folder: string, path: string) {
  const place = join(folder, path);
  const stats = lstatSync(place, { bigint: true });
  const kind = kindOfTheEntry(stats);
  return {
    path,
    kind,
    owner: String(stats.uid),
    group: String(stats.gid),
    mode: (stats.mode & RIGHTS).toString(8),
    node: String(stats.ino),
    content: contentOf(place, kind),
  } satisfies Entry;
}

export function entriesIn(folder: string) {
  if (lstatSync(folder, { throwIfNoEntry: false }) === undefined) {
    return [];
  }
  const inside = readdirSync(folder, { recursive: true, encoding: "utf8" });
  return ["", ...inside.toSorted()].map((path) => entryAt(folder, path));
}

export function marksOfTheNamesIn(folder: string) {
  if (lstatSync(folder, { throwIfNoEntry: false }) === undefined) {
    return [];
  }
  return readdirSync(folder)
    .toSorted()
    .map((name) => {
      const { ino, mtimeNs } = lstatSync(join(folder, name), { bigint: true });
      return `${name} ${ino} ${mtimeNs}` as const;
    });
}
