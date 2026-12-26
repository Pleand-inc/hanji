# Design

## Decisions

1. **A side that a token gives in the window is given by that token in the example.** The part `:window` sets the width of the agent list with `size-list`, and `row-of` and the row of a setting set their height with `size-row`. An example whose side is that value names the token. `define-example` takes the value of a form, so `(get sizes :size-row)` stands where the number stood.
2. **The other sides stay numbers.** The width of a row, the sides of the examples of the marks, the buttons and the choice, and the height of the agent list are chosen for the example, and no token holds them. The bars are 32 points high, the height of a control with the space above and below it. No token holds that sum, so it stays a number: a higher control is cut in the examples of the bars.

## Tests

The test of the forms and the sizes holds the sizes with the tokens as committed. Two tests are added, one for each token: each changes the token and reads the sizes in the window and in the examples.

## Scenario review

1 requirement and 2 scenarios were searched. The run returned 3 clauses, 1 of them shown in part, and 2 behaviors.

Ended: 2026-12-26T10:08:39Z

Cut:

- The list of the cuts is missing: the delta was not read against the shape of a requirement and of a scenario before the search.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A change of one of the two tokens changes these examples as it changes the window: no scenario named the window | none | "A higher row and a wider list" names the rows of `창/탭 여럿` in both cases |
| The examples of the rows have another width than before | "With the tokens as committed each example has the size that it had" of the proposal | "The tokens as committed" gives both sides of each |

Asked:

- none

Dropped:

- The examples of `목록의 줄` stay 224 points wide while the rows of a wider list become wider: the table of "Each component has an example of each of its states" gives them that width, and decision 2 keeps it. The requirement now says so, and "A higher row and a wider list" shows it.

Not searched: the sentence on the other sides, and what the two scenarios gained.
