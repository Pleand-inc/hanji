# Design

## Context

The grid of the main screen remembers where a marked prompt begins by two values: the row of the screen that holds its mark, and the count of its rows that went into the history (`row_of_the_prompt` and `rows_of_the_prompt_above` in `crates/hanji-engine/src/grid.rs`). A change of the columns on the main screen empties the rows from there on. Under the alternate screen the rows of the main screen are wrapped again by `wrap_the_lines_again` of `crates/hanji-engine/src/terminal/arranging.rs`, which gives the grid both values anew.

## The fault

- What was expected: the requirement "A marked prompt is cleared before the lines are wrapped" says that the rows from the prompt on are emptied when the columns change on the main screen, and that under the alternate screen a marked prompt is wrapped again as every other line.
- The scenario: at 4 columns and 2 rows a shell sends `OSC 133 ; A ST` and writes `abcdefghij`. A program sends `CSI ? 47 h`, the terminal gets 3 columns, the program sends `CSI ? 47 l`, and the terminal gets 5 columns. The history then holds `abc`, and at 6 rows `abc` is on the screen. It fails in the engine alone, as a test.
- The code: `wrap_the_lines_again` set the row of the prompt to the row in which the screen begins after the wrap, and the count of its rows in the history to 0.
- Why it came through: the requirement asked for nothing on the main screen after a wrap under the alternate screen; its scenario "A full-screen program has the terminal" and the two tests for the alternate screen end at `CSI ? 1049 l`. The checks and the models were not looked into.
- The kind: order. The prompt is wrapped under the alternate screen, the program leaves it, and then the columns change.
- The proposition: the place that is remembered for the beginning of a prompt is the place of its first character now.
- The places that hold what the proposition speaks of, on the code before the change. A run is a probe of random streams, 400,000 seeds for each of two generators, that looks for letters of the prompt that stay and for letters of the output that go.

| Place | What it gives |
| --- | --- |
| A wrap under the alternate screen of a prompt that begins in the history, in the line that goes on into the screen or in an earlier one | Broken, by a run: letters of the prompt stay |
| A wrap under the alternate screen of a prompt on the screen whose line above fills its row, or leaves a cell before a wide character | Broken, by a run: the mark stands a row early, and output is emptied |
| A wrap under the alternate screen that puts the end of the line above and the beginning of the prompt into one row | Broken in another way, by a run: the row is emptied whole. Left as the proposal says |
| A change of the rows alone, scrolling up and down, rows inserted and deleted, margins, `CSI 3 J`, a state that is written and read | Held, by a run |
| `OSC 133 ; C`, a full reset, lines that the history drops at its limit | Held, by a reading |
| A row that the history could not take for want of memory | Counted as a row of the prompt, by a reading. Left as the proposal says |
| Rows inserted between margins that push the first row of the prompt out | The mark goes and the later rows stay, by a reading. Left as the proposal says |

## Decisions

### The wrap finds the beginning again at the new width

Before the rows are wrapped, the count of the rows of the prompt in the history says in which line of the history the prompt begins and how many cells of that line stand before it. The history gives the row of that cell at the new width (`beginning_of_the_last_rows_at` in `crates/hanji-engine/src/history/reading.rs`): a row of the line that goes on into the screen, or a count of rows above that line. A prompt that begins on the screen takes the row of its first cell after the wrap, which is the next row when a wide character has no room in the present one.

Why: the two values are a place in rows of one width, and a wrap changes which row a cell stands in. The cell is what stays, so the wrap carries the place by its cell and writes it back in rows.

Refused: keeping the place as a line and a cell for good. The state that is written and read would get another form, and each place that moves rows, which holds the proposition today, would have to move the new value too.

### A prompt whose first cells are gone begins no later than its next line

When the cells at the beginning of the prompt were erased, so that its first line holds nothing at the new width, the prompt begins at the row in which the next line begins, and not below it.

Why: the rows from the prompt on are emptied, and a mark below the first text of the prompt would leave that text.

### A row that the line above shares with the prompt is emptied whole

The requirement says that the prompt is emptied from the row on in which it begins. Where a wrap under the alternate screen put the end of the line above into that row, those letters go with it.

Why: the engine remembers a row. Ending the line above at the prompt during the wrap under the alternate screen would keep the letters, and would break a line that the engine keeps whole today, which the comparison with the reference would have to follow; that it would is a reading of the comparison, and no run tried it. The case needs a program that wrote through the rows of a prompt, a full-screen program after it, and two changes of the columns.

Against it: output of a program is lost without an act of the user that asks for it. One more change of the columns under the alternate screen takes the first cell of the shared row for the first cell of the prompt, so the mark then stands where that cell went, and more goes. The requirement says both, with a scenario for each.

## Scenario review

One run searched the 1 requirement of the delta `engine` with its 12 scenarios. It returned 13 clauses, of which 4 were shown in part, and 1 behavior that every scenario passed.

Ended: 2026-12-24T18:47:52Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "the rows from the prompt on are emptied first": no scenario had text in a row below the cursor | | The scenario "Text below the cursor" |
| "and stay as many rows as they were": no scenario named the emptied rows in the history | | The scenario "The rows of the prompt in the history" |
| "the prompt is emptied from the row on in which it begins since it was wrapped again": no scenario had a row that the prompt shares with the end of the line above, and the proposal says that the row is emptied whole | | The requirement now says that the row is emptied whole, and the scenario "The line above shares a row with the prompt" shows it |
| The same clause: no scenario had a second change of the columns under the alternate screen, where the proposal says that the mark can stand above the prompt | | The requirement now says which cell counts as the beginning from then on, and the scenario "A shared row is wrapped once more under a full-screen program" shows it |

Asked:

- none

Dropped:

- "A line above that went on into the prompt ends with its last cell that has text or a background", for a last cell that has neither: the requirement "A change of the columns wraps the lines again" counts an empty cell without a background that no text follows to no line, so a line that ends at its last letter and one that ends behind such a cell are the same line.
- The behavior that `OSC 133 ; C` from a program on the alternate screen ends the prompt of the main screen: the sentence "after an `A` without a `C`" names no screen, and the engine keeps one mark for the terminal, whichever screen is in use when the shell sends it (`obey_a_mark_of_the_shell` in `crates/hanji-engine/src/terminal/marks.rs`). This change leaves it as it is.

Not searched: the sentence on a shared row and the four scenarios that the table above names
