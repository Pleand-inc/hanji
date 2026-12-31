# Design

`Grid` of `crates/hanji-app/src/drawing/grid.rs` holds the margin beside the size of a cell. It gives the cells that fit in a place and the corner at which the first of them stands, so that the size that is told to the holder, the drawing and the pointer reckon with one margin. `App` makes the grid from the fonts and the option, and everything in the session takes it from there.

The place of a terminal stays as it is. The buttons, the find bar and the boxes over a terminal, and the clicks go by the place. The cells go by the margin, and so does the place that a screen reader gets, because it counts the cells from the left edge of that place.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| At the sides alone | The text touches a line there. A row has a blank above and below its letters already, and the drawer and the quick terminal are whole rows high | A margin on each side: the rows of the drawer and the smallest height of the quick terminal would have to be reckoned anew, for a blank that the rows have |
| An option | It holds in a tab, in the drawer and in the quick terminal, which no part of the window describes | `:padding` on `(agent-terminal)` and `(drawer)`: the quick terminal has no such part, and a person who describes the window would have to write it |
| The name `window-padding-x` | Other terminals have a setting of this name or of one near to it, so that a person who comes from one finds it | `terminal-padding`: the names that begin with `terminal-` are those of colours |
| 8 points | The list has 8 points between its edge and its rows | 4 points: less than one letter, the text still seems to touch the line. 16: two columns more are lost |
| No margin where fewer than 20 columns would be left | A narrow terminal needs its columns more than a blank | The margin counts for the 20 columns that the list and the quick terminal leave: three programs would reckon with it |
| No row for it in the settings | A person changes it once, if at all | A row with `좁게` and `넓게` |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Tokens | Is the distance one of the distances that the product has? | 8 points, as `:spacing-list` | `window`: "A tab beside the list" |
| Screen | Does the space carry the meaning, and not another line or colour? | The blank alone parts the text from the list | `window`: "A tab beside the list" |
| Screen | Do the areas that can be pressed stay as large as before? | The margin belongs to the terminal | `window`: "A text is marked from the margin" |

## Scenario review

4 requirements with 44 scenarios were searched, 3 of them only for what they say of the new option. The run returned 18 clauses, 10 of them not shown or shown in part, and 2 behaviors.

Ended: 2026-12-31T03:00:27Z

Cut:

- `window`, "A narrow terminal": reworded before the search. It named the width in columns and points; it names 170 and 176 points with a cell of 8 points now, so that the columns can be counted from it.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The columns of the quick terminal, and its first row at the upper edge | | `window`: "The quick terminal" |
| The margin has the background of the terminal | | `window`: "A tab beside the list" |
| The right margin, and the pointer without a press | | `window`: "The pointer in the right margin" |
| A number below 0 and a value that is no number, in Scheme | | `lisp`: "A value that each of the other options refuses" |
| Fewer or more values than one | | `lines`: "Fewer or more values than the option takes" |
| A word that is no number, in a line | | `lines`: "A value that the option does not take" |
| A line for each option on Windows: the scenario counted 17, as before the new option | "It prints a `set` line for each option of the tables of this spec" | `lines`: "The lines on Windows" counts 18 |

Asked:

- none

Dropped:

- The points that stay free, and the default of 8, under the requirement of `lisp`: the scenarios of `window` and "The lines of the default configuration" of `lines` show them, and the row of the table points to `window`.
- The margin inside a place that a configuration of a person gives a terminal: the first two sentences of the requirement of `window` ask for it. The proposal says so now.
- A place that the app chose for 20 columns has no margin: "Where fewer than 20 columns would fit so, that terminal has no margin" allows it. The sentence names that case now, and the proposal gives it as a limit.

Not searched: the scenario "The pointer in the right margin", and the lines that were added to the others.
