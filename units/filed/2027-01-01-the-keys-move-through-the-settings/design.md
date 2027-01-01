# Design

## Who knows what

The places are read from the layout. `Plan::places_to_press` gives each node of a part that has an `:on-click` and a size, in the order of the tree, also one that is scrolled out of view. What VoiceOver goes through leaves those out, so the keys do not use that list.

`steps.rs` says where a step leads from one area among others. It knows areas alone, and neither nodes nor keys, so its rules are tested without a window.

`reached_by_keys.rs` of the session holds the reached place as the part, the number of the place and the count of the places at that moment. The trees are built anew after each choice, and the command of a place changes with the value, as that of `+` does. The number and the count stay, so the place is found again in the new tree. When the count is another one, the number could mean another thing, and the place is given up.

A press of Space or Return runs the command of the node, as a press by VoiceOver does. It sends no click, so nothing has to be true of the pointer.

The line is a shape that the plan gives after those of the part, in a group that is cut where the scrolls around the place are cut. It is no node, so it takes no room and the configuration builds nothing anew when it moves. The configuration gives its colour alone, with `:focus-border`.

## The keys among the others

The order of the spec `window` stays. The first start takes a key before the bindings of the configuration, and the open settings after them. A binding needs Command, Control or Option, except on a key such as `f5`, so no binding takes Tab, an arrow, Space or Return from the settings. A held key comes to the one that took its press, so a repeat goes on through the places and never to a terminal.

## What differs from the approved drawing

The drawing was a page in a browser, which moves through its buttons by Tab and draws a line of 2 points, 2 points off. Of the arrows it showed nothing.

## Decisions

| Decision | Reason | Not chosen |
| --- | --- | --- |
| In the first start, Return presses the reached place and takes the line away | Return on a folder that has the line would else start in another folder than the one that the person is at. Without the line the next Return starts, as at the opening | Return that always starts: the line would stand around a folder in which nothing starts |
| In the settings the place stays after Return | A switch is turned back by the same key | Giving it up there too |
| No line at the opening | A mark that nobody asked for is one more thing on the screen | A line around the first place |
| Shift with Tab begins at the last place | The row that opens the file is one key away, and each way through a window begins at its end so | The first place for both |
| The arrows stay at the end of the rows and of a row | A person who holds an arrow ends at an end that they know | Going around, as Tab does |
| The place is given up when the number of the places changes | A count that changes means other rows, and the same number could stand on another setting | The place with the same number, or the last one |
| The line has the `:foreground` of the terminals where the configuration names none | The settings of a person can be used by the keys too, and that colour can be read on their background | No line, or a fixed colour |
| `color-border-accent` is the token, in the dark appearance as `#6f9cf3` | It is the colour of the line around the chosen folder. The line around a choice lies partly on the chosen choice beside it, on which the earlier `#5b8def` reached 2.67 to 1. The new one reaches 3.17 there, and more on the page, on a group and on the track | A token of its own; a line inside the choice, which would be another form than around every other place |
| A press by Space or Return scrolls to the place | A switch that the wheel moved out of view would change out of sight | No scrolling, or a press that does nothing |
| The place at the same number stays the reached one when another thing came there | The command and the words of a place change with its own value, so neither tells whether it is still the same thing. The line shows where the keys are | Giving the place up after each change, which would take the line away after each Space |
| A notice covers the line | The spec `window` lets a notice cover what lies at the lower end, and it goes at a click | Room under the last row |
| A menu of a key stands under the reached place | The eyes of the person are there. At the corner of the terminals it would stand over other rows | The corner, as for a key without a reached place |
| Every button is reached, whatever macOS is set to | In the settings of hanji nearly everything is a button, and with the switch of macOS off Tab would reach nothing | Asking macOS |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Does a change of state move only what the user asked to move? | The line takes no room, and the settings scroll only as far as it needs | `moving-by-keys`: "The line in the default configuration", "A place in view" |
| Screen | Does the person see where they are? | The line stands around the one reached place | `moving-by-keys`: "A line stands around the reached place" |
| Look | Can the line be seen on what is around it? | It reaches 3 to 1 on the four backgrounds that it can lie on | `design-tokens`: "The line as committed" |
| Catalogue | Does each component name its states and tokens? | `C-9` names the token of the line, and `C-9` and the question of the first start say what the keys do | `catalog` |

## Scenario review

One run searched 13 requirements: 52 clauses, of which 22 had no scenario in their requirement or were shown in part, and 7 behaviors. It gave no count of the scenarios. Of a requirement that the unit changes in a sentence or a row, it read what is new. It also found that the spec `window` let a menu of a key open at the corner of the terminals, while `moving-by-keys` lets it open under the reached place.

Ended: 2027-01-01T08:00:13Z

Cut:

- `moving-by-keys` / `A held key goes on through the places`: written as a requirement of its own, apart from `Tab goes through every place` and `The arrows go between the rows and along one`, because what a repeat does is one behavior for all these keys.
- `moving-by-keys` / `The part scrolls to the reached place`: taken out of `A line stands around the reached place`, which had held both.
- `first-start` / `Another folder is taken with the keys`: written, because Return now does two things, one after the other.
- `design-tokens` / `The line around the chosen folder can be seen`: renamed to `The line in the accent colour can be seen`, because two lines have that colour now. `A line that is hardly seen around a choice` was written for the third background.
- No scenario of a main spec was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Before the first place comes the last | | "Backwards" |
| Tab with Command, an arrow with Control and with Option, Space and Return with another key | | "Tab with another key", "An arrow with another key", "Space and Return with another key" |
| The arrow to the left stays at the first place of a row | | "Along a row" |
| Return presses once, however long it is held | | "A held key" |
| Space does nothing in the first start while no place is reached | | "Nothing is reached" |
| An arrow and Shift with Tab go on while they are held | | "An arrow and Shift with Tab are held" |
| The accent colour in the dark appearance and in the first start | | "The line in the default configuration" |
| The line stands around the reached place alone, and over what the part shows | | "The next place", "A choice beside the chosen one" |
| Scrolling up, no further than needed, and through two scrolls | | "The last place of a low window", "A scroll in a scroll". The code scrolled the inner one alone, and both now |
| The place is given up by another button, by a press beside the places and when the first start comes | | "A press beside the places", "The first start comes" |
| `:focus-border` on a `scroll`, and on no place of the app | | `lisp`: "The nodes around a place give the line its colour", "A place of the app with the colour of the line", "A property of another kind of node" |
| A held Return chooses the folder and, at its repeat, starts | `moving-by-keys`: "its command runs once for a press, however long the key is held" | "Return is held on a folder of the first start" |
| The cursor of VoiceOver follows the keys | "What VoiceOver reads, and where its cursor stands, do not follow the keys." | "VoiceOver is on" |
| The line is hardly seen on the chosen choice beside the reached one, 2.67 to 1 in the dark appearance | `design-tokens`: the contrast of 3 to 1 holds against `color-background-thumb` too | "A line that is hardly seen on the chosen choice beside it". The token is `#6f9cf3` now |
| A switch that the wheel moved out of view changes out of sight | "and when Space or Return presses one" | "Space after the wheel" |
| A menu of a key at two places | `window`: "Else it opens with its upper left corner at the lower left one of the place that the keys of the spec `moving-by-keys` reached" | "A menu while the keys are at a place" |

Settled by the session, as rare cases, and told in the report:

- A notice covers the line at the lower end. The sentence "A notice that the spec `window` puts over the lower end of the part covers the place and its line" allows it, and "A notice over the last place" shows it.
- Another setting at the same number becomes the reached one. The sentence "the place that is now at the same number is the reached one" allows it, and "Another setting at the same number" shows it.

Asked:

- none

Dropped:

- "also one that is scrolled out of view": "The last place of a low window" and "Several keys at once" show it.
- "in the first start it does what the spec `first-start` says": "Another folder is taken with the keys" of `first-start` shows it.
- The new parts of "A key goes to one place" of `window`: the scenarios of `moving-by-keys` show them.
- A bound arrow that gives way to the line in the first start: the requirement "A key is written as modifiers and a name" of `lisp` refuses an arrow without Command, Control or Option, and an arrow with one of them is no step.

Not searched: the scenarios and the sentences that this review added, and the requirements "The tokens have these values" of `design-tokens`, "The row of a folder shows its name, its path and whether it is the chosen one" of `components` and "A menu of a command is a menu of macOS" of `window`, which this review changed.
