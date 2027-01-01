import assert from "node:assert/strict";
import { after, before, test } from "node:test";

import { withTheFormAtTheEnd } from "hanji-web/files-of-a-test";
import { drawingsOf } from "hanji-web/started-module";
import { type Browser, chromium, type Page } from "playwright-core";
import * as z from "zod";

const SHOWN_BACKGROUNDS = `[...document.querySelectorAll(".ground")]
  .map((ground) => getComputedStyle(ground))
  .filter(({ display }) => display !== "none")
  .map(({ backgroundColor }) => backgroundColor)`;

const COLORS = z.array(z.string());

const BACKGROUNDS = `:hover-background "#dedee4" :pressed-background "#cfcfd8"`;
const HOVERED = "rgb(222, 222, 228)";
const PRESSED = "rgb(207, 207, 216)";

const ROW_OF_20_POINTS = `(row :height 20 ${BACKGROUNDS} :on-click '(new-tab))`;
const ROW_WITH_A_TEXT = `(row :height 20 ${BACKGROUNDS} :on-click '(new-tab)
  (text :width 48 ${BACKGROUNDS} :on-click '(close-tab) "닫기"))`;
const ROW_WITHOUT_A_COMMAND = `(row :height 20 ${BACKGROUNDS})`;

const ON_THE_TEXT = [10, 10] as const;
const ON_THE_ROW = [80, 10] as const;
const UNDER_THE_ROW = [80, 35] as const;

let browser: Browser;
let page: Page;

before(async () => {
  browser = await chromium.launch();
});

after(async () => {
  await browser.close();
});

async function open(row: string) {
  const files = withTheFormAtTheEnd(
    "examples.scm",
    `(define-example "누르는 줄" :width 100 :height 40
      (lambda (appearance) (column ${row})))`,
  );
  const drawn = drawingsOf(files).at(-1);
  assert.ok(drawn);
  page = await browser.newPage({ viewport: { width: 100, height: 40 } });
  await page.setContent(drawn.light);
}

async function shown() {
  return COLORS.parse(await page.evaluate(SHOWN_BACKGROUNDS));
}

test("a row shows its background of a press while the button is held", async () => {
  await open(ROW_OF_20_POINTS);
  await page.mouse.move(...ON_THE_ROW);
  assert.deepEqual(await shown(), [HOVERED]);
  await page.mouse.down();
  assert.deepEqual(await shown(), [PRESSED]);
  await page.mouse.up();
  assert.deepEqual(await shown(), [HOVERED]);
});

test("a press that leaves its row shows nothing until it is back", async () => {
  await open(ROW_OF_20_POINTS);
  await page.mouse.move(...ON_THE_ROW);
  await page.mouse.down();
  await page.mouse.move(...UNDER_THE_ROW);
  assert.deepEqual(await shown(), []);
  await page.mouse.move(...ON_THE_ROW);
  assert.deepEqual(await shown(), [PRESSED]);
});

test("a press on a text in a row is shown by the text alone", async () => {
  await open(ROW_WITH_A_TEXT);
  await page.mouse.move(...ON_THE_TEXT);
  await page.mouse.down();
  assert.deepEqual(await shown(), [HOVERED, PRESSED]);
});

test("a press on a row is not shown while the pointer is on a text in it", async () => {
  await open(ROW_WITH_A_TEXT);
  await page.mouse.move(...ON_THE_ROW);
  await page.mouse.down();
  assert.deepEqual(await shown(), [PRESSED]);
  await page.mouse.move(...ON_THE_TEXT);
  assert.deepEqual(await shown(), [HOVERED, HOVERED]);
});

test("a press on a row without a command keeps its background under the pointer", async () => {
  await open(ROW_WITHOUT_A_COMMAND);
  await page.mouse.move(...ON_THE_ROW);
  await page.mouse.down();
  assert.deepEqual(await shown(), [HOVERED]);
});
