# Design

## Context

The row of the agent list is built by `row-of` in `configuration/components.scm`: a mark in a place of a fixed width, and a column of two texts, the name and under it the place text in `color-text-quiet`. The words of a state are the accessible name of the mark and the end of the accessible name of the row, and no part of the row shows them.

The unit `a-row-that-says-what-was-asked` decided that the state is shown by a mark alone. Its reason was the width: the words stood beside the name and took 64 points of each row. It wrote down what a person loses by it, that the kind of waiting is no longer read at a glance, and it rejected words beside the mark.

The contrast of the colors of the states against the three backgrounds of a row, by the formula of WCAG 2 and with the values of `configuration/tokens.scm`:

| Color | Appearance | On `color-background-panel` | On `color-background-hover` | On `color-background-shown` |
| --- | --- | --- | --- | --- |
| `color-text-waiting` | light | 6.57 | 5.44 | 4.71 |
| `color-text-error` | light | 6.51 | 5.39 | 4.66 |
| `color-text-done` | light | 6.53 | 5.40 | 4.67 |
| `color-text-waiting` | dark | 7.54 | 5.95 | 5.02 |
| `color-text-error` | dark | 6.87 | 5.42 | 4.57 |
| `color-text-done` | dark | 8.43 | 6.65 | 5.62 |

## Goals / Non-Goals

- A person reads in the list which agent asks for them and what it asks for, without going to its tab.
- The name of a row keeps its width.
- Not a goal: another order of the rows, a count of the agents that ask, or a change of a mark.

## Design levels

- Screen. The person decides which tab to go to. The row of a tab that asks says what it asks for, which is what that decision needs. A change of state changes the text of the second line and moves no node: the line is one text of one place and size in every state.
- Layout. The two lines of a row stay as they are. The words stand where the eye goes after the name, and the mark keeps its place at the left.
- Content. The words are the accessible names that the spec `tabs` gives the states, so the row shows and reads the same words. ` · ` parts the words from the place text.
- Catalog. The faces on content of the row and on what the user of the mark must keep say what the row shows. The row stays a composed part that draws the mark and two texts.
- Code. `row-of` gets the text of its second line and its color from two small functions of the state and of the tab. No command, no record and no message changes.

## Decisions

### The words stand at the start of the second line, in one text with the place text

The second line of a row that asks is the words of the state, ` · ` and the place text, as one text. Without a place text it is the words alone.

- Reason: the name keeps its width, which is why the words were taken out of the row. One text keeps the requirement `A change of status moves nothing in the list`, as its place and size are those of the line whatever it holds.
- Dropped: the words beside the mark. They take the width from the name, as the unit `a-row-that-says-what-was-asked` found.
- Dropped: the words and the place text as two texts in one line. The box of the place text would then have another place and size in a row that asks than in one that does not.
- Dropped: the words after the place text, as in `payment · 허락 필요`, which leaves the place text where it begins in every other row. A place text that does not fit would then cut the words, which are what the row is read for.
- Cost: the place text of a row that asks has less width, and is cut at its end when it does not fit. A place text is the name of one folder, such as that of a worktree, and the name of the tab stands whole above it.
- Cost: in a row that asks, the place text begins after the words, and goes back to the start of the line when the row asks no more. The boxes of the row do not move; what the line holds does.

### Only a state that asks for the person has words

The states are those that the table of `A row tells the status of its tab by a mark` marks as asking: `blocked` of each kind, `error`, and `done` that was not seen.

- Reason: the list is read for the agent that needs the person. Words in every row would give each row the same weight again.

### The second line of a row that asks has the color of its state

- Reason: the color ties the words to the mark at the left of the row. Each of the three colors reaches a contrast of 4.5 to 1 on each of the three backgrounds of a row, in both appearances, as the table above gives.
- The state is told by more than its color: by the shape of the mark and by the words.

### The accessible name of a row stays as it is

The row is read with its name, its place text and the words of its state, in that order.

- Reason: the order was set so that the words of the state end what is read, and a change of what the row shows does not change what is told when a wait begins.

## Risks / Trade-offs

- The painter for Windows was not looked at. It draws the same one text, and its tests run on the pull request.
- The width that the words take was read in a picture of the example of a row that waits for a permission, about 70 points at `text-small`, and was not measured.
- The list of 64 tabs takes 49,482 steps of the 50,000 that the spec `lisp` allows a part, where it took 47,973 before. The words are decided inside the function of the row for that reason: a function of its own for the second line took the list to 52,972. The next change of the row has 518 steps.
- `확인 필요`, the words of a wait for which the agent gave no kind, say that the agent waits and not for what. The row cannot say more than the agent reported, and the person reads the rest in the tab.

## Scenario review

6 requirements were searched whole, and of 5 more the sentence and the scenario that speak of the row of the list. The run returned 46 clauses, 6 clauses that the scenarios showed in part, and no behavior.

Ended: 2027-01-01T15:10:56Z

Cut:

- Spec `tabs`, requirement "A row that asks for the person says so in words": the scenario "Each other status that asks" was joined into "A tab with a place text asks". Reason: the clause lists the six statuses that ask and treats them alike.
- Nothing else was cut. Each modified requirement keeps the scenarios of the main spec under their names.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "The row of every other tab shows no words of its state": the scenario read the line under the name alone | | The THEN of "A tab that does not ask" of the spec `tabs`: the row shows no words but its name and `payment` |
| "The four kinds of waiting differ in their words alone": the scenarios named the words of each kind, and not that nothing else differs | | The last AND of "The label of each other state" of the spec `components` |
| "one text at `text-small` and in a regular weight": the weight was read in a row that does not ask, and the size in a row that asks | | "The colour of the second line" of the spec `components` names the size and the weight of each of its four rows |

Asked:

- none

Dropped:

- "the accessible name of the row ends with that of the mark", shown for two statuses under its own requirement: the scenarios "A row of a tab without words", "The label of each other state" and "The label of a row with a place text and without a state" of the spec `components` read the label of a row of each other status. A `done` that was seen is the state of a tab that rests, in one row of the table with `idle`.
- The six rows of the table that ask for the person: "A tab with a place text asks" of the requirement "A row that asks for the person says so in words" names all six.
- "shows nothing in that line but the words of a row that asks for the person": "A tab without a place text asks" of that requirement reads the line of such a row.

Not searched: the three changes of scenarios that the table above names; and of the 5 requirements that were searched in part, each sentence and each scenario that does not speak of the row of the list, which the unit leaves as the main specs hold them.

## Use as the user

### Before the build

One run read the text of the change as the person who runs several agents in one window, comes back to it, and wants to find the agent that needs them and to know what it needs. It was handed that person and what they came for, what a row shows today, and the sections What Changes, What it costs and What stays out of the proposal. Not recorded, and said so: who the person is beyond that, how many agents they run at once, and what they use for the same today.

Returned, with what was done:

- `확인 필요` matches none of the five needs of the person, and what settles such a row is unsaid. Left as the run met it, by the judgment of this design, which the section on risks gives. The row asks as long as the agent reports that wait, as the spec `tabs` says of a status.
- The place text of a row that asks is cut where it is needed most, and how wide `로그인 필요` is was unsaid. Left as a cost, which the first decision gives with its reason.
- The place text begins further right in a row that asks, though "a change of state moves nothing". Mended in the text: the first decision says what does not move, the boxes, and gives the shift as a cost, with the alternative that was dropped for it.
- Whether a row without a place text grows when the words come. The text left it unsaid, and the delta says it: the second line is there, and empty, in every row, so the words take a line that is already there.
- What counts as looked at, for a `완료` in the tab that stood in front while the person was away; and a `완료` that was seen reads like a tab at rest. This unit does not change when a `done` counts as seen, which the spec `tabs` holds. Nothing was done for it.
- A row that asks and is out of sight gives no sign in the list. This unit does not change it: the finding `The list shows that a row out of sight asks`. The spec `attention` has a tab call by a notification and by the count in the Dock when it begins to ask and nobody looks at it, which is also how a person who works in another tab learns of it.
- Nothing to choose by between two rows with the same words. This unit does not change it: the finding `A row that asks says how long it has asked`.
- After each answer the person goes through the list again. This unit does not change it: the finding `A command shows the next tab that asks`.
- No place says what each of the six words means. Nothing was done: five of them name the need, and the sixth is the first item of this list.
- What the text left unsaid and the unit does not change: how an update comes while agents run, whether a `완료` that was not seen is there after a restart, what tells that an agent stopped with the mark `■`, and what a screen reader says. Nothing was done for them. The accessible name of a row ends with the words of its state, as the spec `tabs` says.

The run could not try anything on a window, as none was built, and could not say how the colored small text reads on the backgrounds of a row, as the text it was handed gave no colors. The table of contrasts above gives them.

### After the build

The product is an app with a window, and a run that starts it takes the screen and the keyboard of the person who works at the computer. So the run did not use it. It was handed four pictures that the built app drew of its examples with `hanji draw`, in both appearances: each state of a row, a row with a long name, the list with five tabs, the list with more tabs than fit, and the window at its usual size and narrow. It was handed the person and what they came for as before the build, and the README. What the person uses for the same today is not recorded, and the brief said so. The run judged the pictures and not the product.

In the pictures the run found the tab that asks among five, by its words and its color, and read that it needs a permission, without opening a tab.

| What the run returned | What was done |
| --- | --- |
| `허락 필요 · payment`, in one color under the name, was first read as a permission for the payment: the place text reads as the thing that is asked for | Left as the run met it. The words and the place text in two colors are two texts, and the list of 64 tabs has 518 steps left of those that the spec `lisp` allows it. The dot divides the two, and the place text is one that the person or the agent set. The pull request names it as a limit |
| `완료 · settle` names a state and not a need | Left. A `done` asks to be looked at, and its words go when the tab was looked at, as the spec `tabs` says of a `done` that was seen |
| A long place text is cut sooner in a row that asks | Left as a cost, which the first decision gives |
| The row says the kind of what is asked, and not what the permission is for or what failed | Not of what this unit changes. The finding `A row that asks says what is asked for` |
| The rows with `○`, `■` and `□` were told apart by the captions of the examples alone, and `■` was read as done | Not of what this unit changes. The finding `A mark of a row that does not ask says what it stands for` |
| In a list with more tabs than fit, the last row loses its second line and nothing shows that the list goes on | Not of what this unit changes. A second sighting of the finding `The list shows that a row out of sight asks` |
| No row says how long it has asked, and a row that waits stands below one that works | Not of what this unit changes. A second sighting of the finding `A row that asks says how long it has asked` |
| The README does not say that the list tells which agent needs the person | Not of what this unit changes. The finding `The README says that the list tells which agent needs the person` |
| The README does not say whether an agent lives through the quit of an update | Not of what this unit changes. The finding `The text of an update says whether the agents of the tabs go on through the quit` |
| The first opening on a Mac is stopped by macOS | The README says so and gives the way. Nothing was done |

A mend of what a user meets that no run looked at: none.

Parts of what the unit changes that got no look after the build:

- A row in a window that runs: a press on a row, an answer to the agent, and the words going when the row asks no more. A person meets them in an installed hanji with an agent that waits.
- A row with the mark `◆` or `✕` in a tab that is not shown, inside a list, and a row that asks without a place text. The examples of the app show the first as one row alone, and in a list only a `done` that was not seen; they show the second not with a state. The tests `a_row_that_asks_says_what_for_before_its_place_text_in_the_color_of_its_mark` and `a_row_that_asks_shows_the_words_alone_for_a_tab_without_a_place_text` build both.
- The list in the narrow window, which the pictures of the run cut off below its second row. It was looked at in a whole picture afterwards, by the session that built the unit: four rows stand as in the wide window, and the fifth shows its name and not its second line above the row of the settings, as in the list with more tabs than fit.
- The list beside a terminal that holds text, and hanji on Windows.

What the run could not try: a press, a wait, an install, and a notice of a tab that asks while hanji is behind another window.

Ended: 2027-01-01T15:39:05Z
