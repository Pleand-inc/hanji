import assert from "node:assert/strict";
import { renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as pause } from "node:timers/promises";

import { entriesIn } from "hanji-bundle/entries";
import { listOfListings, whatTheListingsShow } from "hanji-bundle/listings";
import { watch } from "hanji-bundle/watch";
import { folderOf, write } from "hanji-bundle/world-of-a-test";

type ListingsAlike = Record<string, string>[];

const before = { one: "1", two: "2" };

const after = { one: "11", two: "12", three: "13" };

function listingsOf(groups: ListingsAlike[]) {
  return listOfListings.parse(
    groups.map((group, place) => ({
      files: group[0],
      first: { begun: place * 10, ended: place * 10 + 1 },
      last: { begun: place * 10 + 4, ended: place * 10 + 5 },
      alike: group.length,
    })),
  );
}

test("the app during an installation: files of before alone and fewer of them, then those of the package", () => {
  assert.equal(
    whatTheListingsShow(
      listingsOf([
        [before, before],
        [{ two: "2" }],
        [{}, {}, {}],
        [{ one: "11" }],
        [after, after],
      ]),
      { before, after },
    ),
    "in 9 listings the app was not whole for 37.0 ms, and held no file for 5.0 ms of them",
  );
});

for (const [name, between, refusal] of [
  [
    "a file of before that comes back",
    [[{}], [{ two: "2" }]],
    /a listing held two after one with nothing/,
  ],
  [
    "a file of neither app",
    [[{ two: "99" }]],
    /a listing held two after one with one, two/,
  ],
  [
    "files of both apps in listings that began after the first file of the package",
    [
      [
        { one: "11", two: "2" },
        { one: "11", two: "2" },
      ],
    ],
    /a listing held one, two, and not the files of the package/,
  ],
  [
    "a part of the package in a listing that began after its first file",
    [[{ one: "11" }], [{ one: "11", two: "12" }]],
    /a listing held one, two, and not the files of the package/,
  ],
] satisfies [string, ListingsAlike[], RegExp][]) {
  test(`the listings of an installation may not show ${name}`, () => {
    assert.throws(
      () =>
        whatTheListingsShow(listingsOf([[before], ...between, [after]]), {
          before,
          after,
        }),
      refusal,
    );
  });
}

test("listings that began after the installation did are refused", () => {
  assert.throws(
    () => whatTheListingsShow(listingsOf([[after]]), { before, after }),
    /the first listing does not hold the app from before/,
  );
});

test("listings that end before the package is there are refused", () => {
  assert.throws(
    () => whatTheListingsShow(listingsOf([[before]]), { before, after }),
    /no listing holds a file of the package/,
  );
});

function filesOf(folder: string) {
  return Object.fromEntries(
    entriesIn(folder)
      .filter(({ kind }) => kind === "file")
      .map(({ path, node }) => [path, node]),
  );
}

test("a watched folder that is taken away and replaced is listed before, meanwhile and after", async (context) => {
  const folder = folderOf(context);
  const app = join(folder, "app");
  const next = join(folder, "next");
  write(join(app, "inside", "one"), "before");
  write(join(next, "inside", "one"), "after");
  const both = { before: filesOf(app), after: filesOf(next) };
  const listings = await watch(app);
  await pause(50);
  rmSync(app, { recursive: true });
  await pause(50);
  renameSync(next, app);
  await pause(50);
  const seen = await listings();
  assert.deepEqual(seen.at(0)?.files, both.before);
  assert.deepEqual(seen.at(-1)?.files, both.after);
  assert.ok(seen.some(({ files }) => Object.keys(files).length === 0));
  assert.match(
    whatTheListingsShow(seen, both),
    /the app was not whole for \d+\.\d ms/,
  );
});
