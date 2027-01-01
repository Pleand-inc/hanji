# Design

## Context

The agent list was read on 2027-01-02 at the commit `f6a6083b`. Each line of the table is a reading of the files, and the counts of steps are the output of a calculator that follows `crates/hanji-lisp/src/` and gives the two counts that the design of the unit `a-row-that-asks-says-what-for` holds, 49,482 and 47,973. No count was measured in the app.

| What is so | Where |
| --- | --- |
| The list is a column of a row with `새 탭` and `▾`, a `scroll` of one row a tab, and a row with `설정` | `configuration/agent-list.scm` |
| The list moves to the row of the tab that gets shown, and a turn of the wheel ends that | `specs/window/spec.md`, `The list moves to the row of the shown tab` |
| `select-tab-to-check` shows the next tab other than the shown one whose state is `:blocked`, `:error` or `:done` | `configuration/tabs.scm`, `id-to-check` |
| The view holds no count of such tabs, and a tab holds no time | `specs/lisp/spec.md`, `The view is one table` |
| A `scroll` tells the configuration nothing of what is out of sight | `specs/lisp/spec.md`, the attributes of `scroll` |
| The count of the Dock leaves out the tabs that asked before the app attached, the tabs that were looked at, and every tab while notifications are off | `specs/attention/spec.md` |
| The agent list of 64 tabs takes 49,482 steps of the 50,000 that the spec `lisp` leaves a default part | `units/filed/2027-01-02-a-row-that-asks-says-what-for/design.md` |
| A `(get sizes :x)` costs 5 steps and the place of `:x` in `sizes`, and the entries passed in `sizes` are 12,497 of those steps | the calculator |
| With each size of `configuration/components.scm` read once into a name, the list takes 34,756 steps, and one more pass over the tabs by their state about 4,600 | the calculator |

The findings `The list shows that a row out of sight asks` of `findings/tabs/` holds two sightings of what this unit builds.

Who the person is and how many tabs they keep is not recorded in the documents of the repository.

## Goals / Non-Goals

- A person who looks at the list knows that a tab which is not in sight asks, and gets to it with one press.
- Not a goal: since when a tab asks, what it asks for, and what the marks of the rows that do not ask stand for. The findings of `findings/tabs/` keep them.
- Not a goal: a change of a row, of the order of the tabs, or of what the app tells the configuration.

## Design levels

- Screen. The person decides which tab to go to. The line says how many wait and takes the press that goes to the next.
- Layout. The line stands at the foot over `설정`, in the form of the two lines that the list has. Its place is kept while it is not there, so the rows and the lines stand at the same places with it and without it.
- Content. `확인할 탭 2개`: the words of the command, which the palette names `확인할 다음 탭`, and a count with its unit.
- Code. The sizes are read once, so that the part stays within the half of the limit.
- Web, Architecture and API. Nothing of them changes.

## Decisions

### The line has a place at the foot that is kept while it is not there

- Reason: a line that comes and goes above the rows moves each row under the pointer at the moment an agent starts or ends waiting.
- Reason for the kept place: a `scroll` leaves no empty room under its last child, so a region that grows when the line goes moves the rows of a list that is scrolled to its end, and one that shrinks when the line comes cuts the row at its lower edge, which can be the shown one. A press that follows the last press on the line would land on a row, and a press on the lowest row would land on the line.
- Cost: the rows have 34 points less of height at all times.
- Dropped: a line that is there at all times and says that no tab is to check. It is a line to read that says nothing on most looks.
- Dropped: a sign at the edge of the region of the rows, drawn where rows that ask are cut. The app knows what is out of sight and does not tell the configuration, and a part of the app that draws into a part of the configuration is a way that the repository does not have.
- Dropped: the rows that ask first in the list. The order of the tabs is the person's, who moves a tab with a key.
- Dropped: the count of the Dock in the list. It counts other tabs than the rows with a mark.

### The line counts what the press goes to

The count is of the tabs other than the shown one that show `◆`, `✕` or `✓`, which are the tabs that `select-tab-to-check` goes through.

- Reason: a count that holds the shown tab would stay at 1 while the press does nothing.
- Cost: the line is gone while the shown tab alone waits, and the count stays above nothing while the person goes between tabs that wait. The row of the shown tab, which is the marked one, keeps its mark and its words.
- While the settings stand in the place of the terminals, the shown tab is the tab behind them, as `select-tab-to-check` does not go to it. Nothing written spoke of it, and it was settled without a question to a person. The row of that tab keeps its mark and its words.

### The sign is `→`, and not the mark of the next tab

- Reason: a mark of one tab before a count of several reads as the kind of all of them, `✓` before `확인할` reads as checked already, and `✕` on a line to press reads as closing. The line of the list draws its sign in one quiet color, so a mark would lose the color that tells it in a row.
- `→` is not a mark of a status, and says that the press goes somewhere.

### The line is the line of the list as it is

- Reason: the component shows a sign, words and the key of its command, and `새 탭` and `설정` are made of it. The key `cmd+shift+u` is then read in the list, where the README alone named it.

### The words are those of the command, as short as the line takes

- Reason: the palette and the menu name the command `확인할 다음 탭`, and one thing has one name.
- The words are `확인할 탭 2개` and not `확인할 다른 탭 2개`. A text in a row has no width of its own, so the words and the key of a line share its room in halves, 91 points each in a list of 240. The longer words need 95, and the document that the built app drew showed them as `확인할 다른 탭 …`, without the count. The shorter ones fit with a count of two digits, as a drawing of that document with them showed.
- Dropped: the line without its key, which gives the words the whole room. The list is where the person learns the key.
- Dropped: another share of the room in the line of the list. It would change the lines `새 탭` and `설정` too, whose keys on Windows are longer.
- Cost: one kind of row says `확인 필요`, and the count holds more rows than those. A finding keeps it. Nothing in the words says that the shown tab is left out.

### The sizes are read once

Each size that a default part reads from `sizes` is bound to a name when the configuration loads, and the parts use the names.

- Reason: the count needs one more pass over the tabs, which the part as it stands has no steps for.
- The tree that each part returns is the same. A value of a file of lines still reaches a part, as the tokens are replaced before the configuration loads.

## Risks / Trade-offs

- The test of the 64 tabs measured the steps of the agent list: 49,482 before the unit, 34,581 with the sizes read once, and 41,396 with the line.
- A configuration in Lisp that defines the table `sizes` anew after the default files loaded does not change a default part any more, as the parts read the names. A search of `specs/` for `sizes` found the table named in one scenario of the spec `design-tokens`, as a place that a file reads from, and no sentence on defining it anew, and a `set` line of a file of lines changes the tokens before the load.
- The file `setting-values.scm` loads after `components.scm`, as it reads the names of the sizes. The order stands in `configuration/init.scm` and in `crates/hanji-configuration/src/shipped.rs`.
- The window on Windows was not looked at, and no test of Windows and none of `web/` was run.

## Scenario review

2 requirements with 14 scenarios were searched, of the requirement of the agent list the sentences and the two scenarios that the main spec does not hold. The run returned 16 clauses, 2 clauses that the scenarios showed in part, and 3 behaviors. It read the deltas as they stood before the look before the build changed them.

A second run searched both requirements as the look left them, "The agent list counts the other tabs that ask for the person" and "The agent list holds one row a tab between its two lines", 2 requirements with 15 scenarios. It returned 18 clauses, 1 clause that the scenarios showed in part, and no behavior.

A third run searched the requirements that the deltas took in after the build, which made two scenarios of the main spec false and one requirement incomplete: "Each component has an example of each of its states" and "Each target is 24 by 24 points or more" of `components`, and "The default window has the agent list at the left" of `lisp`, 3 requirements with 31 scenarios, of which it searched what differs from the main spec. It returned 12 clauses, 1 clause that no scenario showed, 3 clauses that the scenarios showed in part, and 2 behaviors.

Ended: 2027-01-01T22:03:17Z

Ended: 2027-01-01T22:47:13Z

Cut:

- Nothing was cut. The delta of `components` holds the requirement "The agent list holds one row a tab between its two lines" whole, with each scenario of the main spec under its name and two new ones.
- After the look before the build, while the first search ran on the text before it: requirement "The agent list counts the tabs that ask for the person" was written again as "The agent list counts the other tabs that ask for the person": the sign is `→` and not the mark of the next tab, the words are `확인할 다른 탭`, and a press at the place of the line shows no other tab while the line is not there. The scenarios "No other tab asks" and "The last other tab that asks is shown" got the second press. Reason: the look returned that a mark before a count reads as the kind of each counted tab, that `✓` and `✕` mislead on a line to press, and that a press too many lands on a row.
- Then too: requirement "The agent list holds one row a tab between its two lines" was written again: the place of the line is kept while it is not there, and the region of the rows has one height. The scenario "A list with more rows than fit" says 190 points, "More rows than fit, with a tab to check" was taken out, and "The place of the line with and without a tab to check" was written. Reason: the look returned that a press on the lowest row lands on the line that comes, and that the row of the shown tab at the lower edge is cut.
- After the build, before the third search: requirements "Each component has an example of each of its states" and "Each target is 24 by 24 points or more" of `components` and "The default window has the agent list at the left" of `lisp` were taken into the deltas as modified. Of the first, the scenarios "The examples of the agent list" and "The examples of the window" name the line in the examples with a tab that is done and not seen, and three whole rows in the narrow window. Of the second, the scenario "A row that the list cuts" names the fourth row after 22 points. The third says that the default list holds the line over `설정`, with the scenarios "The line over the settings" and "The place of the line over the settings". Reason: the run that built the unit returned that the build made two scenarios of the main spec false and left the requirement of `lisp` without the line.
- After the look after the build: the words `확인할 다른 탭` became `확인할 탭` in each sentence and each scenario of the three deltas. Reason: the look saw the line as `확인할 다른 탭 …`, without its count, in the documents that the built app drew.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The settings stand in the place of the terminals, and the tab behind them alone asks: the list shows no line. Nothing written spoke of it. Settled without a question to a person: that tab is the shown one and is not counted, as `select-tab-to-check` does not go to it | | "While the settings stand in the place of the terminals, the shown tab SHALL be the tab behind them, which the line does not count", and the scenario "The settings stand over the tab that asks" |
| "it is never the marked one" was shown while the settings are open alone | | "in neither run has the line `확인할 탭 1개` that background or bold words" of the scenario "A list with a tab to check" |
| Rows that are scrolled to the last move down when the line goes and the region gets higher | The proposal, as it stood: "no row moves when it comes or goes", and the spec `tabs`: `A change of status moves nothing in the list` | The place of the line is kept: "which is the same with that line and without it", and the scenario "The place of the line with and without a tab to check" |
| The row of the shown tab at the lower edge is cut when the line comes. Nothing written spoke of it | | The same sentence and scenario |
| The place over `설정` shows a sign or quiet words while no tab asks | The delta: "and otherwise it holds nothing" | "shows a sign or a word" in the THEN of that scenario |
| The examples `창/탭 여럿` and `창/좁은 창`, whose third tab is done and not seen, show no line | The proposal: "the line `확인할 탭 1개` in the examples with a tab that is done and not seen" | The THEN of "The examples of the window" names the line in both |
| The default list shows the line while no other tab asks, such as with a count of 0 | The requirement of `tabs`: "the list SHALL show no such line" | "and at no other time" in the requirement of `lisp`, and the first list of its scenario "The place of the line over the settings" |
| The default list gives the rows the place of the line while no other tab asks | The proposal: "Its place over `설정` stays empty and takes no press", and the requirement of the agent list of `components` | "in a place that is kept without it" in the requirement of `lisp`, and the same scenario |

Asked:

- none

Dropped:

- "with the mark of the tab that `select-tab-to-check` would show as its sign", which the first run returned as shown in part: the look took the mark out of the line, and the requirement holds no such clause.
- "The rows scroll between the top and the foot, which stay in view", which the third run returned as shown in part for the line that counts: the requirement of `lisp` says again what the main spec says, "The rows scroll between the two lines, which stay in view", which its scenario "More rows than the list is high" shows for those two lines.
- "Each line shows the key that does the same", which the third run returned as shown in part for the line that counts: the requirement of `lisp` names the lines `새 탭` and `설정` there, which its scenario "The keys of the lines" shows, and says of the line that counts that the spec `tabs` tells it with its key.

Not searched: the sentences and the scenarios that the rows of Added name; and the words `확인할 탭`, which took the place of `확인할 다른 탭` in each sentence and each scenario of the deltas after the look after the build.

## Use as the user

### Before the build

The run was handed the user as a person who runs coding agents in the tabs of hanji on macOS or on Windows, what the list and its rows show today and what `cmd+shift+u` does, and the text of What Changes, of Accepted and of Not changed as it stood then: a line `확인할 탭 2개` with the mark of the next tab as its sign, which is not there while no other tab asks, and a region of the rows that gets shorter and longer at its lower edge. Who the person is, how many tabs they keep, what they use today and what they came for is not recorded, and the brief said so. Nothing was seen: each thing is a reading of that text.

| What the run returned | What was done |
| --- | --- |
| A person with one tab, or with no other tab that asks, never meets the line, and nothing tells of it | Left, and the proposal names it as accepted. The README tells the line |
| What becomes of running agents at an update, and whether the marks need a setting for each agent | Not of what this unit changes |
| `✓ 확인할 탭 2개` with a tab that is done and one that waits for a permission reads as two tabs that are done | Built: the sign is `→`. The decision "The sign is `→`, and not the mark of the next tab" |
| `✕` on a line to press reads as closing, and `✓` beside `확인할` as checked already | The same |
| `확인할 탭` reads as the count of the rows that say `확인 필요` | Left: the words are those of the command. The finding `The line that counts the tabs to check and a row that asks use words that are told apart` |
| The key that the line shows on Windows | The line shows what `key-of` gives for the command on the device, as the two lines of the list do. The brief named the key of macOS alone |
| The Dock says another number than the line | Left, and the proposal names it as accepted |
| The count goes 2, 1, 1, 1 while the person goes between two tabs that wait without answering | Left, and settled without a question to a person: the count is of what a press goes to. The proposal names it as accepted. The words said `다른` for it until the look after the build showed that they do not fit |
| The line goes away while the shown tab still waits, and that reads as nothing left | The same. The row of the shown tab keeps its mark and its words |
| A press too many at the place of the line lands on a row that took its height | Built: the place of the line is kept and takes no press while the line is not there |
| A press on the lowest row in sight lands on the line that comes | Built: the same place |
| The row of the shown tab at the lower edge is cut when the region gets shorter | Built: the region of the rows has one height |
| Whether a `✕` that was looked at goes off the count, as a `✓` does | Not of what this unit changes. The finding `A tab with an error that the person looked at stops asking` |

What the run could not try: every act, as there is no product before the build; the look on macOS and on Windows, such as whether the sign, the words and the key fit in a narrow list; whether the line counts the tabs of another window; a comparison with the tools of today, which are not recorded.

### After the build

The product is an app with a window, and a run that starts it takes the screen and the keyboard of the person who works at the computer. So the run did not use it. It was handed four documents that the built app drew of its agent list with `hanji draw`, the list of five tabs with a tab to check and the list of 64 tabs without one, each in the light look and in the dark look, and the sentence that the README got. It opened them in a browser that it started, and moved the pointer over the line and pressed it there. A press runs nothing in a document.

| What the run returned | What was done |
| --- | --- |
| The line showed `→ 확인할 다른 탭 …  ⇧⌘U`, without its count, in both looks and at each width of the browser: the words need 95 points and their box is 91 | Mended: the words are `확인할 탭 1개`. The decision "The words are those of the command, as short as the line takes". The session drew the document again with `확인할 탭 1개` and with `확인할 탭 63개` and saw both whole. No run looked at the mended line, and the letters were drawn by a browser on macOS and not by the app |
| The README and the documents name the key of macOS, and none for Windows | Left. The line shows the key that `key-of` gives on the device, and the README names the keys of macOS throughout. The window on Windows was not looked at |
| `확인할 다음 탭` of the palette and `확인할 다른 탭` of the line are two near names for one act | The words of the line are `확인할 탭` now, which the name of the command holds but for `다음` |
| The row of a tab whose agent ended shows `■` and no words | Not of what this unit changes. A sighting was added to the finding `A mark of a row that does not ask says what it stands for` |
| In the list of 64 tabs without a tab to check, the rows end at `탭 4`, an empty band follows, and then `설정`: the list reads as ended | Left, and settled without a question to a person: the place is kept so that no row moves and no press lands on another thing. The proposal names it as accepted. In that example the cut falls 8 points before the end of the fourth row |

The line changed its background under the pointer and while pressed, in both looks. The empty place over `설정` showed no change under the pointer or at a press. `설정` stood at the same distance from the foot with the line and without it.

What the run could not try: a press or the key that shows another tab, and the list that moves to its row; the line that comes, counts down and goes; a count of 2 or more; the line with rows out of sight; the command palette; another width of the list; the look on Windows. Each needs the running app or another computer.

Ended: 2027-01-01T22:47:21Z
