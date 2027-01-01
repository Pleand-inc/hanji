import assert from "node:assert/strict";
import { after, before, test } from "node:test";

import { withTheFormAtTheEnd } from "hanji-web/files-of-a-test";
import { drawingsOf } from "hanji-web/started-module";
import { type Browser, chromium } from "playwright-core";
import * as z from "zod";

const MEASURE = `(() => {
  const place = document.querySelector(".text");
  const range = document.createRange();
  range.selectNodeContents(place);
  const words = range.getBoundingClientRect();
  const { left, right, width } = place.getBoundingClientRect();
  const fromTheMiddle = (words.left + words.right - left - right) / 2;
  return {
    isInAPlaceOf48Points: width === 48,
    beginsAtTheLeft: words.left === left,
    endsAtTheRight: Math.abs(words.right - right) <= 1,
    isInTheMiddle: Math.abs(fromTheMiddle) <= 1,
    isCut: place.scrollWidth > place.clientWidth,
    overflow: getComputedStyle(place).textOverflow,
  };
})()`;

const MEASURED = z.object({
  isInAPlaceOf48Points: z.boolean(),
  beginsAtTheLeft: z.boolean(),
  endsAtTheRight: z.boolean(),
  isInTheMiddle: z.boolean(),
  isCut: z.boolean(),
  overflow: z.string(),
});

const WORDS_AT_THE_LEFT = {
  isInAPlaceOf48Points: true,
  beginsAtTheLeft: true,
  endsAtTheRight: false,
  isInTheMiddle: false,
  isCut: false,
  overflow: "ellipsis",
} satisfies z.infer<typeof MEASURED>;

let browser: Browser;

before(async () => {
  browser = await chromium.launch();
});

after(async () => {
  await browser.close();
});

function documentOf(property: string, words: string) {
  const files = withTheFormAtTheEnd(
    "examples.scm",
    `(define-example "글의 자리" :width 100 :height 40
      (lambda (appearance)
        (row (row :width 20) (text :width 48 :size 12 ${property} "${words}"))))`,
  );
  const drawn = drawingsOf(files).at(-1);
  assert.ok(drawn);
  return drawn.light;
}

async function shown(property: string, words: string) {
  const page = await browser.newPage({
    viewport: { width: 100, height: 40 },
  });
  await page.setContent(documentOf(property, words));
  const measured = MEASURED.parse(await page.evaluate(MEASURE));
  const picture = await page.screenshot();
  await page.close();
  return { measured, picture };
}

for (const property of ["", ":text-align :start"]) {
  test(`words with "${property}" begin at the left edge of their place`, async () => {
    const { measured } = await shown(property, "닫기");
    assert.deepEqual(measured, WORDS_AT_THE_LEFT);
  });
}

test("centred words that fit stand in the middle of their place", async () => {
  const { measured } = await shown(":text-align :center", "닫기");
  assert.deepEqual(measured, {
    ...WORDS_AT_THE_LEFT,
    beginsAtTheLeft: false,
    isInTheMiddle: true,
  });
});

test("words at the end are at the right edge of their place", async () => {
  const { measured } = await shown(":text-align :end", "닫기");
  assert.deepEqual(measured, {
    ...WORDS_AT_THE_LEFT,
    beginsAtTheLeft: false,
    endsAtTheRight: true,
  });
});

test("centred words that do not fit begin at the left edge and close with an ellipsis", async () => {
  const centred = await shown(":text-align :center", "다시 시작하기");
  const atTheLeft = await shown("", "다시 시작하기");
  assert.deepEqual(centred.measured, { ...WORDS_AT_THE_LEFT, isCut: true });
  assert.deepEqual(centred.picture, atTheLeft.picture);
});
