# Design

## Context

`hanji-engine-reference` gives one stream to the engine and to libghostty-vt and compares the screens. Where they differ, it asks each row of the table (`Row` and `TABLE` in `crates/hanji-engine-reference/src/report.rs`) whether the row explains the difference. A row that does makes the reference follow the engine from there, and is reported. A difference that no row explains is told as a fault.

Each of the three kinds below was told as a fault by streams of random sequences. For each, the question was which side the spec of the engine gives right, and the spec answers it.

## Decisions

### A character keeps one look when a later code point makes it wide

The engine stays as it is, and the table gets the row "A character that a later code point makes 2 cells wide, after a change of the look".

Why: a row of the engine says for each character its look, one for the character. A code point that joins a character changes its width and not the look that it was written with. The reference gives the second cell the look in use, so that one character shows two looks, and both cells get the look in use when the character goes to the next row for its width.

Refused: following the reference. A program that writes U+2764, changes the color and writes U+FE0F would get a heart in two colors.

The comparison knows the kind by the cell before the cursor that went from 1 cell to the first of 2 while the look in use is another than the look of that cell (`gets_wider_after_a_change_of_the_look`). It lets the reference take the code point and then writes the character again in its cells with the look that the engine has.

### The look of an empty cell that belongs to no line goes at a change of the columns

The engine stays as it is, and the table gets the row "The look without a background of an empty cell that belongs to no line, after a change of the columns".

Why: the requirement "A change of the columns wraps the lines again" says that an empty cell belongs to its line when it has a background or stands before the cursor or under it, and otherwise only when text follows it. An empty cell with a look and no background behind the text of its line is none of these, so the wrap does not carry it, and a row that holds nothing else is an empty row. Such a look shows nothing on an empty cell.

Refused: keeping the look. The line would have to hold cells that the requirement counts to no line, and rows that show nothing would keep the place of rows of the history.

The comparison empties these cells in the reference after a change of the columns, after a switch back from the alternate screen under which the columns changed, and when rows came back from the history (`crates/hanji-engine-reference/src/allowed/empty_cells.rs`). It looks only where the rows of both stand in the same place, and reports the row only when the reference itself held such a look. A look that the comparison wrote into the reference earlier, to follow another row of the table, is taken out without a report.

The check `keeps_a_row_for_a_look_alone` of `crates/hanji-engine-reference/src/sizes.rs` is gone: it left a stream at the row "The look of the empty cell that a wide character left, when its row no longer goes on" for a row that the reference kept for a look alone, which the new row now follows to the end.

### A code point that shows nothing and joins nothing is dropped while the joining is off

The engine stays as it is. The requirement "A program can turn the joining off" gets a sentence that says so and points to the requirement that names these code points, and the table gets the row "A code point that shows nothing and joins nothing, such as U+200B, after `CSI ? 2027 l`".

Why: the requirement "The width of a character" drops such a code point, whatever the mode, and keeps U+00AD and the Hangul fillers as blanks. The sentence of the joining that a code point without a width joins the character before it was written for marks and selectors, and read as if it held for U+200B too. With the joining on, both engines drop it, so a program sees one behavior in both modes.

Against it: a copy of the text does not hold a U+200B that a program wrote while the joining was off. It does not hold it with the joining on either, in the engine and in the reference alike.

Refused: joining it to the character before it while the joining is off, as the reference does. The same code point would then be kept in one mode and dropped in the other.

### The comparison sees a character written over one like itself

`changes_what_stands_before_the_cursor` of `crates/hanji-engine-reference/src/moment.rs` compares the place before the cursor too. A character that is written over an equal one in another place changed neither the cell nor, after a row was ended, what the comparison took for the cursor, so the comparison kept an older character as the one that `CSI n b` repeats. The engine repeats the character that was written last, as its requirement on `CSI n b` says, and no row is needed.

### A selector sets the width of a character from before the joining was on again

The requirement "A program can turn the joining off" said that a character that was written while the joining was off keeps its width when a code point without a width joins it after the joining is on again. The engine makes U+2764 that was written while it was off 2 cells wide when U+FE0F joins it after `CSI ? 2027 h`, by a run of its tests. The sentence now says what the engine does: the width changes only by what the code point that joins does by itself.

Why: the requirement "Variation selectors change the width of an emoji" gives U+FE0F after a base for it that effect while the joining is on, and the test of the engine for such a character had the name "changes its width by the next code point alone" before this change. The old sentence held for the mark of its scenario and read wider than that.

Refused: keeping the width against the selector. A heart that a program wrote before it turned the joining on would stay 1 cell wide with a selector that makes every other heart 2 cells wide.

### The requirement says how the comparison goes on behind a row of the table

The requirement on the comparison named the rows and not what the comparison does where one applies. It now says that the comparison brings the reference to what the engine has and goes on, so that a difference behind it that no row allows is told, and that it ends at the place, with the row in the report, where it cannot. The code did both before this change (`Outcome::LeftAtARowOfTheTable` in `crates/hanji-engine-reference/src/report.rs`).

## What the runs gave

- The 39 inputs that long runs of the fuzz target `reference` kept: the comparison told 19 of them before this change and tells 2 after it, and both are faults of the engine. One is mended on `develop` since, the other is the marked prompt that the proposal names.
- Streams of the generators of the crate, by their seeds (40,000, 100,000 and 200,000): no stream is told before or after.
- Streams of two generators written for these kinds, 300,000 seeds each: the streams that are told went from 7,195 to 156 and from 1,803 to 1, and no stream that was the same or left at a row before is told now. 10 streams that were the same to their end are now left at the row "A row whose continuation was erased or moved away, after a change of the columns", so the comparison reads less of them than before.

## Scenario review

One run searched the 2 requirements of the delta `engine` with their 12 scenarios. It returned 18 clauses, of which 1 had no scenario for the recordings that it lists, 1 had no scenario for a row of the table and 6 were shown in part, and 3 behaviors that every scenario passed.

Ended: 2026-12-24T18:38:02Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "turns it off until `CSI ? 2027 h`": no scenario had anything between the two | | The scenario "The other screen while it is off" |
| "one without a width … joins the character before it" and "leaves the width of that character as it is": no scenario wrote a mark while the joining is off, and U+200D was counted in cells alone | | The scenario "A mark while it is off", and "A program counts code points" reads the first character back with its U+200D |
| "is dropped while it is off": U+200B alone was named, and `y` was not read back | | The scenario "A space of no width while it is off" names U+2060 too and reads each letter back |
| "keeps that width when a code point without a width joins it after the joining is on again": no scenario had a selector there | | The sentence now says what a selector does there, and the scenario "A selector behind a character from before the joining was on again" shows it |
| U+00AD and the Hangul fillers are dropped while the joining is off | "other than U+00AD and the Hangul fillers …, which are blanks as wide as Unicode lists them" of the requirement "The width of a character"; the new sentence points to that requirement | The scenario "A soft hyphen while it is off" |
| "For recordings of Claude Code on the main and on the alternate screen, of Codex CLI, of zsh and of vim": the scenario named no recording | | The scenario "The recorded programs" names the five |
| What the columns of a row say: no scenario named a row | | The scenario "A row of the table applies in a stream" for the three new rows, "The look changes before the selector" of the requirement on selectors for the engine in the first of them, and "A space of no width while it is off" in the third |
| The comparison does not see a character that is written over one like itself, and tells a fault that the engine does not have | "The comparison sees a character that is written over one like itself" of the proposal | The scenario "A character is written over one like itself" |
| The comparison leaves the reference as it is behind a row of the table, and counts each later difference to that row | "the comparison follows the engine there and reports the row" of the proposal; the requirement now says that it goes on, and where it ends | The scenarios "A difference of no row behind one of the table" and "The reference cannot be brought to the engine" |

Asked:

- none

Dropped:

- "no program of `Hanji.app` is built from it or from the crate that compares with it", which the run gave as shown in part: the scenario "The programs that users get" names the four programs that `Hanji.app` is built from.

Not searched: the sentences and the scenarios that the table above names as new or reworded, and the requirement "Variation selectors change the width of an emoji", which the review brought into the delta for one sentence and one scenario
