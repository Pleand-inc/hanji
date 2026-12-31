# Design

## How large a glyph is drawn

`CellSize.fitting` in `swift/hanji/Sources/Fonts.swift` and `Cell::fitting` in `crates/hanji-window/src/cell.rs` take the width of the glyph, the count of its cells and the size of the text, and give the scale, the offset from the left and the way down, which is negative for a way up. The two hold the same steps, and the tests of each hold the same kinds of cases.

For a glyph of two cells or more that is narrower than they are:

- the scale is the smaller one of the width of the cells by the width of the glyph, and of the height of the row by the size of the text;
- the offset centres it;
- the way down is what its em square would stand above the row, and the way up what it would stand below it, in whole pixels. The em square is never higher than the row, so there is one of the two at most.

An em square is the square that a font for Hangul, Chinese characters or kana draws its letters in. It is as high as the size of the text. That 0.88 of it stands above the baseline was measured against three fonts of macOS: the highest syllable of the 2,350 of KS X 1001 reaches 0.81 of the size in Apple SD Gothic Neo, 0.84 in AppleGothic and 0.85 in AppleMyungjo, and the lowest goes 0.10, 0.12 and 0.14 below the baseline.

Five sizes were drawn beside each other with Menlo and Apple SD Gothic Neo at 14 points: as it was, 1.15, 1.18 and 1.25 times as large and as wide as the cells, which is 1.40.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The em square ends the growth | The rows stay apart in each font, and nothing but the width of the glyph is measured | The ink of the highest syllable as the limit, or the whole width: the letters of two rows touch |
| The glyph moves only as far as its em square needs | It stays beside the Latin letters of its row, whose baseline it had | Centring it in the row: it would stand lower than the Latin letters |
| Each wide character is treated alike | Hangul and Chinese characters stand in one line, and one rule keeps them in one size | Hangul alone |
| The glyph is scaled | Its cells and the count of the engine stay as they are | A smaller cell: the columns of the Latin letters would come from another font than theirs |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Visual | Are things that belong together closer than things that do not? | The syllables of a word stand closer than two words, between which a whole cell is empty | `window`: "The row ends the growth of a glyph" |
| Visual | Does the same thing look the same in each place? | On macOS and Windows one rule gives the size | The cases of both programs |

## Scenario review

1 requirement was searched. The run returned 9 clauses, no clause that no scenario showed, and 2 behaviors.

Ended: 2026-12-31T02:08:58Z

Cut:

- no list of the cuts was kept before the search

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A letter of one cell is moved down in a low row | "Where the em square of such a glyph would stand above the row or below it" | "A letter of one cell in a low row" |
| The foot of a glyph that grew stands in the row below | "the glyph is moved down or up until it does not" | "A row with little room below the baseline" |

Asked:

- none

Dropped:

- none

Not searched: the sentence and the two scenarios of the table above.

## Risks

- AppleMyungjo goes 0.02 of the size deeper than an em square: at 14 points that is 0.3 points of the row below.
