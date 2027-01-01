# Design

## Who draws what

The configuration says where the sample stands, how high it is, its corners, its edge, the room around its letters and the colour behind it. The app draws what is in it.

The place is a node of its own, `terminal-sample`, beside the places of the part `:window`. What stands in it has several rows, two colours of text and a cursor, which no property of a text says. A `PlaceName` tells with `stands_in` the part that may hold it, and `building.rs` counts it in the part `:settings` and in an example.

The layout gives the place to the app as `Shape::TerminalSample` with its area, its corners and its padding, among the shapes of the settings. So it scrolls with them, is cut at the edge of their region, and is covered by what covers them, without an order of its own in the picture.

`drawing/sample.rs` makes a `Screen` of the three rows and hands it to `ShownTerminal`, which draws every terminal. The sample shares with the terminals the grid, the colours, the bright bold letters, the shape of the cursor and the rule that keeps the row with the cursor in view. It gives `ShownTerminal` a situation in which nothing else takes the keys, because the cursor of a terminal is an outline while the settings take them.

## The background

The app fills the sample with the background of the terminal at the opacity in force. Behind it stands `color-background-accent`. At an opacity of 0.8 the white of the light appearance becomes a light blue, and at 1 nothing of the blue is seen. The page of the settings could not stand there: in the light appearance it is white, as the background of the terminal is, and every opacity would look the same.

## The blinking

A cursor blinks for 10 seconds after a key or output and then stands still. A click on `커서 깜빡임` is neither, so after a while without a key the sample would not have shown the choice. A configuration that comes into force now wakes the cursor too, and so do the settings when they open: a person who opens them with the mouse would else see a cursor that stands still beside a switch that says that it blinks. It does so for the terminals as well, where a change of the files is as rare as a key that is pressed.

## What differs from the approved drawing

| In the drawing | In hanji | Reason |
| --- | --- | --- |
| A gradient of two colours stands behind the sample | One colour, that of the main button | The language has no gradient, and the children of a node never lie over each other. One colour tells a lighter background from a full one |
| The corners have a radius of 12 | 10 | The card under the sample has 10 since the settings were built, and the two stand under each other |

## Decisions

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The sample is 104 points high at each size | The rows under it stay where they are when the size changes, and the person goes on clicking `+` | A sample that grows: each click would move the button |
| The row with the cursor stays in view, and the rows over it go | It is the rule of each terminal, and the cursor is what two of the settings change | The first row: at a large size the shape of the cursor would not be seen |
| A second sample is refused, and none is allowed | One shows everything, and a person's own settings keep working | Any number |
| The sample is not read aloud | Each value that it shows is read in the row of its setting | Its words: they say nothing of the settings |
| The padding is a property of the place | The app draws the letters, and the room around them is a matter of the look | A node with a padding around the place: the background would end at the letters |
| `:window-padding-x` is not added | The box has a room of its own, and the settings have no row for the option | Adding it: a wide margin would leave a narrow window no letters |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Does a change of state move only what the user asked to move? | The box keeps its size and its place at each choice | `settings`: "A choice shows in the sample" |
| Screen | Do the current state and what is shown match? | The sample is drawn with the values in force, by the code that draws the terminals | `settings`: "The sample of a person without a configuration" |
| Layout | Does each region keep its size? | The box is as wide as the column and 104 high, also in a narrow window | `settings`: "A narrow window", "A large size" |
| Content | Is each word on the screen needed? | The three lines hold what the settings change: bold green letters, Korean and Latin letters, digits and the cursor | `settings`: "The sample of a person without a configuration" |
| Catalogue | Does each component name its states and tokens? | `C-18` names its one state, its five tokens and what its user must keep | `catalog` |

## Scenario review

One run searched 17 requirements with 148 scenarios: 65 clauses, of which 9 had no scenario in their requirement and 10 were shown in part, and 5 behaviors. Of a requirement that the unit only adds a sentence on the sample to, it read the sentences on the sample. The 6 requirements in which a count alone changes, three of `catalog`, two of `design-tokens` and one of `lines`, were not searched.

Ended: 2027-01-01T07:15:58Z

Cut:

- `settings`, "A sample shows the look of the terminal over the rows of `모양`": split into four requirements, because its first draft stated four behaviors. What the sample shows stays in it. "The sample keeps the row with the cursor in view", "The cursor of the sample is that of a terminal which has the keys" and "The sample takes no input" hold the others, each with its scenarios.
- `settings`, the scenario "The terminals under the settings": reworded as "A program asked for a cursor that blinks", because what it showed is the cursor of the sample and not that the terminals are covered.
- `components`, "The settings hold a head and a row for each setting": the look of the sample is in a requirement of its own, "The sample of the terminal is a box that the app fills".
- `lisp`, "A node is made by a function of its kind": how many samples may stand is in a requirement of its own, "The settings hold at most one sample".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The sample stands between the title `모양` and its rows | | "The sample of a person without a configuration" |
| The sample follows a size that a key gave and a colour that a file gives | | "A size and a colour that no row of the settings gave" |
| The cursor keeps its shape while a question takes the keys | | "A question takes the keys" |
| A program that hid its cursor, and one that asked for a steady one | | "A program asked for another cursor" |
| The lower edge of the place of the settings cuts the sample | | "A window that ends in the sample" |
| A notice and the panel for other computers cover the sample | | "Something over the settings" |
| An example without a sample is no error | | "Settings without a sample" |
| `:padding` and `:radius` of a sample | | "The look of a sample" |
| The sample in a document has the background of its appearance | | "A sample of a terminal in a document", with both appearances |
| The example `빈 자리` holds nothing of what the app draws | | "The look of the sample" of `components` |
| Output alone keeps the cursor blinking | | "Output without a key" |
| A row that is higher than the room is cut | "A single row that is higher than that room is shown whole" | "A large size", with a row of 84 points |
| The settings open by the mouse after a while, and the cursor of the sample stands still though `커서 깜빡임` is on | "without an opening of the settings" | "The settings open while the cursor stands still" |
| A sample without `:background` shows no difference between two opacities | The sentence of `lisp` allows it: "without `:background` what lies under it is seen" | "The look of a sample" |
| The height of a sample without `:height`. The run read it as 0, and a test showed that it is what is left over | "takes a share of the space that is left over" | "A sample without a height" |
| The terminals have the colour that stands behind the sample | The limits of the proposal, which now name it, allow it. The proposal had said that no terminal has that colour | none |

Nothing written answered the last five behaviors. The session settled them, because each is met only with a large size, settings that a person wrote or a colour that a person seldom has, or after a while without a key, and the report of the unit names them.

Asked:

- none

Dropped:

- "`terminal-sample`, which the part `:settings` alone may hold" and its two places in "A node is made by a function of its kind" of `lisp`: "A sample in another part than the settings", "Two samples" and "The sample in the settings" show them.
- "which the app draws as the spec `settings` says" of `lisp`: the scenarios of `settings` show it.
- "which is seen through that of the terminal where the opacity lets through" of `components`: "A background that lets through" of `settings` shows it.
- The place of the sample in "The settings hold a head and a row for each setting" and in "The rows of a group stand on one raised surface" of `components`: "The sample in the settings" shows it.

Not searched: the sentences and the scenarios of the table above.
