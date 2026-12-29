import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { count, fromZero } from "code-checks/values/sets";
import * as z from "zod";

const moment = kindOf(["momentOfAListing"], fromZero);

const listingsAlike = kindOf(["listingsAlike"], count);

type Moment = Kind<typeof moment>;

type Alike = Kind<typeof listingsAlike>;

const span = z.object({
  begun: z.custom<Moment>(moment.is),
  ended: z.custom<Moment>(moment.is),
});

export const listOfListings = z.array(
  z.object({
    files: z.record(z.string(), z.string()),
    first: span,
    last: span,
    alike: z.custom<Alike>(listingsAlike.is),
  }),
);

export type Listing = z.infer<typeof listOfListings>[number];

type Files = Listing["files"];

export type BothApps = { before: Files; after: Files };

function holdsAll(files: Files, wanted: Files) {
  return Object.entries(wanted).every(([path, node]) => files[path] === node);
}

function isTheSame(one: Files, other: Files) {
  return holdsAll(one, other) && holdsAll(other, one);
}

function pathsOf(files: Files) {
  return Object.keys(files).join(", ") || "nothing";
}

function refuseAnotherStart([first]: Listing[], before: Files) {
  if (first === undefined || !isTheSame(first.files, before)) {
    throw new Error("the first listing does not hold the app from before");
  }
}

function refuseAnAppThatGetsFilesBack(listings: Listing[]) {
  for (const [place, { files }] of listings.entries()) {
    const earlier = listings[place - 1]?.files ?? files;
    if (!holdsAll(earlier, files)) {
      throw new Error(
        `before the first file of the package a listing held ${pathsOf(files)} after one with ${pathsOf(earlier)}`,
      );
    }
  }
}

function refuseAPartOfThePackage([first, ...later]: Listing[], after: Files) {
  const isRepeated = first !== undefined && plain(first.alike) > 1;
  const begunAfterIt = isRepeated ? [first, ...later] : later;
  for (const { files } of begunAfterIt) {
    if (!isTheSame(files, after)) {
      throw new Error(
        `after the first file of the package a listing held ${pathsOf(files)}, and not the files of the package`,
      );
    }
  }
}

function placeOfTheFirstWithAFileOf(after: Files, listings: Listing[]) {
  const nodes = new Set(Object.values(after));
  const place = listings.findIndex(({ files }) =>
    Object.values(files).some((node) => nodes.has(node)),
  );
  if (place === -1) {
    throw new Error("no listing holds a file of the package");
  }
  return place;
}

function millisecondsWithoutAWholeApp(
  listings: Listing[],
  { before, after }: BothApps,
) {
  const last = listings.findLast(({ files }) => isTheSame(files, before));
  const first = listings.find(({ files }) => isTheSame(files, after));
  if (last === undefined || first === undefined) {
    throw new Error("no listing holds all files of the package");
  }
  return plain(first.first.ended) - plain(last.last.begun);
}

function millisecondsWithoutAFile(listings: Listing[]) {
  return listings
    .filter(({ files }) => Object.keys(files).length === 0)
    .map(({ first, last }) => plain(last.ended) - plain(first.begun))
    .reduce((sum, length) => sum + length, 0);
}

export function whatTheListingsShow(listings: Listing[], apps: BothApps) {
  refuseAnotherStart(listings, apps.before);
  const arrival = placeOfTheFirstWithAFileOf(apps.after, listings);
  refuseAnAppThatGetsFilesBack(listings.slice(0, arrival));
  refuseAPartOfThePackage(listings.slice(arrival), apps.after);
  const all = listingsAlike.sum(listings.map(({ alike }) => alike));
  const lacking = millisecondsWithoutAWholeApp(listings, apps);
  const empty = millisecondsWithoutAFile(listings);
  return `in ${plain(all)} listings the app was not whole for ${lacking.toFixed(1)} ms, and held no file for ${empty.toFixed(1)} ms of them` as const;
}
