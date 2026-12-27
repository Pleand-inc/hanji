import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { BrowserOfATest, type Visit } from "hanji-web/browser-of-a-test";
import {
  type Appearance,
  APPEARANCES,
  colorsOfHanji,
  computedFormOf,
  contrastOf,
} from "hanji-web/colors-of-a-test";
import {
  FILES_OF_THE_REPOSITORY,
  type SourceFile,
} from "hanji-web/configuration-files";
import { BYTES_OF_THE_MODULE } from "hanji-web/started-module";
import {
  ADDRESS_OF_THE_SOURCE,
  COMMANDS_OF_THE_PAGE,
  NAME_OF_THE_WINDOW,
  TITLE_OF_THE_PAGE,
  WORDS_OF_THE_PAGE,
  WORDS_WITHOUT_THE_BUTTON,
} from "hanji-web/words-of-a-test";
import { writeTheLanding } from "hanji-web/writing-the-landing";
import type { Page } from "playwright-core";

const browser = new BrowserOfATest();

const VIEWPORTS = {
  smallest: { width: 320, height: 640 },
  phone: { width: 390, height: 844 },
  tablet: { width: 768, height: 1024 },
  laptop: { width: 1024, height: 768 },
  desktop: { width: 1440, height: 900 },
} as const;

const SCRIPTS_OFF = { javaScriptEnabled: false } satisfies Visit;

const WITH_SCRIPTS_AND_WITHOUT = [
  { scripts: "with scripts", visit: {} },
  { scripts: "without scripts", visit: SCRIPTS_OFF },
] satisfies { scripts: string; visit: Visit }[];

const LINKS = [
  "GitHub",
  "See how to get hanji",
  "See the source on GitHub",
  "See the source on GitHub",
];

const MAIN_ACTION = "See how to get hanji";

const RESULTS = [
  { word: "Copied", visit: {} },
  { word: "Selected", visit: { refusesTheClipboard: true } },
] as const satisfies { word: string; visit: Visit }[];

const SHOWN_BY_APPEARANCE = {
  light: { ground: "#ffffff", drawing: "drawing-in-light" },
  dark: { ground: "#1c1c1e", drawing: "drawing-in-dark" },
} as const satisfies Record<Appearance, object>;

function wordsShown(page: Page) {
  return page.evaluate(() => {
    const holders = "p, h1, h2, h3, figcaption, a, button, code > span";
    const texts = document.createTreeWalker(
      document.body,
      NodeFilter.SHOW_TEXT,
    );
    const words = new Array<{ holder: Element; text: string }>();
    while (texts.nextNode()) {
      const { textContent, parentElement } = texts.currentNode;
      if (parentElement === null || textContent === null) continue;
      if (parentElement.closest("script") !== null) continue;
      if (!parentElement.checkVisibility() || textContent.trim() === "") {
        continue;
      }
      const holder = parentElement.closest(holders) ?? parentElement;
      const last = words.at(-1);
      if (last?.holder === holder) last.text += textContent;
      else words.push({ holder, text: textContent });
    }
    return words.map(({ text }) => text.replaceAll("\u00a0", " "));
  });
}

function drawingsShown(page: Page) {
  return page.evaluate(() =>
    [...document.querySelectorAll("iframe")]
      .filter((frame) => frame.checkVisibility())
      .map((frame) => ({
        name: frame.className,
        isDrawn:
          frame.contentDocument?.body.innerText.includes("로그인") === true &&
          frame.getBoundingClientRect().width > 200,
      })),
  );
}

function groundOfThePage(page: Page) {
  return page.evaluate(
    () => getComputedStyle(document.documentElement).backgroundColor,
  );
}

async function assertHasTheAppearance(page: Page, appearance: Appearance) {
  const { ground, drawing } = SHOWN_BY_APPEARANCE[appearance];
  assert.equal(await groundOfThePage(page), computedFormOf(ground));
  assert.deepEqual(await drawingsShown(page), [
    { name: drawing, isDrawn: true },
  ]);
}

function buttonSaying(page: Page, word: string) {
  return page.getByRole("button", { name: word, exact: true });
}

function copyIsDone(page: Page) {
  return page.evaluate(() => navigator.clipboard.readText());
}

function wordOfTheButton(page: Page) {
  return page.evaluate(() => document.querySelector("button")?.textContent);
}

async function stopTheClock(page: Page) {
  await page.clock.install({ time: 0 });
  await page.clock.pauseAt(1000);
}

function listenToTheLiveRegions(page: Page) {
  return page.evaluate(() => {
    const regions = "[aria-live], [role=status], [role=alert], [role=log]";
    const root = document.documentElement;
    root.dataset.told = "";
    new MutationObserver((changes) => {
      for (const { target, addedNodes, type } of changes) {
        const place = target instanceof Element ? target : target.parentElement;
        const words =
          type === "characterData"
            ? target.textContent
            : [...addedNodes].map(({ textContent }) => textContent).join("");
        if (place?.closest(regions) && words !== "") {
          root.dataset.told += `${words};`;
        }
      }
    }).observe(document.body, {
      subtree: true,
      childList: true,
      characterData: true,
    });
  });
}

function wordsTold(page: Page) {
  return page.evaluate(() => document.documentElement.dataset.told);
}

function placesOnThePage(page: Page) {
  return page.evaluate(() =>
    JSON.stringify({
      scrolled: [scrollX, scrollY],
      boxes: [...document.querySelectorAll("body *")].map((element) => [
        element.tagName,
        element.getBoundingClientRect(),
      ]),
    }),
  );
}

function boxOfTheHeading(page: Page) {
  return page.evaluate(() => {
    const heading = document.querySelector("#how-to-get-hanji");
    if (heading === null) throw new Error("the page has no such heading");
    const { left, top, bottom, height } = heading.getBoundingClientRect();
    return {
      top,
      bottom,
      isOnTop:
        document.elementFromPoint(left + 1, top + height / 2) === heading,
      isAtTheEnd:
        Math.abs(
          scrollY + innerHeight - document.documentElement.scrollHeight,
        ) <= 1,
      height: document.documentElement.scrollHeight,
    };
  });
}

function textsAndGrounds(page: Page, selector: string) {
  return page.evaluate((wanted) => {
    const noGround = "rgba(0, 0, 0, 0)";
    return [...document.querySelectorAll(wanted)]
      .filter((element) =>
        [...element.childNodes].some(
          (node) =>
            node.nodeType === Node.TEXT_NODE && node.textContent?.trim() !== "",
        ),
      )
      .filter((element) => element.checkVisibility())
      .map((element) => {
        const { color, backgroundColor, outlineColor } =
          getComputedStyle(element);
        let around = element.parentElement;
        let behind = noGround;
        while (around !== null && behind === noGround) {
          behind = getComputedStyle(around).backgroundColor;
          around = around.parentElement;
        }
        return {
          text: element.textContent,
          color,
          ground: backgroundColor === noGround ? behind : backgroundColor,
          outline: outlineColor,
          groundOfTheOutline: behind,
        };
      });
  }, selector);
}

async function assertCanBeRead(page: Page, selector: string) {
  const texts = await textsAndGrounds(page, selector);
  assert.ok(texts.length > 0, selector);
  for (const { text, color, ground } of texts) {
    assert.ok(contrastOf(color, ground) >= 4.5, `${text} ${selector}`);
  }
}

function colorsShown(page: Page) {
  return page.evaluate(() => {
    const colors = new Set<string>();
    for (const element of document.querySelectorAll("html, body, body *")) {
      if (element instanceof HTMLImageElement) continue;
      if (element instanceof HTMLScriptElement) continue;
      for (const part of [undefined, "::before", "::after"]) {
        const style = getComputedStyle(element, part);
        if (part !== undefined && style.content === "none") continue;
        colors.add(style.color);
        if (style.backgroundColor !== "rgba(0, 0, 0, 0)") {
          colors.add(style.backgroundColor);
        }
        if (style.textDecorationLine !== "none") {
          colors.add(style.textDecorationColor);
        }
        if (style.outlineStyle !== "none") colors.add(style.outlineColor);
        for (const side of ["top", "right", "bottom", "left"]) {
          if (style.getPropertyValue(`border-${side}-style`) !== "none") {
            colors.add(style.getPropertyValue(`border-${side}-color`));
          }
        }
      }
    }
    return [...colors];
  });
}

function radiiShown(page: Page) {
  return page.evaluate(() => {
    const radii = new Set<string>();
    for (const element of document.querySelectorAll("html, body, body *")) {
      if (element instanceof HTMLImageElement) continue;
      for (const part of [undefined, "::before", "::after"]) {
        const style = getComputedStyle(element, part);
        for (const corner of [
          "top-left",
          "top-right",
          "bottom-right",
          "bottom-left",
        ]) {
          radii.add(style.getPropertyValue(`border-${corner}-radius`));
        }
      }
    }
    return [...radii].toSorted();
  });
}

function pageFrom(files: SourceFile[]) {
  const folder = mkdtempSync(join(tmpdir(), "hanji-landing-of-a-test-"));
  try {
    return readFileSync(writeTheLanding(files, folder), "utf8");
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

test("The words of the built page: they are those of the table in its order, and nothing else", () =>
  browser.open({}, async (page) => {
    assert.equal(await page.title(), TITLE_OF_THE_PAGE);
    assert.deepEqual(await wordsShown(page), WORDS_OF_THE_PAGE);
  }));

for (const viewport of [VIEWPORTS.phone, VIEWPORTS.desktop]) {
  test(`The place of the window: it stands between the main action and its caption in a window ${viewport.width} pixels wide`, () =>
    browser.open({ viewport }, async (page) => {
      const place = await page.evaluate(() => {
        const picture = document.querySelector("[role=img]");
        const action = document.querySelector(".main-action");
        const caption = picture?.nextElementSibling;
        if (!picture || !action || !caption) throw new Error("a part is gone");
        return {
          caption: caption.textContent,
          comesAfterTheAction:
            action.compareDocumentPosition(picture) ===
            Node.DOCUMENT_POSITION_FOLLOWING,
          space:
            caption.getBoundingClientRect().top -
            picture.getBoundingClientRect().bottom,
        };
      });
      assert.match(place.caption, /^The agent in the tab marked\s◆/u);
      assert.ok(place.comesAfterTheAction);
      assert.ok(place.space >= 0);
    }));
}

test("The headings: the statement, two sections and three blocks", () =>
  browser.open({}, async (page) => {
    const headings = await page.evaluate(() =>
      [...document.querySelectorAll("h1,h2,h3,h4,h5,h6,[role=heading]")].map(
        ({ tagName, textContent }) =>
          `${tagName} ${textContent.replaceAll("\u00a0", " ")}`,
      ),
    );
    assert.deepEqual(headings, [
      "H1 A macOS terminal that runs several coding agents and shows which ones wait for you",
      "H2 What hanji does",
      "H3 One tab for each agent",
      "H3 A shell under the agent",
      "H3 Settings you change line by line",
      "H2 How to get hanji",
    ]);
  }));

test("A browser in Korean: the document names English and has the words of a browser in English", async () => {
  for (const locale of ["en-US", "ko-KR"]) {
    await browser.open({ locale }, async (page) => {
      assert.equal(await page.evaluate(() => navigator.language), locale);
      assert.equal(
        await page.evaluate(() => document.documentElement.lang),
        "en",
      );
      assert.deepEqual(await wordsShown(page), WORDS_OF_THE_PAGE);
    });
  }
});

test("What can be pressed or filled in: the button `Copy`, and nothing else", () =>
  browser.open({}, async (page) => {
    const things = await page.evaluate(() =>
      [
        ...document.querySelectorAll(
          "button, form, input, select, textarea, summary, [contenteditable], [role=button], [role=textbox]",
        ),
      ].map(({ tagName, textContent }) => `${tagName} ${textContent}`),
    );
    assert.deepEqual(things, ["BUTTON Copy"]);
  }));

test("Where the links lead: three to the source, and the main action", () =>
  browser.open({}, async (page) => {
    const links = await page.evaluate(() =>
      [...document.querySelectorAll("a, area, [role=link]")].map((link) => [
        link.textContent,
        link.getAttribute("href"),
      ]),
    );
    assert.deepEqual(
      links,
      LINKS.map((name) => [
        name,
        name === MAIN_ACTION ? "#how-to-get-hanji" : ADDRESS_OF_THE_SOURCE,
      ]),
    );
  }));

test("A press of each link: its address opens in the tab of the page", async () => {
  for (const place of LINKS.keys()) {
    await browser.open({}, async (page) => {
      const context = page.context();
      await context.route("https://github.com/**", (route) =>
        route.fulfill({ contentType: "text/html", body: "the source" }),
      );
      const expected = new URL(
        LINKS[place] === MAIN_ACTION
          ? "#how-to-get-hanji"
          : ADDRESS_OF_THE_SOURCE,
        page.url(),
      ).href;
      await page.getByRole("link").nth(place).click();
      await page.waitForURL(expected);
      assert.equal(context.pages().length, 1);
    });
  }
  await browser.open({}, async (page) => {
    assert.equal(await page.locator("[target]").count(), 0);
  });
});

for (const { scripts, visit } of WITH_SCRIPTS_AND_WITHOUT) {
  test(`A press of the main action: the heading stands at the upper edge ${scripts}`, () =>
    browser.open({ ...visit, viewport: VIEWPORTS.phone }, async (page) => {
      await page.getByRole("link", { name: MAIN_ACTION }).click();
      await page.waitForURL(/#how-to-get-hanji$/u);
      const { top, isOnTop } = await boxOfTheHeading(page);
      assert.ok(Math.abs(top) <= 1, String(top));
      assert.ok(isOnTop);
    }));
}

test("The page ends before the heading is at the upper edge: the page is scrolled to its end", () =>
  browser.open({}, async (page) => {
    const before = await boxOfTheHeading(page);
    const height = Math.ceil(before.height - before.top) + 100;
    assert.ok(height < before.height);
    await page.setViewportSize({ width: 1440, height });
    await page.getByRole("link", { name: MAIN_ACTION }).click();
    await page.waitForURL(/#how-to-get-hanji$/u);
    const after = await boxOfTheHeading(page);
    assert.ok(after.isAtTheEnd);
    assert.ok(after.isOnTop);
    assert.ok(after.top > 1 && after.bottom < height);
  }));

for (const reducedMotion of ["reduce", "no-preference"] as const) {
  test(`The frames after the press: the page is at its new place at once with prefers-reduced-motion: ${reducedMotion}`, () =>
    browser.open({ reducedMotion, viewport: VIEWPORTS.phone }, async (page) => {
      const places = await page.evaluate(
        () =>
          new Promise<string>((done) => {
            const read = new Set([scrollY]);
            const readInEachFrame = () => {
              read.add(scrollY);
              if (performance.now() - start < 1000) {
                requestAnimationFrame(readInEachFrame);
              } else {
                done([...read].join(" "));
              }
            };
            const start = performance.now();
            document.querySelector<HTMLElement>(".main-action")?.click();
            requestAnimationFrame(readInEachFrame);
          }),
      );
      const [first, last, ...between] = places.split(" ");
      assert.equal(first, "0");
      assert.notEqual(last ?? "0", "0");
      assert.deepEqual(between, []);
    }));
}

test("The page on another host: it has one canonical link, to its own address", () =>
  browser.open({}, async (page) => {
    assert.ok(page.url().startsWith("http://127.0.0.1"));
    assert.deepEqual(
      await page.evaluate(() =>
        [...document.querySelectorAll("link[rel=canonical]")].map((link) =>
          link.getAttribute("href"),
        ),
      ),
      ["https://hanji.salesmaker.co.kr/"],
    );
  }));

test("A host that forbids modules: the drawing is shown and the browser reports no breach", () =>
  browser.open({ policy: "script-src 'unsafe-inline'" }, async (page) => {
    const reported = new Array<string>();
    page.on("console", (message) => reported.push(message.text()));
    page.on("pageerror", (error) => reported.push(error.message));
    await page.reload();
    await buttonSaying(page, "Copy").waitFor();
    await assertHasTheAppearance(page, "light");
    assert.deepEqual(reported, []);
    const text = await page.content();
    const start = BYTES_OF_THE_MODULE.subarray(0, 48);
    for (const form of ["base64", "hex", "latin1"] as const) {
      assert.equal(text.includes(start.toString(form)), false, form);
    }
  }));

for (const viewport of [
  VIEWPORTS.smallest,
  VIEWPORTS.tablet,
  VIEWPORTS.desktop,
]) {
  test(`A narrow and a wide window: the drawing fills its place in a window ${viewport.width} pixels wide`, () =>
    browser.open({ viewport }, async (page) => {
      const { place, drawing, isWhole } = await page.evaluate(() => {
        const frame = document.querySelector("iframe");
        const around = frame?.parentElement;
        const inside = frame?.contentDocument?.documentElement;
        if (!frame || !around || !inside)
          throw new Error("no drawing is shown");
        const [ofThePlace = [], ofTheDrawing = []] = [around, frame]
          .map((element) => element.getBoundingClientRect())
          .map(({ left, top, right, bottom }) => [left, top, right, bottom]);
        return {
          place: ofThePlace,
          drawing: ofTheDrawing,
          isWhole:
            inside.scrollWidth <= frame.clientWidth &&
            inside.scrollHeight <= frame.clientHeight,
        };
      });
      assert.equal(drawing.length, 4);
      for (const [side, edge] of drawing.entries()) {
        assert.ok(Math.abs(edge - (place[side] ?? 0)) < 0.1);
      }
      const [left = 0, top = 0, right = 0, bottom = 0] = drawing;
      assert.ok(Math.abs((right - left) / (bottom - top) - 1.5) < 0.001);
      assert.ok(isWhole);
    }));
}

test("The name of the picture: it names the five tabs of the drawing with their states", () =>
  browser.open({}, async (page) => {
    const picture = page.getByRole("img", {
      name: NAME_OF_THE_WINDOW,
      exact: true,
    });
    assert.equal(await picture.count(), 1);
    const rows = await page.evaluate(() =>
      [
        ...(document
          .querySelector("iframe")
          ?.contentDocument?.querySelectorAll("[role=group]") ?? []),
      ]
        .map((row) => row.getAttribute("aria-label")?.split(", ") ?? [])
        .filter((parts) => parts.length === 3)
        .map(([name, , state]) => `${name} ${state}`),
    );
    assert.deepEqual(rows, [
      "로그인 작업 중",
      "결제 허락 필요",
      "정산 완료",
      "배포 쉬는 중",
      "문서 끝남",
    ]);
  }));

for (const colorScheme of APPEARANCES) {
  test(`What a screen reader is given: one picture and nothing of the drawings, in ${colorScheme}`, () =>
    browser.open({ colorScheme }, async (page) => {
      const session = await page.context().newCDPSession(page);
      const { frameTree } = await session.send("Page.getFrameTree");
      const frames = [
        frameTree.frame.id,
        ...(frameTree.childFrames ?? []).map(({ frame }) => frame.id),
      ];
      assert.equal(frames.length, 3);
      const trees = await Promise.all(
        frames.map((frameId) =>
          session.send("Accessibility.getFullAXTree", { frameId }),
        ),
      );
      const given = trees
        .flatMap(({ nodes }) => nodes)
        .filter(({ ignored }) => !ignored)
        .map(({ role, name }) => ({
          role: String(role?.value),
          name: String(name?.value ?? ""),
        }));
      assert.deepEqual(
        given.filter(({ role }) => role === "image"),
        [{ role: "image", name: NAME_OF_THE_WINDOW }],
      );
      assert.deepEqual(
        given.filter(({ name }) => /로그인|결제|fix-login|새 탭/u.test(name)),
        [],
      );
    }));
}

test("The pointer and the keyboard over the picture: it looks as before, and nothing in it is selected or gets the focus", () =>
  browser.open({}, async (page) => {
    const picture = page.locator(".window");
    const placeOf = (name: string) =>
      page.evaluate((wanted) => {
        const frame = document.querySelector("iframe");
        const row = frame?.contentDocument?.querySelector(
          `[aria-label^="${wanted}, "]`,
        );
        if (!frame || !row) throw new Error("the row is gone");
        const { left, top, width } = frame.getBoundingClientRect();
        const box = row.getBoundingClientRect();
        const scale = width / frame.offsetWidth;
        return {
          x: left + (box.left + 40) * scale,
          y: top + (box.top + box.height / 2) * scale,
        };
      }, name);
    const assertIsAsBefore = async () => {
      assert.ok((await picture.screenshot()).equals(before));
      assert.equal(
        await page.evaluate(() =>
          [window, ...Array.from(window, (_, place) => window[place])]
            .map((one) => one?.getSelection()?.toString())
            .join(""),
        ),
        "",
      );
    };
    const before = await picture.screenshot();
    const first = await placeOf("로그인");
    const last = await placeOf("문서");
    await page.mouse.move(first.x, first.y);
    await assertIsAsBefore();
    await page.mouse.down();
    await assertIsAsBefore();
    await page.mouse.move(last.x, last.y, { steps: 8 });
    await assertIsAsBefore();
    await page.mouse.up();
    await assertIsAsBefore();
    await page.mouse.move(0, 0);
    for (const _ of [...LINKS, "Copy", "the end of the page"]) {
      await page.keyboard.press("Tab");
      assert.equal(
        await page.evaluate(
          () => document.activeElement?.closest(".window") ?? null,
        ),
        null,
      );
      await assertIsAsBefore();
    }
  }));

test("The two appearances: each has its ground and its drawing alone", async () => {
  for (const colorScheme of APPEARANCES) {
    await browser.open({ colorScheme }, (page) =>
      assertHasTheAppearance(page, colorScheme),
    );
  }
});

for (const { scripts, visit } of WITH_SCRIPTS_AND_WITHOUT) {
  test(`A change while the page is open: the page follows it without being loaded again ${scripts}`, () =>
    browser.open({ ...visit, colorScheme: "light" }, async (page) => {
      const asked = browser.asked.length;
      for (const colorScheme of ["dark", "light"] as const) {
        await page.emulateMedia({ colorScheme });
        await assertHasTheAppearance(page, colorScheme);
      }
      assert.equal(browser.asked.length, asked);
    }));
}

for (const colorScheme of APPEARANCES) {
  test(`The colours of the built page: each is one of hanji in ${colorScheme}, at rest, under the pointer and with the focus`, () =>
    browser.open({ colorScheme }, async (page) => {
      const ofHanji = colorsOfHanji(colorScheme);
      const assertAreOfHanji = async (state: string) => {
        const others = (await colorsShown(page)).filter(
          (color) => !ofHanji.has(color),
        );
        assert.deepEqual(others, [], state);
      };
      await buttonSaying(page, "Copy").waitFor();
      await assertAreOfHanji("at rest");
      for (const thing of await page.locator("a, button").all()) {
        await thing.hover();
        await assertAreOfHanji("under the pointer");
        await page.keyboard.press("Tab");
        assert.equal(await page.locator(":focus-visible").count(), 1);
        await assertAreOfHanji("with the focus");
      }
    }));
}

test("The corners of the built page: each is straight or has the radius of hanji", () =>
  browser.open({}, async (page) => {
    const tokens = FILES_OF_THE_REPOSITORY.find(
      ({ name }) => name === "tokens.scm",
    );
    const radius = /:radius-control (?<radius>\d+)/u.exec(tokens?.text ?? "")
      ?.groups?.radius;
    assert.deepEqual(await radiiShown(page), ["0px", `${radius}px`]);
  }));

for (const { colorScheme, text, ground } of [
  { colorScheme: "light", text: "#010203", ground: "#f0f1f2" },
  { colorScheme: "dark", text: "#fdfcfb", ground: "#101112" },
] as const) {
  test(`Another value in the files: the statement, the ground and the corners have it in ${colorScheme}`, () => {
    const changed = {
      "tokens.scm": (file: string) =>
        file
          .replaceAll(/(?<=:color-text-primary )"#1d1d1f"/gu, '"#010203"')
          .replaceAll(/(?<=:color-text-primary )"#e6e6e8"/gu, '"#fdfcfb"')
          .replace(/(?<=:radius-control )\d+/u, "9"),
      "options.scm": (file: string) =>
        file
          .replace(/(?<=:background )"#ffffff"/u, '"#f0f1f2"')
          .replace(/(?<=:background )"#1c1c1e"/u, '"#101112"'),
    };
    const files = FILES_OF_THE_REPOSITORY.map(({ name, text: file }) => {
      if (name !== "tokens.scm" && name !== "options.scm") {
        return { name, text: file };
      }
      return { name, text: changed[name](file) };
    });
    return browser.open(
      { body: pageFrom(files), colorScheme },
      async (page) => {
        assert.equal(
          await page.evaluate(() => {
            const statement = document.querySelector("h1");
            return statement && getComputedStyle(statement).color;
          }),
          computedFormOf(text),
        );
        assert.equal(await groundOfThePage(page), computedFormOf(ground));
        assert.deepEqual(await radiiShown(page), ["0px", "9px"]);
      },
    );
  });
}

test("What the browser asks for: the page itself and nothing else, also while the page is left", () =>
  browser.open({}, async (page) => {
    const asked = new Array<string>();
    const askedOfItsHost = browser.asked.length;
    page.context().on("request", (request) => {
      if (/^https?:/u.test(request.url())) asked.push(request.url());
    });
    await page.reload();
    await page.evaluate(() => {
      scrollTo(0, document.documentElement.scrollHeight);
    });
    for (const link of await page.getByRole("link").all()) await link.hover();
    await buttonSaying(page, "Copy").click();
    await buttonSaying(page, "Copied").waitFor();
    const address = page.url();
    await page.waitForTimeout(5000);
    await page.goto("about:blank");
    await page.waitForTimeout(200);
    assert.deepEqual(asked, [address]);
    assert.deepEqual(browser.asked.slice(askedOfItsHost), [
      new URL(address).pathname,
    ]);
  }));

for (const { condition, visit } of [
  { condition: "Scripts off", visit: SCRIPTS_OFF },
  {
    condition: "A host that refuses the script",
    visit: { policy: "script-src 'none'" },
  },
] satisfies { condition: string; visit: Visit }[]) {
  test(`${condition}: each word but \`Copy\` and the drawing are shown, and there is no button`, () =>
    browser.open(visit, async (page) => {
      assert.deepEqual(await wordsShown(page), WORDS_WITHOUT_THE_BUTTON);
      assert.equal(await page.getByRole("button").count(), 0);
      await assertHasTheAppearance(page, "light");
    }));
}

test("Scripts on: the button, each other word and the drawing are shown", () =>
  browser.open({}, async (page) => {
    await buttonSaying(page, "Copy").waitFor();
    assert.deepEqual(await wordsShown(page), WORDS_OF_THE_PAGE);
    await assertHasTheAppearance(page, "light");
  }));

test("The commands are copied: the clipboard holds the five lines without a break at the end", () =>
  browser.open({}, async (page) => {
    await buttonSaying(page, "Copy").click();
    await buttonSaying(page, "Copied").waitFor();
    assert.equal(
      await page.evaluate(() => navigator.clipboard.readText()),
      COMMANDS_OF_THE_PAGE.join("\n"),
    );
  }));

test("The commands are copied: also by the second way, where the browser refuses the first one alone", () =>
  browser.open({}, async (page) => {
    await page.evaluate(() => {
      navigator.clipboard.writeText = () =>
        Promise.reject(new DOMException("refused", "NotAllowedError"));
    });
    await buttonSaying(page, "Copy").click();
    await buttonSaying(page, "Copied").waitFor();
    assert.equal(
      await page.evaluate(() => navigator.clipboard.readText()),
      COMMANDS_OF_THE_PAGE.join("\n"),
    );
    assert.equal(await page.evaluate(() => getSelection()?.toString()), "");
  }));

test("The clipboard is refused: the selection holds the five commands and nothing else", () =>
  browser.open({ refusesTheClipboard: true }, async (page) => {
    await buttonSaying(page, "Copy").click();
    await buttonSaying(page, "Selected").waitFor();
    assert.equal(
      await page.evaluate(() => getSelection()?.toString()),
      COMMANDS_OF_THE_PAGE.join("\n"),
    );
  }));

for (const { scenario, result } of [
  { scenario: "The word after a copy", result: RESULTS[0] },
  { scenario: "The word after a refusal", result: RESULTS[1] },
]) {
  test(`${scenario}: the button says \`${result.word}\`, and after 2 seconds \`Copy\``, () =>
    browser.open(result.visit, async (page) => {
      await stopTheClock(page);
      await buttonSaying(page, "Copy").click();
      await buttonSaying(page, result.word).waitFor();
      await page.clock.runFor(1999);
      assert.equal(await wordOfTheButton(page), result.word);
      await page.clock.runFor(1);
      assert.equal(await wordOfTheButton(page), "Copy");
    }));
}

test("A second press: the button says `Copied` until 2 seconds after it", () =>
  browser.open({}, async (page) => {
    await stopTheClock(page);
    await buttonSaying(page, "Copy").click();
    await buttonSaying(page, "Copied").waitFor();
    await page.clock.runFor(1500);
    await buttonSaying(page, "Copied").click();
    await copyIsDone(page);
    await page.clock.runFor(1000);
    assert.equal(await wordOfTheButton(page), "Copied");
    await page.clock.runFor(1000);
    assert.equal(await wordOfTheButton(page), "Copy");
  }));

for (const { word, visit } of RESULTS) {
  test(`The new words are told: \`${word}\` stands in a live region that is polite`, () =>
    browser.open(visit, async (page) => {
      await buttonSaying(page, "Copy").click();
      await page.locator("[aria-live=polite]", { hasText: word }).waitFor({
        state: "attached",
      });
    }));

  test(`A second press is told: \`${word}\` is put into the live region once more`, () =>
    browser.open(visit, async (page) => {
      await stopTheClock(page);
      await listenToTheLiveRegions(page);
      await buttonSaying(page, "Copy").click();
      await buttonSaying(page, word).waitFor();
      await page.clock.runFor(1500);
      assert.equal(await wordsTold(page), `${word};`);
      await buttonSaying(page, word).click();
      await copyIsDone(page);
      await page.clock.runFor(1000);
      assert.equal(await wordsTold(page), `${word};${word};`);
    }));

  test(`A press after the button says \`Copy\` again: \`${word}\` is put into the live region once more`, () =>
    browser.open(visit, async (page) => {
      await stopTheClock(page);
      await listenToTheLiveRegions(page);
      await buttonSaying(page, "Copy").click();
      await buttonSaying(page, word).waitFor();
      await page.clock.runFor(2000);
      await buttonSaying(page, "Copy").click();
      await buttonSaying(page, word).waitFor();
      await page.clock.runFor(1000);
      assert.equal(await wordsTold(page), `${word};${word};`);
    }));

  test(`The word goes back: after \`${word}\` nothing is told until the next press`, () =>
    browser.open(visit, async (page) => {
      await stopTheClock(page);
      await buttonSaying(page, "Copy").click();
      await buttonSaying(page, word).waitFor();
      await page.clock.runFor(1999);
      await listenToTheLiveRegions(page);
      await page.clock.runFor(10_000);
      assert.equal(await wordOfTheButton(page), "Copy");
      assert.equal(await wordsTold(page), "");
      assert.equal(
        await page
          .locator(
            ":is([aria-live], [role=status], [role=alert], [role=log]) button, button[aria-live]",
          )
          .count(),
        0,
      );
    }));

  for (const key of ["Enter", "Space"]) {
    test(`A press with the keyboard: the button keeps the focus after ${key} while it says \`${word}\` and after`, () =>
      browser.open(visit, async (page) => {
        const isOnTheButton = () =>
          page.evaluate(() => document.activeElement?.tagName === "BUTTON");
        await stopTheClock(page);
        for (const _ of LINKS) await page.keyboard.press("Tab");
        assert.ok(await isOnTheButton());
        await page.keyboard.press(key);
        assert.ok(await isOnTheButton());
        await buttonSaying(page, word).waitFor();
        await page.clock.runFor(200);
        assert.ok(await isOnTheButton());
        await page.clock.runFor(2000);
        assert.equal(await wordOfTheButton(page), "Copy");
        assert.ok(await isOnTheButton());
      }));
  }

  for (const viewport of [VIEWPORTS.smallest, VIEWPORTS.desktop]) {
    test(`Nothing moves: each thing and the page stay in place around \`${word}\` in a window ${viewport.width} pixels wide`, () =>
      browser.open({ ...visit, viewport }, async (page) => {
        await stopTheClock(page);
        await buttonSaying(page, "Copy").evaluate((button) => {
          button.scrollIntoView({ block: "end" });
        });
        const before = await placesOnThePage(page);
        await buttonSaying(page, "Copy").click();
        await buttonSaying(page, word).waitFor();
        await page.clock.runFor(500);
        assert.equal(await placesOnThePage(page), before);
        await page.clock.runFor(1500);
        assert.equal(await wordOfTheButton(page), "Copy");
        assert.equal(await placesOnThePage(page), before);
      }));
  }
}

for (const viewport of Object.values(VIEWPORTS)) {
  test(`The widths: the page is as wide as a window of ${viewport.width} pixels, and no text is cut`, () =>
    browser.open({ viewport }, async (page) => {
      const { width, cut } = await page.evaluate(() => {
        const texts = document.createTreeWalker(
          document.body,
          NodeFilter.SHOW_TEXT,
        );
        const outside = new Array<string>();
        while (texts.nextNode()) {
          const text = texts.currentNode;
          const holder = text.parentElement;
          if (!holder?.checkVisibility() || holder.closest("script")) continue;
          const range = document.createRange();
          range.selectNodeContents(text);
          const box = (
            holder.closest("p,h1,h2,h3,a,button,figcaption,code > span") ??
            holder
          ).getBoundingClientRect();
          for (const line of range.getClientRects()) {
            const isInside =
              line.left >= Math.max(0, box.left - 0.5) &&
              line.right <= Math.min(innerWidth, box.right + 0.5) &&
              line.top >= box.top - 0.5 &&
              line.bottom <= box.bottom + 0.5;
            if (!isInside) outside.push(text.textContent ?? "");
          }
        }
        return { width: document.documentElement.scrollWidth, cut: outside };
      });
      assert.equal(width, viewport.width);
      assert.deepEqual(cut, []);
    }));
}

for (const viewport of [
  VIEWPORTS.smallest,
  VIEWPORTS.phone,
  VIEWPORTS.tablet,
]) {
  test(`The things to press at three widths: each is 44 by 44 pixels or more in a window ${viewport.width} pixels wide`, () =>
    browser.open({ viewport }, async (page) => {
      const boxes = await page.evaluate(() =>
        [...document.querySelectorAll("a, button")].map((thing) => {
          const { width, height } = thing.getBoundingClientRect();
          return { name: thing.textContent, width, height };
        }),
      );
      assert.equal(boxes.length, 5);
      for (const { name, width, height } of boxes) {
        assert.ok(width >= 44 && height >= 44, `${name} ${width} ${height}`);
      }
    }));
}

for (const colorScheme of APPEARANCES) {
  test(`Each text and its ground: the contrast is 4.5 or more in each state in ${colorScheme}`, async () => {
    await browser.open({ colorScheme }, async (page) => {
      await buttonSaying(page, "Copy").waitFor();
      await assertCanBeRead(page, "body *:not(script)");
      for (const thing of await page.locator("a, button").all()) {
        await thing.hover();
        await assertCanBeRead(page, ":is(a, button):hover");
        await page.mouse.down();
        await assertCanBeRead(page, ":is(a, button):active");
        await page.mouse.move(0, 0);
        await page.mouse.up();
      }
      await page.reload();
      for (const _ of [...LINKS, "Copy"]) {
        await page.keyboard.press("Tab");
        await assertCanBeRead(page, ":is(a, button):focus-visible");
      }
    });
    for (const { word, visit } of RESULTS) {
      await browser.open({ ...visit, colorScheme }, async (page) => {
        await stopTheClock(page);
        await buttonSaying(page, "Copy").click();
        await buttonSaying(page, word).waitFor();
        await assertCanBeRead(page, "button:hover");
        await page.mouse.move(0, 0);
        await assertCanBeRead(page, "button:not(:hover)");
      });
    }
  });

  test(`The outline and its ground: the contrast is 3 or more in ${colorScheme}`, () =>
    browser.open({ colorScheme }, async (page) => {
      for (const _ of [...LINKS, "Copy"]) {
        await page.keyboard.press("Tab");
        const [thing] = await textsAndGrounds(page, ":focus-visible");
        assert.ok(thing);
        assert.ok(
          contrastOf(thing.outline, thing.groundOfTheOutline) >= 3,
          thing.text,
        );
      }
    }));
}

test("Through the page with Tab: the focus goes to each link and the button in the order of reading", () =>
  browser.open({}, async (page) => {
    const names = new Array<string>();
    for (const _ of [...LINKS, "Copy"]) {
      await page.keyboard.press("Tab");
      names.push(
        await page.evaluate(() => {
          const thing = document.activeElement;
          return `${thing?.closest("header, footer, section")?.tagName} ${thing?.textContent}`;
        }),
      );
    }
    assert.deepEqual(names, [
      "HEADER GitHub",
      "SECTION See how to get hanji",
      "SECTION See the source on GitHub",
      "SECTION Copy",
      "FOOTER See the source on GitHub",
    ]);
  }));

test("The outline of the focus: only what has the focus has one", () =>
  browser.open({}, async (page) => {
    const outlined = () =>
      page.evaluate(() =>
        [...document.querySelectorAll("a, button")].map((thing) => {
          const { outlineStyle, outlineWidth } = getComputedStyle(thing);
          return outlineStyle !== "none" && outlineWidth !== "0px";
        }),
      );
    const things = await outlined();
    assert.deepEqual(things, [false, false, false, false, false]);
    for (const place of things.keys()) {
      await page.keyboard.press("Tab");
      assert.deepEqual(
        await outlined(),
        things.map((_, other) => other === place),
      );
    }
  }));
