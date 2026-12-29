import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { Start } from "hanji-bundle/command";
import { PKGUTIL, placeOfTheAppIn } from "hanji-bundle/package";
import { certificateThatSigned } from "hanji-bundle/signing";
import * as z from "zod";

export const NEWEST_PACKAGE = "hanji-setup.pkg";

const TAG_OF_A_VERSION = /^v(\d+\.\d+\.\d+)$/;

const RELEASES_OF_A_PAGE = 100;

const MILLISECONDS_FOR_AN_ANSWER = 120_000;

const listOfReleases = z.array(
  z.object({
    tag_name: z.string(),
    assets: z.array(
      z.object({ name: z.string(), browser_download_url: z.url() }),
    ),
  }),
);

type Release = z.infer<typeof listOfReleases>[number];

export type Fetch = (
  address: string,
  settings: RequestInit,
) => Promise<Response>;

export type OnGitHub = { repository: string; token: string; fetchOf: Fetch };

async function answerFrom(
  address: string,
  fetchOf: Fetch,
  headers: Record<string, string>,
) {
  const answer = await fetchOf(address, {
    headers: { "user-agent": "hanji", ...headers },
    signal: AbortSignal.timeout(MILLISECONDS_FOR_AN_ANSWER),
  });
  if (!answer.ok) {
    throw new Error(`${address} answered with ${answer.status}`);
  }
  return answer;
}

async function releasesOn({ repository, token, fetchOf }: OnGitHub) {
  const releases = new Array<Release>();
  let isTheLastPage = false;
  for (let page = 1; !isTheLastPage; page += 1) {
    const answer = await answerFrom(
      `https://api.github.com/repos/${repository}/releases?per_page=${RELEASES_OF_A_PAGE}&page=${page}`,
      fetchOf,
      {
        accept: "application/vnd.github+json",
        authorization: `Bearer ${token}` satisfies string,
      },
    );
    const listed = listOfReleases.parse(await answer.json());
    releases.push(...listed);
    isTheLastPage = listed.length < RELEASES_OF_A_PAGE;
  }
  return releases;
}

function packagesOf(releases: Release[]) {
  return releases.flatMap(({ tag_name, assets }) => {
    const [, version] = TAG_OF_A_VERSION.exec(tag_name) ?? [];
    const asset = assets.find(({ name }) => name === NEWEST_PACKAGE);
    return version === undefined || asset === undefined
      ? []
      : [{ version, address: asset.browser_download_url }];
  });
}

async function packageOfTheReleaseBefore(onGitHub: OnGitHub) {
  return packagesOf(await releasesOn(onGitHub))
    .toSorted((one, other) =>
      one.version.localeCompare(other.version, "en", { numeric: true }),
    )
    .at(-1);
}

async function unpackInto(scratch: string, address: string, fetchOf: Fetch) {
  const answer = await answerFrom(address, fetchOf, {});
  const file = join(scratch, NEWEST_PACKAGE);
  writeFileSync(file, new Uint8Array(await answer.arrayBuffer()));
  return {
    program: PKGUTIL,
    words: ["--expand-full", file, join(scratch, "unpacked")],
  };
}

function fingerprintOf(app: string, scratch: string, start: Start) {
  mkdirSync(scratch);
  return certificateThatSigned(app, scratch, start).fingerprint256;
}

export async function compareWithTheReleaseBefore(
  app: string,
  onGitHub: OnGitHub,
  start: Start,
) {
  const before = await packageOfTheReleaseBefore(onGitHub);
  if (before === undefined) {
    return "no release has a package yet";
  }
  const { version, address } = before;
  const scratch = mkdtempSync(join(tmpdir(), "hanji-release-before-"));
  try {
    start(await unpackInto(scratch, address, onGitHub.fetchOf));
    const appOfBefore = placeOfTheAppIn(join(scratch, "unpacked"));
    const ofBefore = fingerprintOf(appOfBefore, join(scratch, "before"), start);
    const ofTheApp = fingerprintOf(app, join(scratch, "now"), start);
    if (ofTheApp !== ofBefore) {
      throw new Error(
        `the app is signed with ${ofTheApp}, and the release ${version} with ${ofBefore}: macOS would ask each person for the permissions again`,
      );
    }
    return `the release ${version} has the same certificate` as const;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
