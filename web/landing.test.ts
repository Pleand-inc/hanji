import assert from "node:assert/strict";
import {
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import { makeTheBundle } from "hanji-bundle/bundling";
import { makeTheCertificate } from "hanji-bundle/certificate";
import {
  CARGO_OF_RUSTUP,
  ComputerOfATest,
  repositoryIn,
} from "hanji-bundle/world-of-a-test";
import {
  FILES_OF_THE_REPOSITORY,
  type SourceFile,
} from "hanji-web/configuration-files";
import { failureOf } from "hanji-web/failure-of-a-test";
import { withTheText } from "hanji-web/files-of-a-test";
import {
  FOLDER_OF_CARGO,
  FOLDER_OF_THE_LANDING,
  FOLDER_OF_THE_SOURCES,
  FOLDER_OF_THE_WEB,
  REPOSITORY,
} from "hanji-web/folders";
import { drawingsOf } from "hanji-web/started-module";
import {
  COMMANDS_OF_THE_PAGE,
  NAME_OF_THE_WINDOW,
} from "hanji-web/words-of-a-test";
import {
  EXAMPLE_OF_THE_LANDING,
  writeTheLanding,
} from "hanji-web/writing-the-landing";
import * as z from "zod";

const BUILT_PAGE = readFileSync(
  join(FOLDER_OF_THE_LANDING, "index.html"),
  "utf8",
);

const PAGE_FROM_BEFORE = "the page from before";

const DRAWING_IN_THE_PAGE = /srcdoc="(?<text>[^"]*)"/gu;

const PROGRAMS_OF_MACOS = [
  "codesign",
  "iconutil",
  "openssl",
  "plutil",
  "security",
  "sips",
].map((name) => `/usr/bin/${name}`);

const FAMILIES_OF_THE_SYSTEM = new Set([
  "cursive",
  "fantasy",
  "monospace",
  "sans-serif",
  "serif",
  "system-ui",
  "ui-monospace",
  "ui-rounded",
  "ui-sans-serif",
  "ui-serif",
]);

const NAMES_OF_COLORS =
  "aliceblue|antiquewhite|aqua|aquamarine|azure|beige|bisque|black|blanchedalmond|blue|blueviolet|brown|burlywood|cadetblue|chartreuse|chocolate|coral|cornflowerblue|cornsilk|crimson|cyan|darkblue|darkcyan|darkgoldenrod|darkgray|darkgreen|darkgrey|darkkhaki|darkmagenta|darkolivegreen|darkorange|darkorchid|darkred|darksalmon|darkseagreen|darkslateblue|darkslategray|darkslategrey|darkturquoise|darkviolet|deeppink|deepskyblue|dimgray|dimgrey|dodgerblue|firebrick|floralwhite|forestgreen|fuchsia|gainsboro|ghostwhite|gold|goldenrod|gray|green|greenyellow|grey|honeydew|hotpink|indianred|indigo|ivory|khaki|lavender|lavenderblush|lawngreen|lemonchiffon|lightblue|lightcoral|lightcyan|lightgoldenrodyellow|lightgray|lightgreen|lightgrey|lightpink|lightsalmon|lightseagreen|lightskyblue|lightslategray|lightslategrey|lightsteelblue|lightyellow|lime|limegreen|linen|magenta|maroon|mediumaquamarine|mediumblue|mediumorchid|mediumpurple|mediumseagreen|mediumslateblue|mediumspringgreen|mediumturquoise|mediumvioletred|midnightblue|mintcream|mistyrose|moccasin|navajowhite|navy|oldlace|olive|olivedrab|orange|orangered|orchid|palegoldenrod|palegreen|paleturquoise|palevioletred|papayawhip|peachpuff|peru|pink|plum|powderblue|purple|rebeccapurple|red|rosybrown|royalblue|saddlebrown|salmon|sandybrown|seagreen|seashell|sienna|silver|skyblue|slateblue|slategray|slategrey|snow|springgreen|steelblue|tan|teal|thistle|tomato|transparent|turquoise|violet|wheat|white|whitesmoke|yellow|yellowgreen";

const WRITTEN_COLORS = [
  /#[0-9a-f]{3,8}\b/giu,
  /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|color-mix|light-dark|device-cmyk)\(/giu,
  new RegExp(`(?<![-\\w])(?:${NAMES_OF_COLORS})(?![-\\w(])`, "giu"),
];

function folderOf(context: TestContext) {
  const folder = mkdtempSync(join(tmpdir(), "hanji-landing-of-a-test-"));
  context.after(() => {
    rmSync(folder, { recursive: true, force: true });
  });
  return folder;
}

function folderWithAPage(context: TestContext) {
  const folder = folderOf(context);
  writeFileSync(join(folder, "index.html"), PAGE_FROM_BEFORE);
  return folder;
}

function withoutTheDrawings(page: string) {
  return page.replaceAll(DRAWING_IN_THE_PAGE, "");
}

function documentsIn(page: string) {
  return [...page.matchAll(DRAWING_IN_THE_PAGE)].map(({ groups }) =>
    (groups?.text ?? "").replaceAll("&quot;", '"').replaceAll("&amp;", "&"),
  );
}

function valuesOf(attribute: string, page: string) {
  return [
    ...withoutTheDrawings(page).matchAll(
      new RegExp(`\\s${attribute}="(?<value>[^"]*)"`, "gu"),
    ),
  ].map(({ groups }) => groups?.value);
}

function stylesOf(page: string) {
  const styles = /<style>(?<text>.*?)<\/style>/su.exec(withoutTheDrawings(page))
    ?.groups?.text;
  assert.ok(styles !== undefined);
  return styles;
}

function colorsIn(source: string) {
  return WRITTEN_COLORS.flatMap((color) => source.match(color) ?? []);
}

function wordsOf(markup: string) {
  return markup.replaceAll(/<[^>]+>/gu, "").replaceAll("&nbsp;", " ");
}

function sentenceOfTheNeeds() {
  const sentence = /The build needs[^<]*/u.exec(BUILT_PAGE)?.[0];
  assert.ok(sentence !== undefined);
  return wordsOf(sentence);
}

function drawingOfTheLanding(files: SourceFile[]) {
  const drawing = drawingsOf(files).find(
    ({ name }) => name === EXAMPLE_OF_THE_LANDING,
  );
  assert.ok(drawing);
  return drawing;
}

function withAnotherName(name: string, other: string) {
  return FILES_OF_THE_REPOSITORY.map((file) => ({
    name: file.name,
    text: file.text.replaceAll(name, other),
  }));
}

function assertLeavesThePageFromBefore(
  context: TestContext,
  files: SourceFile[],
) {
  const folder = folderWithAPage(context);
  const failure = failureOf(() => writeTheLanding(files, folder));
  assert.deepEqual(readdirSync(folder), ["index.html"]);
  assert.equal(
    readFileSync(join(folder, "index.html"), "utf8"),
    PAGE_FROM_BEFORE,
  );
  return failure;
}

test("A folder from before: the folder holds the new page and nothing else", (context) => {
  const folder = folderWithAPage(context);
  writeFileSync(join(folder, "old.html"), "");
  writeTheLanding(FILES_OF_THE_REPOSITORY, folder);
  assert.deepEqual(readdirSync(folder), ["index.html"]);
  assert.equal(readFileSync(join(folder, "index.html"), "utf8"), BUILT_PAGE);
});

test("Files that do not hold: the build names the file with the line and the column, and leaves the page from before", (context) => {
  const failure = assertLeavesThePageFromBefore(
    context,
    withTheText("window.scm", (text) =>
      text.replace("(terminals look))))", "(terminals look)))"),
    ),
  );
  assert.match(failure, /^window\.scm:\d+:\d+: /u);
});

for (const { missing, files } of [
  {
    missing: EXAMPLE_OF_THE_LANDING,
    files: withAnotherName(EXAMPLE_OF_THE_LANDING, "창/작은 창"),
  },
  {
    missing: "color-text-quiet",
    files: withAnotherName(":color-text-quiet", ":color-text-calm"),
  },
  {
    missing: "radius-control",
    files: withAnotherName(":radius-control", ":radius-of-a-control"),
  },
  {
    missing: ":background",
    files: withTheText("options.scm", (text) =>
      text.replace(':background "#ffffff"', ""),
    ),
  },
]) {
  test(`Something that the page takes is missing: the build names ${missing} and leaves the page from before`, (context) => {
    const failure = assertLeavesThePageFromBefore(context, files);
    assert.ok(failure.includes(missing), failure);
  });
}

test("The words of the attributes: only the window has a name, and each content is a setting", () => {
  assert.deepEqual(valuesOf("aria-label", BUILT_PAGE), [NAME_OF_THE_WINDOW]);
  assert.deepEqual(valuesOf("alt", BUILT_PAGE), [""]);
  assert.deepEqual(valuesOf("title", BUILT_PAGE), []);
  assert.deepEqual(valuesOf("content", BUILT_PAGE), [
    "width=device-width",
    "light dark",
  ]);
});

test("The lines of the commands: each of the five lines holds one command whole", () => {
  const block = /<pre>(?<text>.*?)<\/pre>/su.exec(BUILT_PAGE)?.groups?.text;
  assert.deepEqual(wordsOf(block ?? "").split("\n"), COMMANDS_OF_THE_PAGE);
});

test("The needs and `package.json`: the page names the version of Node and the package manager", () => {
  const { devEngines } = z
    .object({
      devEngines: z.object({
        packageManager: z.object({ name: z.string() }),
        runtime: z.object({ name: z.literal("node"), version: z.string() }),
      }),
    })
    .parse(JSON.parse(readFileSync(join(REPOSITORY, "package.json"), "utf8")));
  const [version] = devEngines.runtime.version.split(".");
  const needs = sentenceOfTheNeeds();
  assert.ok(needs.includes(` Node ${version},`), "web/landing/page.html");
  assert.ok(
    needs.includes(` ${devEngines.packageManager.name},`),
    "web/landing/page.html",
  );
});

test("The needs and the programs that the build starts: the page names each that neither macOS nor another need brings", (context) => {
  const folder = folderOf(context);
  const computer = new ComputerOfATest(folder);
  const listingWithACertificate = computer.listing;
  computer.listing = "";
  makeTheCertificate(folder, computer.start);
  computer.listing = listingWithACertificate;
  makeTheBundle(
    { repository: repositoryIn(folder), into: join(folder, "bundle") },
    computer.start,
  );
  const started = new Set(computer.started.map(({ program }) => program));
  const madeByTheBuild = [...started].filter((program) =>
    program.startsWith(folder),
  );
  assert.ok(madeByTheBuild.length > 0);
  assert.deepEqual(
    [...started].filter((program) => !program.startsWith(folder)).toSorted(),
    [
      "git",
      "rustup",
      "swiftc",
      CARGO_OF_RUSTUP.program,
      "/usr/bin/lipo",
      ...PROGRAMS_OF_MACOS,
    ].toSorted(),
  );
  for (const { program, words } of computer.started) {
    if (program === "swiftc") {
      assert.ok(words.includes("-strict-memory-safety"));
    }
  }
  const needs = sentenceOfTheNeeds();
  for (const need of [
    "macOS",
    "Git",
    "rustup",
    "a compiler for Swift 6.2 or later",
  ]) {
    assert.ok(needs.includes(need), need);
  }
});

test("The page and the README: the README names the needs and the commands of the page", () => {
  const section = readFileSync(join(REPOSITORY, "README.md"), "utf8")
    .split(/^## /mu)
    .find((text) => text.startsWith("Building the app\n"));
  assert.ok(section !== undefined);
  assert.ok(section.includes(sentenceOfTheNeeds()));
  assert.ok(section.includes(`\n${COMMANDS_OF_THE_PAGE.join("\n")}\n`));
});

test("The files of the repository: the page holds the two documents of the module as they were given", () => {
  const { light, dark } = drawingOfTheLanding(FILES_OF_THE_REPOSITORY);
  assert.deepEqual(documentsIn(BUILT_PAGE), [light, dark]);
});

test("A changed file: the light document holds the new value in place of the old one", (context) => {
  const files = withTheText("tokens.scm", (text) =>
    text.replace(
      ':color-background-shown "#dcdce2"',
      ':color-background-shown "#123456"',
    ),
  );
  const page = readFileSync(writeTheLanding(files, folderOf(context)), "utf8");
  const [before = ""] = documentsIn(BUILT_PAGE);
  const [light, dark] = documentsIn(page);
  assert.ok(before.includes("#dcdce2"));
  assert.equal(light, before.replaceAll("#dcdce2", "#123456"));
  assert.equal(dark, documentsIn(BUILT_PAGE)[1]);
});

test("A colour in the sources: none is written as a number, as a function or by its name", () => {
  const sources = [
    join(FOLDER_OF_THE_SOURCES, "page.html"),
    join(FOLDER_OF_THE_SOURCES, "look.css"),
    join(FOLDER_OF_THE_WEB, "copy-the-commands.ts"),
    join(FOLDER_OF_THE_WEB, "landing.ts"),
  ];
  assert.deepEqual(colorsIn("a{color:RED;b:#fff;c:rgb(0 0 0);d:tan(1)}"), [
    "#fff",
    "rgb(",
    "RED",
  ]);
  for (const source of sources) {
    assert.deepEqual(colorsIn(readFileSync(source, "utf8")), [], source);
  }
});

test("The styles of a selection: the page sets none", () => {
  assert.doesNotMatch(withoutTheDrawings(BUILT_PAGE), /::(?:-moz-)?selection/u);
});

test("The icons: that of the document and that in the head hold their picture in the page", () => {
  const picture = `data:image/png;base64,${readFileSync(
    join(FOLDER_OF_THE_SOURCES, "icon.png"),
  ).toString("base64")}`;
  assert.deepEqual(valuesOf("src", BUILT_PAGE), [picture]);
  assert.deepEqual(
    [...BUILT_PAGE.matchAll(/<link rel="icon"[^>]*>/gu)].flatMap(([link]) =>
      valuesOf("href", link),
    ),
    [picture],
  );
});

test("The fonts: each family is one of the system, and the styles load no font", () => {
  const styles = stylesOf(BUILT_PAGE);
  const families = [
    ...styles.matchAll(/\bfont(?:-family)?:\s*(?<value>[^;}]+)/gu),
  ]
    .map(({ groups }) => groups?.value ?? "")
    .filter((value) => value !== "inherit")
    .flatMap((value) =>
      value.split(",").map((family) => family.trim().split(" ").at(-1) ?? ""),
    );
  assert.ok(families.length > 0);
  assert.deepEqual(
    families.filter((family) => !FAMILIES_OF_THE_SYSTEM.has(family)),
    [],
  );
  assert.doesNotMatch(styles, /@font-face|@import|url\(/u);
});

test("The built page: it names no folder of the person who built it", () => {
  assert.deepEqual(
    [homedir(), FOLDER_OF_CARGO, REPOSITORY].filter((folder) =>
      BUILT_PAGE.includes(folder),
    ),
    [],
  );
});
