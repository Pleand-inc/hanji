import assert from "node:assert/strict";
import { test } from "node:test";

import { answersOfTheApp, drawingsOfTheApp } from "hanji-web/app-of-a-test";
import {
  FILES_OF_THE_REPOSITORY,
  type SourceFile,
} from "hanji-web/configuration-files";
import { failureOf } from "hanji-web/failure-of-a-test";
import { withTheFormAtTheEnd, withTheText } from "hanji-web/files-of-a-test";
import { drawingsFrom, drawingsOf } from "hanji-web/started-module";

const DRAWN_BY_THE_FIRST_CALL = drawingsOf(FILES_OF_THE_REPOSITORY);

const EXAMPLE_MORE = "하나 더";
const COLOR_OF_NO_FILE = "#123456";
const MESSAGE = "a message of an example";

function exampleMore(body: string) {
  return `(define-example "${EXAMPLE_MORE}" :width 100 :height 40 (lambda (appearance) ${body}))` as const;
}

function assertFailsAsTheApp(files: SourceFile[], call: string[]) {
  const [answer] = answersOfTheApp(files, [call]);
  assert.ok(answer);
  assert.equal(answer.isDrawn, false);
  const failure = failureOf(() => drawingsOf(files));
  assert.equal(failure, answer.lines);
  return failure;
}

test("the files of the repository give each example of the list, light and dark, as the app draws it", () => {
  assert.deepEqual(
    DRAWN_BY_THE_FIRST_CALL,
    drawingsOfTheApp(FILES_OF_THE_REPOSITORY),
  );
  assert.ok(DRAWN_BY_THE_FIRST_CALL.length > 0);
  for (const { light, dark } of DRAWN_BY_THE_FIRST_CALL) {
    assert.match(light, /^body\{.*background:#ffffff/mu);
    assert.match(dark, /^body\{.*background:#1c1c1e/mu);
  }
});

test("another color of a shown row stands in the documents that held the one before", () => {
  const shown = "#cfcfd8";
  const drawn = drawingsOf(
    withTheText("tokens.scm", (text) => text.replace(shown, COLOR_OF_NO_FILE)),
  );
  const holding = (color: string, list: typeof drawn) =>
    list.filter(({ light }) => light.includes(color)).map(({ name }) => name);
  assert.ok(holding(shown, DRAWN_BY_THE_FIRST_CALL).length > 0);
  assert.deepEqual(
    holding(COLOR_OF_NO_FILE, drawn),
    holding(shown, DRAWN_BY_THE_FIRST_CALL),
  );
  assert.deepEqual(holding(shown, drawn), []);
});

test("one more example gives one drawing more, at the end", () => {
  const drawn = drawingsOf(
    withTheFormAtTheEnd("examples.scm", exampleMore('(text "글")')),
  );
  assert.deepEqual(drawn.slice(0, -1), DRAWN_BY_THE_FIRST_CALL);
  assert.equal(drawn.at(-1)?.name, EXAMPLE_MORE);
});

test("a call after one with a changed file gives what the first call gave", () => {
  drawingsOf(
    withTheText("tokens.scm", (text) =>
      text.replace(":size-row 46", ":size-row 90"),
    ),
  );
  assert.deepEqual(
    drawingsOf(FILES_OF_THE_REPOSITORY),
    DRAWN_BY_THE_FIRST_CALL,
  );
});

test("another height of a row gives the documents of an app that ships it", () => {
  const files = withTheText("tokens.scm", (text) =>
    text.replace(":size-row 46", ":size-row 61"),
  );
  const drawn = drawingsOf(files);
  assert.notDeepEqual(drawn, DRAWN_BY_THE_FIRST_CALL);
  assert.deepEqual(drawn, drawingsOfTheApp(files));
});

test("the message of an example is in no drawing, and the drawings are those of the app", () => {
  const files = withTheFormAtTheEnd(
    "examples.scm",
    exampleMore(`(begin (log-message "${MESSAGE}") (text "글"))`),
  );
  const drawn = drawingsOf(files);
  assert.deepEqual(drawn, drawingsOfTheApp(files));
  assert.equal(JSON.stringify(drawn).includes(MESSAGE), false);
  const [answer] = answersOfTheApp(files, [[EXAMPLE_MORE]]);
  assert.match(answer?.lines ?? "", new RegExp(MESSAGE, "u"));
});

for (const { fault, files, place } of [
  {
    fault: "a color that is a number",
    files: withTheText("tokens.scm", (text) =>
      text.replace(':color-text-primary "#1d1d1f"', ":color-text-primary 7"),
    ),
    place: /\.scm:\d+:\d+: /u,
  },
  {
    fault: "a function that is not there",
    files: withTheText("window.scm", (text) =>
      text.replace("(terminals look))))", "(terminal look))))"),
    ),
    place: /^window\.scm:\d+:\d+: /u,
  },
  {
    fault: "a parenthesis that is left open",
    files: withTheText("window.scm", (text) =>
      text.replace("(terminals look))))", "(terminals look)))"),
    ),
    place: /^window\.scm:\d+:\d+: /u,
  },
]) {
  test(`${fault} fails with the lines of the app`, () => {
    const [first] = DRAWN_BY_THE_FIRST_CALL;
    assert.ok(first);
    assert.match(
      assertFailsAsTheApp(files, ["--appearance", "light", first.name]),
      place,
    );
  });
}

test("of two examples that fail the first is told", () => {
  const names = ["첫째", "둘째", "셋째", "넷째", "다섯째"] as const;
  const readsNoName = "(text (get (table :held 1) :not-held))";
  const files = withTheText("examples.scm", () =>
    names
      .map((name, place) => {
        const body = place === 2 || place === 4 ? readsNoName : '(text "글")';
        return `(define-example "${name}" :width 100 :height 40\n (lambda (appearance) ${body}))` as const;
      })
      .join("\n"),
  );
  const failure = assertFailsAsTheApp(files, [
    "--appearance",
    "light",
    names[2],
  ]);
  assert.match(failure, /^examples\.scm:6:/u);
});

test("lists of another length are refused, also when a name is left over", () => {
  const names = FILES_OF_THE_REPOSITORY.map(({ name }) => name);
  const texts = FILES_OF_THE_REPOSITORY.map(({ text }) => text);
  assert.equal(
    failureOf(() => drawingsFrom(names.slice(0, 15), texts.slice(0, 14))),
    "the lists differ in their length: 15 names and 14 texts",
  );
  assert.equal(
    failureOf(() => drawingsFrom(names.slice(0, 14), texts.slice(0, 15))),
    "the lists differ in their length: 14 names and 15 texts",
  );
});

test("a name that stands twice is refused and named", () => {
  const twice = FILES_OF_THE_REPOSITORY.filter(
    ({ name }) => name === "tokens.scm",
  );
  assert.equal(
    failureOf(() => drawingsOf([...FILES_OF_THE_REPOSITORY, ...twice])),
    "the name tokens.scm stands in the list twice",
  );
});

for (const { fault, body, limit } of [
  { fault: "goes round", body: "(let on () (on))", limit: /limit-steps/u },
  {
    fault: "calls itself inside its own call",
    body: "(let deeper () (+ 1 (deeper)))",
    limit: /limit-depth/u,
  },
  {
    fault: "makes a list of texts longer",
    body: '(let longer ((held (list "0123456789"))) (longer (cons (string-append (car held) (car held)) held)))',
    limit: /limit-memory/u,
  },
]) {
  test(`an example that ${fault} without an end is stopped as in the app`, () => {
    const files = withTheFormAtTheEnd("examples.scm", exampleMore(body));
    const failure = assertFailsAsTheApp(files, [
      "--appearance",
      "light",
      EXAMPLE_MORE,
    ]);
    assert.match(failure, limit);
    assert.match(failure, /^examples\.scm:\d+:\d+: /u);
  });
}

test("a file that goes round at its top is stopped as in the app, and the next call gives each drawing", () => {
  const files = withTheFormAtTheEnd("tokens.scm", "(let on () (on))");
  assert.match(assertFailsAsTheApp(files, ["--list"]), /limit-steps/u);
  assert.deepEqual(
    drawingsOf(FILES_OF_THE_REPOSITORY),
    DRAWN_BY_THE_FIRST_CALL,
  );
});
