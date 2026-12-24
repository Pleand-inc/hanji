# Design

## Context

A row of the engine ends hard, softly, or softly behind a gap (`End` in `crates/hanji-engine/src/row.rs`). The third says that a wide character left the last cell of the row empty, and `Row::leaves_a_gap` reads it together with the empty last cell. A change of the columns leaves such a cell out of the line.

Two acts set the end of a row that goes on. A wide character without room wraps with `End::SoftBehindAGap`. A character that comes while a wrap is pending wraps with `End::Soft`, whatever the row knew before.

## The fault

- What was expected: the requirement "A change of the columns wraps the lines again" says that the cell that a wide character leaves empty at the end of a row is no cell of its line while a wide character stands first in the next row, and that it becomes one once a narrower character took that place.
- The scenario: at 3 columns a program writes `x` in column 3 of row 1, saves the cursor, empties the row, writes `ab면`, sends `ESC 8` and writes `면`. At 4 columns the rows are `ab`, two empty cells, and `면`. The requirement gives `ab면`. It fails in the engine alone, and in the comparison with the reference, which gives `ab면`.
- The code: `wrap_when_one_is_pending` of `crates/hanji-engine/src/terminal/writing.rs` set `End::Soft` on a row that left a gap.
- Why it came through: the requirement named the cell and no way in which a character reaches the next row; no scenario and no test had a pending wrap behind such a cell; the model of the lines has no pending wrap that is restored. The comparison with the reference is the check that reached it.
- The kind: one act on one thing in one state, which is a character written while a wrap is pending behind such a cell.
- The proposition: a row knows that a wide character left its last cell empty for as long as a wide character stands first in the next row and no narrower one took that place.
- The places that hold what the proposition speaks of, read or run on the code before the change:

| Place | What it gives |
| --- | --- |
| A character written while a wrap is pending behind the cell, one at a time, a run of text, and with `CSI 4 h` | Broken for a wide character: the cell counts to the line. Held for a narrower one |
| A wide character without room at the end of a row | Held: the existing scenario "A wide character at the new edge" |
| A narrower character written over the first place of the next row | Held: the existing scenario "A narrower character takes the place of a wide one" |
| A row that goes into the history and comes back | Held: run with `ab면` at 3 columns and 1 row, then 4 columns |
| An erasure, an insertion and a deletion that begin in the first column of the next row | End the row above hard, by a reading of `end_the_row_above` |
| A read of the history (`read_the_history`) | Gives the last row `End::Soft` without the gap. No code outside the engine asks a row whether it leaves a gap, by a search of the crates |
| A written state that is read | Not looked at |
| A character that a later code point makes narrower (`crates/hanji-engine/src/terminal/joining.rs`) | Not looked at beyond its call of `make_the_gap_above_a_cell_of_its_line` |

## Decisions

### The wrap keeps the gap for a wide character alone

The wrap that was pending sets the end that the row had when the row leaves a gap and the character that comes takes 2 cells, and `End::Soft` otherwise. The three places that wrap a pending wrap pass the cells of the character that comes: one character, a run of letters, and a run of text.

Why: the requirement makes the cell depend on what stands first in the next row. A wide character keeps the state that the row was in, and a narrower one is the case that the requirement already names. The width is known where the wrap is made, so no later act has to look back at the row above.

Refused: keeping the gap at every pending wrap and making it a cell when a narrower character is written. The write of a narrower character into a row that is empty after the wrap scrolled changes nothing above it today, so a second place would have to learn the rule.

## Scenario review

One run searched the 1 requirement of the delta `engine` with its 18 scenarios. It returned 19 clauses, of which 2 were shown in part, and 2 behaviors that every scenario passed.

Ended: 2026-12-24T17:02:24Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "it has the whole look of that character": the scenarios named the color and the underline, and no background | | The scenario "A wide character with a look at the new edge" names a blue background too |
| "one with a pending wrap … goes to row 1 when that place left the screen": no scenario had a pending wrap whose place left | | The scenario "The character of the cursor leaves the screen" names a cursor behind the last letter with a pending wrap |
| The empty cell takes the look of the wide character that the pending wrap brings, at once | "The cell keeps the look that it has until the columns change" of the proposal; the requirement now says "with the look that it has" | The scenario "The wrap that was pending brings a wide character with another look" |

Asked:

- none. The behavior that the columns change while the wrap is still pending behind the empty cell, so that the next character is written over the second cell of the wide character, was not asked: the engine and the reference do the same there, by a run of the comparison, and the change leaves it as it is. The proposal names it under what stays out.

Dropped:

- none

Not searched: the sentence "with the look that it has" and the scenario "The wrap that was pending brings a wide character with another look", and the two scenarios that were reworded
