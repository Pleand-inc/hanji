import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";

import { commandsThatVerify } from "hanji-bundle/checks";
import type { Command, Start } from "hanji-bundle/command";
import { distributionOf } from "hanji-bundle/distribution";
import {
  type Information,
  propertyListOfEach,
  versionNamedBy,
} from "hanji-bundle/information";
import {
  NAME_OF_THE_BUNDLE,
  placeOfAProgram,
  placeOfTheInformation,
  placeOfTheService,
} from "hanji-bundle/layout";
import { IDENTIFIER_OF_THE_PACKAGE, PROGRAMS } from "hanji-bundle/programs";

export const FOLDER_OF_THE_APPS = "/Applications";

export const DITTO = "/usr/bin/ditto";

export const PKGUTIL = "/usr/sbin/pkgutil";

const NAME_OF_THE_COMPONENT = "hanji.pkg";

const SCRIPTS_OF_THE_PACKAGE = join(
  import.meta.dirname,
  "scripts-of-the-package",
);

const BUNDLES_OF_THE_PACKAGE = [
  NAME_OF_THE_BUNDLE,
  placeOfTheService(NAME_OF_THE_BUNDLE),
];

function howABundleIsInstalled(place: string) {
  return {
    RootRelativeBundlePath: place,
    BundleIsRelocatable: false,
    BundleIsVersionChecked: false,
    BundleOverwriteAction: "upgrade",
  } satisfies Information;
}

export function nameOfThePackage(version: string) {
  return `hanji-setup-${version}.pkg` as const;
}

export function placeOfTheAppIn(unpacked: string) {
  return join(unpacked, NAME_OF_THE_COMPONENT, "Payload", NAME_OF_THE_BUNDLE);
}

function refuseAnAppThatIsNotWhole(app: string, start: Start) {
  for (const program of PROGRAMS) {
    if (!existsSync(placeOfAProgram(app, program))) {
      throw new Error(`${app} lacks ${program}`);
    }
  }
  for (const command of commandsThatVerify(app)) {
    try {
      start(command);
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      throw new Error(`${command.words.at(-1)} is not whole: ${reason}`, {
        cause: error,
      });
    }
  }
}

function commandsThatPack(scratch: string, version: string) {
  const properties = join(scratch, "properties.plist");
  const distribution = join(scratch, "distribution.xml");
  writeFileSync(
    properties,
    propertyListOfEach(BUNDLES_OF_THE_PACKAGE.map(howABundleIsInstalled)),
  );
  writeFileSync(distribution, distributionOf(version, NAME_OF_THE_COMPONENT));
  return [
    {
      program: "/usr/bin/pkgbuild",
      words: [
        "--root",
        join(scratch, "root"),
        "--component-plist",
        properties,
        "--scripts",
        SCRIPTS_OF_THE_PACKAGE,
        "--install-location",
        FOLDER_OF_THE_APPS,
        "--identifier",
        IDENTIFIER_OF_THE_PACKAGE,
        "--version",
        version,
        join(scratch, NAME_OF_THE_COMPONENT),
      ],
    },
    {
      program: "/usr/bin/productbuild",
      words: [
        "--distribution",
        distribution,
        "--package-path",
        scratch,
        join(scratch, nameOfThePackage(version)),
      ],
    },
  ] satisfies Command[];
}

export function makeThePackage(app: string, into: string, start: Start) {
  refuseAnAppThatIsNotWhole(app, start);
  const version = versionNamedBy(placeOfTheInformation(app), start);
  mkdirSync(into, { recursive: true });
  const scratch = mkdtempSync(join(into, ".hanji-package-"));
  try {
    start({
      program: DITTO,
      words: [app, join(scratch, "root", NAME_OF_THE_BUNDLE)],
    });
    for (const command of commandsThatPack(scratch, version)) {
      start(command);
    }
    const place = join(into, nameOfThePackage(version));
    renameSync(join(scratch, nameOfThePackage(version)), place);
    return place;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
