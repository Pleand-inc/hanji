import assert from "node:assert/strict";
import type { X509Certificate } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import type { Command } from "hanji-bundle/command";
import { NAME_OF_THE_BUNDLE } from "hanji-bundle/layout";
import { PKGUTIL, placeOfTheAppIn } from "hanji-bundle/package";
import { compareWithTheReleaseBefore } from "hanji-bundle/release-before";
import { CODESIGN } from "hanji-bundle/signing";
import {
  folderOf,
  newCertificateIn,
  write,
} from "hanji-bundle/world-of-a-test";

const LIST = "https://api.github.com/repos/the/repository/releases";

const PACKAGE = "hanji-setup.pkg";

function releaseOf(version: string, names: string[]) {
  return {
    tag_name: `v${version}`,
    assets: names.map((name) => ({
      name,
      browser_download_url: `https://github.com/download/v${version}/${name}`,
    })),
  };
}

function worldOf(context: TestContext) {
  const folder = folderOf(context);
  const certificates = {
    one: newCertificateIn(join(folder, "one")),
    other: newCertificateIn(join(folder, "other")),
  };
  return {
    app: join(folder, NAME_OF_THE_BUNDLE),
    certificates,
    ofTheApp: certificates.one,
    ofThePackages: new Map<string, X509Certificate>(),
    releases: new Array<ReturnType<typeof releaseOf>>(),
    asked: new Array<string>(),
    refusals: new Map<string, () => Response>(),
  };
}

type World = ReturnType<typeof worldOf>;

function startIn({ app, ofTheApp, ofThePackages }: World) {
  const unpacked = new Map<string, X509Certificate>();
  return ({ program, words }: Command) => {
    if (program === PKGUTIL) {
      const [, file = "", into = ""] = words;
      const certificate = ofThePackages.get(readFileSync(file, "utf8"));
      if (certificate === undefined) {
        throw new Error("the file is no package");
      }
      mkdirSync(into);
      unpacked.set(placeOfTheAppIn(into), certificate);
      return "";
    }
    assert.equal(program, CODESIGN);
    const place = words.at(-1) ?? "";
    const [, prefix = ""] = words[1]?.split("=") ?? [];
    const before = [...unpacked].find(([folder]) => place.startsWith(folder));
    assert.ok(before !== undefined || place.startsWith(app));
    write(`${prefix}0`, (before?.[1] ?? ofTheApp).raw);
    return "";
  };
}

function compare(world: World) {
  const fetchOf = async (address: string) => {
    world.asked.push(address);
    const refusal = [...world.refusals].find(([start]) =>
      address.startsWith(start),
    );
    if (refusal !== undefined) {
      return refusal[1]();
    }
    if (!address.startsWith(LIST)) {
      return new Response(address);
    }
    const page = Number(new URL(address).searchParams.get("page"));
    return Response.json(world.releases.slice((page - 1) * 100, page * 100));
  };
  return compareWithTheReleaseBefore(
    world.app,
    { repository: "the/repository", token: "a token", fetchOf },
    startIn(world),
  );
}

function publish(world: World, version: string, certificate: X509Certificate) {
  const release = releaseOf(version, ["hanji-setup.exe", PACKAGE]);
  world.releases.push(release);
  world.ofThePackages.set(
    release.assets[1]?.browser_download_url ?? "",
    certificate,
  );
}

test("the certificate of the release before: the comparison passes for the same one, and takes the highest version", async (context) => {
  const world = worldOf(context);
  publish(world, "0.9.0", world.certificates.other);
  publish(world, "0.10.0", world.certificates.one);
  publish(world, "0.4.0", world.certificates.other);
  assert.match(await compare(world), /0\.10\.0 has the same certificate/);
});

test("another certificate: the error says that macOS would ask each person again", async (context) => {
  const world = worldOf(context);
  publish(world, "0.4.1", world.certificates.other);
  await assert.rejects(
    compare(world),
    /macOS would ask each person for the permissions again/,
  );
});

test("the first release with a package: there is nothing to compare", async (context) => {
  const world = worldOf(context);
  world.releases.push(releaseOf("0.4.0", ["hanji-setup.exe", "SHA256SUMS"]));
  assert.match(await compare(world), /no release has a package yet/);
  assert.equal(world.asked.length, 1);
});

test("the newest release holds no package: the comparison takes the earlier one that holds it", async (context) => {
  const world = worldOf(context);
  publish(world, "0.4.1", world.certificates.other);
  world.releases.push(releaseOf("0.4.2", ["hanji-setup.exe"]));
  await assert.rejects(
    compare(world),
    /macOS would ask each person for the permissions again/,
  );
});

test("a package on the second page of the list is found", async (context) => {
  const world = worldOf(context);
  for (let number = 0; number < 100; number += 1) {
    world.releases.push(releaseOf(`1.0.${number}`, ["hanji-setup.exe"]));
  }
  publish(world, "0.4.1", world.certificates.other);
  await assert.rejects(compare(world), /the release 0\.4\.1 with/);
});

for (const [answer, refusal] of [
  ["answers with the status 500", () => new Response("", { status: 500 })],
  [
    "does not answer",
    () => {
      throw new Error("the time is over");
    },
  ],
  ["is no list and no package", () => Response.json("something else")],
] as const) {
  for (const [what, address] of [
    ["the list of the releases", LIST],
    ["the package", "https://github.com/"],
  ] as const) {
    test(`GitHub does not answer: the comparison fails when ${what} ${answer}`, async (context) => {
      const world = worldOf(context);
      publish(world, "0.4.1", world.certificates.one);
      world.refusals.set(address, refusal);
      await assert.rejects(compare(world));
    });
  }
}
