# Design

## The place and the side of a notice

`PlacedNotice` of `crates/hanji-app/src/drawing/notice.rs` is made from the words, the place that notices have, the height of a line and a side. It gives the area that is drawn, clicked and told to a screen reader, so that the three never differ.

The place is that of the terminals without the find bar, which the session sets when it lays the window out. `Notices` keeps a side with each notice. `App` chooses it once, when the notice comes to be shown, from the row of the cursor of the focused terminal at that moment. A notice that is told clears the side of those that it covers, so that one of them chooses anew when it is shown again. While the settings, a panel or the text of an ended program is shown, the session gives one side for every notice, which stands before the kept one.

The width of the words is reckoned by `width_of` of `crates/hanji-app/src/words.rs`, which the panels for other computers used before, and the lines are broken by the same function as theirs.

## The address of a link

The address leaves `Notices`. The session gives `App` the address and the place of the pointer, and `PointedAddress` of `crates/hanji-app/src/drawing/address.rs` draws the label in the place that notices have. A lasting notice and the address are therefore both shown, and the label gives way to the find bar.

## The words of a failure

`crates/hanji-configuration/src/sentences.rs` gives the words for each kind of an error. The kinds of `hanji-lisp` keep their names: the log, the command that checks a configuration and its JSON hold them.

## Why no tab was opened

A refused opening becomes a notice of its own kind, `Notice::NoTabWasOpened`, in the place of one of something that happened. The session keeps its text while the window shows no tab, and drops it when a tab is shown or another computer is chosen.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| At the top of the terminals | The rows at the top are the oldest output. The input of an agent, the box of an ended agent and the buttons stand at the bottom | The lowest row of the terminal: it covers the input of the agent. A corner of the window: it covers the list or its buttons |
| At the lower edge when the cursor would be covered | In a new shell the prompt is in the first row, and the person types there | Always at the top |
| The side depends on the row of the cursor | A box in the middle of a wide window stands beside the cursor, and what the person types next in that row would run under it | The cell of the cursor alone |
| At the lower edge while the settings or a panel is open | Their title and the button `닫기` stand at the top | Over them at the top |
| At the top while the text of an ended program is shown | That text and its button stand in the lower part of the terminal, and nobody types there | The side of the cursor that the program left |
| The side is kept until the notice leaves | A box that jumps while a person reads it is not read | The side of each moment |
| The colours of the text and of the background are exchanged, as before | The box has to differ from the output around it, in each theme, and a theme gives no other colour for it | The look of the box of an ended agent: it stands on an empty part of the terminal, a notice stands on text |
| The app's font at the size of its other texts | The words are of the app and not of the program | The font of the terminal |
| The address stays at the lower edge | A person looks for the address of a link there, as browsers show it | The box of a notice: it would come and go at the top with each link that the pointer passes |
| The place of a failure stays `file:line:column` | It is what editors and the log write | Words for the line and the column: longer, and in another form than the log |
| The nearest name and the text of `error` are in the log alone, but for a line that was left out | A notice is read at a glance, and the place leads to the line | The whole message of the failure in the notice |
| The reason belongs to the computer that refused | Another computer may have the program | The reason stays while no tab is shown |
| A refusal that was told in a notice beside a tab is not told again after that tab closed | It was read, or is about an opening of long ago | The reason of the last refusal, whenever it came |
| The reason stands where the button is | The person reads why and presses `새 탭` again in one place | A notice that stays: it covers a part of an empty window, and its text stands apart from the button |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Do the current state and the available actions match? | A window without a tab says why, with the action that tries again | `tabs`: "A computer without the program of the start command" |
| Screen | Does a change of state move only what the user asked to move? | A notice moves nothing and stays on its side | `window`: "The cursor moves while the notice is shown", "A notice while the user types" |
| Screen | Does the information shown help the action? | The place and the words of a failure say what to mend | `lisp`: "Each kind of an error" |
| Content | Is each thing named by one name? | `설정 파일` names the file in the menu, in the settings and in the text for a missing program | `tabs`: "A computer without the program of the start command" |

## Scenario review

6 requirements with 30 scenarios were searched. The run returned 43 clauses, 19 of them not shown or shown in part, and 8 behaviors.

Ended: 2026-12-31T02:49:32Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The middle of the place, the distance of 8 points, the width of the words, the colours and the font | | `window`: "A short sentence beside the list" |
| A line is at most 480 points wide | | `window`: "A long sentence in a wide window" |
| A word that is wider than the box | | `window`: "A word that is wider than the box" |
| The distance to the find bar at the top and at the lower edge | | `window`: "The find bar is open", "The find bar stands over the last rows" |
| The focused terminal alone counts | | `window`: "The cursor of the terminal without the keyboard" |
| A notice at the top stays there when the cursor comes | | `window`: "The cursor moves while the notice is shown" |
| The label is as long as the address and stands at the left | | `window`: "A short address" |
| The label takes no click | | `window`: "The pointer goes to the label" |
| A failure without a kind | | `lisp`: "A failure without a kind" |
| A fault without a nearest name | | `lines`: "A fault without a nearest name" |
| The reason stands over the button, and `열린 탭이 없어요` is gone | | `tabs`: "A computer without the program of the start command" |
| The notice leaves the nearest name out, and the text that was given to `error` | "What the error says beyond that, such as the nearest name or the text that was given to `error`, stands in the log" allows both | `lisp`: "What an error says beyond its kind" |
| A notice covers the title of the settings or of a panel | "While the settings or the panel for other computers is open, a notice stands 8 points above the lower edge" | `window`: "A choice that cannot be saved", "The panel for other computers opens under a notice" |
| A notice covers the text of an ended program | "While a text stands in a terminal in the place of a program that has ended or did not start, a notice stands at the top" | `window`: "A shell that ended at its start" |
| A notice that is shown again covers the cursor | "A notice that a later one covered comes again when the later one leaves" | `window`: "A notice is shown again" |
| The label covers the find bar | "Where the find bar stands at one of these edges, the label stands beside the find bar" | `window`: "The find bar and a link in the lowest row" |
| The settings hide the reason, and nothing tells it | "While the settings cover that place" | `tabs`: "The settings cover the place" |
| The reason of one computer is shown for another | "another computer is chosen" | `tabs`: "The window changes to another computer" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the sentences of the table, the requirement "A notice leaves open settings and an open panel usable", and two sentences that the building made exact: a notice looks at the whole row of the cursor, because the person goes on typing in it, and the label of an address stands at the edge of the place, whose height need not be a whole number of rows.
