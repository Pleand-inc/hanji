# Design

## The line

`group-of-settings` of `configuration/settings-part.scm` gives its column `:border` with `color-border-edge`, which is the colour of the lines between the rows and of the edge of a button. `:border` takes no room, so nothing moves.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| A line around the group | It is seen also where the panel and the raised surface have one colour, as long as the edge has another | To mix a raised colour from that of the panel, when a person sets the panel alone. The spec `lines` gives both one colour, so that the text of a look that sets the panel alone can be read on the raised surface |
| The colour of an edge | A person who sets it sets each edge of the window at once | A token of its own: one more name for the same thing |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Color | Is what belongs together seen without the difference of two grounds? | Yes, by the line | `components`: "A panel in a colour of the person" |
| Components | Is a new part needed? | No. The group is the entry `C-9` of the catalogue, which holds `color-border-edge` already | The tests of the named tokens |

## Scenario review

1 requirement with 3 scenarios was searched. The run returned 7 clauses, no clause that was not shown, and 2 behaviors.

Ended: 2026-12-30T10:29:43Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The line around a group with round corners has square ones | "stands around it with the same corners" | "A group in each appearance" |

Asked:

- none

Dropped:

- A panel in the colour of the edge, set alone, leaves no line to be seen. The sentence that the line has `color-border-edge` allows it. The proposal said that the line is seen in every look, which was wrong, and says now where it is seen.

Not searched: the sentence and the scenario of the table above.

## Risks

- A person whose colour of an edge is that of the panel sees no line, as they see none around a button.
