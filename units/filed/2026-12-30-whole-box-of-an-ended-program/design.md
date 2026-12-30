# Design

## The place of the box

The box has two lines of text of 13 points with 4 points between them. With a line of 1.25 times the size of its text, as in the tests, the text is 36.5 points high. With the blank of 24 points above and below, the box was 84.5 points high, and four rows are as high as that only when a row has more than 21 points. In a terminal with rows of 16 points the lower edge stood 10 points under the end of the terminal.

`Block::at_the_end_of` places a block by its lower edge, 8 points above the end of the area that it gets, and chooses the blank above and below its text: 12 points, or half of what the area leaves. `Block::within` centres a block with a blank of 24 points, as before. Both call `Block::centred_in`, and one function computes the height of what a block holds.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The lower edge is 8 points above the end | The buttons at the end of the list have the same blank to the end of the window, so both stand on one line | No blank: the edge of the box lies on that of the window |
| 12 points above and below the text | The box is 60.5 points high in place of 84.5. With its 8 points it fits a drawer of 5 rows of 14 points, the least that a drawer has in a tab of 10 rows or more, and it covers less of what the program left | 24 points: in a low drawer the box covers the last row of the agent, which "The open drawer takes 40 percent of the rows" promises to keep in view |
| Smaller blanks in a lower terminal | The text and the edge stay whole and in the terminal, for each size of the font | A box that covers what is above the drawer: it hides the agent, meets the box of the agent, and leaves open whose click it takes. In the quick terminal nothing is above, and the box would be cut |
| The place does not depend on the rows | The box is measured by its own text, which has 13 points with each font of the terminal | More rows than four: the box moves with the size of the font, and stands in the middle of a low drawer |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Layout | What happens when the place is lower than the thing? | The blanks above and below the text give way, and the text keeps its size | `tabs`: "The drawer is lower than the box with its blanks", "The agent terminal is narrow and low" |
| Layout | What is covered? | The last rows of the program. In a terminal that is wider than the box, their first letters stand at its left | `tabs`: "The output of the shell fills the drawer" |

## Scenario review

2 requirements with 10 scenarios were searched. The run returned 17 clauses, 5 clauses that the scenarios showed in part, and 3 behaviors.

Ended: 2026-12-30T10:17:06Z

Cut:

- `tabs`, "The drawer is lower than the box": written before the search, for the clause on a box that is higher than the drawer. The sorting took it out with that clause.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The box over an agent terminal that is narrower than 608 points, or lower than the box | | "The agent terminal is narrow and low" |
| The keyboard stays in the agent terminal that had it | | "The agent ends while its terminal has the keyboard" |
| The box of a low drawer is drawn over the box of the agent | "the two blanks are smaller, down to none, so that the box stays in the drawer" | "The agent terminal is narrow and low", "The drawer is lower than the box with its blanks" |
| Within 2 seconds of its start | | "The shell fails later" |
| The height of the box | | "The output of the shell fills the drawer" |
| What the box leaves in view under it | | "The output of the shell fills a narrow drawer" |
| In a low quick terminal the upper part of the box is cut | the same sentence, which the quick terminal takes from `tabs` | "The drawer is lower than the box with its blanks" |
| A click on the part of the box that is over the agent terminal goes to the agent | the same sentence: no part of the box is over the agent terminal | "The drawer is lower than the box with its blanks" |

Asked:

- none. The three behaviors came from one clause, that a box may cover what is above its drawer, and went with it

Dropped:

- none

Not searched: the sentences and the scenarios of the table above.

## Risks

- In a terminal lower than its two lines of text with the 8 points, which are 44.5 points, the box has no blank and stands over its upper edge. A drawer is so low only in a tab of fewer than 10 rows, or with rows of less than 9 points.
