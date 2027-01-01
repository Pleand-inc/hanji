# Design

## The one place

`press_the_mouse` of `crates/hanji-app/src/session/pointing.rs` asks in a fixed order what lies at the point: a question, the panel, an open field, a button of a text in the place of a terminal, a terminal, the nodes. `App::takes_the_mouse` stands before it with the notice and the window without a holder. The colour under the pointer does not ask in this order: `what_looks_pointed_at` takes each node at the point.

One function of the session answers what a press of the left button at a point reaches, as an `enum` with a variant for each: a notice, a button, a row or a button of the panel, a field, a terminal, a node, or nothing. That of a terminal says what the press does there: it opens a link, goes to the program, selects, or gives the terminal the keys alone. `press_the_mouse` acts on the answer, the picture takes its colours from it, and the shape is a `match` over it. What is not reached can then neither be coloured nor get the hand, and a further variant does not compile until it has a shape. The answer is bound to things and not to places, so a thing that moves to another window keeps its shape and its colour.

`advance` of the session asks it at its end, after everything that came was taken, so a thing that comes under a pointer that stands still is met too, and no shape of a step in between is sent. While a button is held, the shape of the press is kept, and the pressed thing is the one that `HeldBy` holds, as long as the answer at the pointer is the same thing.

The shape goes to the window program as an order of its own in `crates/hanji-configuration/src/pipe/order.rs`, of the next free kind, with one of three values, and only when it differs from the one before. The two window programs carry it out and decide nothing.

## macOS

`Canvas` of `swift/hanji/Sources/Canvas.swift` adds one cursor rectangle over its bounds in `resetCursorRects`, with the shape that was ordered last, and the order calls `invalidateCursorRects(for:)`. AppKit then keeps the title, the edges and a window that is not active.

`Input`, the text view that takes what is typed, lies over the picture at the place of the input and is 2000 points wide. AppKit gives a text view a tracking area with which it shows the I-beam, so `Input` takes no tracking area. A trial on a Mac of GitHub showed the I-beam over that row with the area, and the ordered shape without it. In the same trial the shape changed under a pointer that stood still, and the title and an edge had the shapes of macOS once the pointer was moved by events of the mouse. After `CGWarpMouseCursorPosition`, which sends no such event, the hand stayed over both.

## Windows

The class of the window has the arrow, and `windows-window` has no way to change it. The call that sets a shape is not in `winsafe`, and the calls that change a class or send a message are unsafe there. Windows itself sets the shape when the pointer moves: it takes that of the class of the window under the pointer. The module `gui` of `winsafe`, which is in use as a package and whose windows the tests make already, makes in safe code a child window with a chosen shape.

The hand, the text shape and the arrow of the classes are those of the system, so the size and the look that a person set for them in Windows hold.

So `hanji.exe` holds, for each of its two windows, two child windows without a brush and without a picture, one of a class with the hand and one with the text shape. Each covers the picture and more, so it needs no change with the size of the window. The order for the hand shows the one, that for the text shape the other, and that for the arrow hides both. When a child appears or goes, Windows asks for the shape again.

- A child of `winsafe` is made only while a window of `winsafe` is made. A window that is never shown makes them, `hanji.exe` serves its own windows inside the message that tells of that making, and `SetParent` moves the children into the windows of hanji. They go back before a window of hanji is destroyed.
- The first window of `windows-window` is made before, because the module `gui` sets the awareness of the scale of the display to the system when none is set yet.
- The mouse messages reach the child. It hands the moves, the presses and the releases on to the code that takes those of the window, with the same places, because both begin at the same corner. The wheel and the message before an activation go up to the window by themselves. A press takes the capture for the window, as today.
- When a child appears under a pointer that stands still, Windows tells it of a move to the same place. `hanji.exe` hands on no move to the place that it told last.
- When a child appears, Windows tells the window that the pointer left it. That message counts only when the pointer is over neither the window nor its child. The child asks to be told of the leaving too.

A trial of this way ran on `windows-latest`, with the first window of `windows-window` and a picture of the composition in it. For the arrow, the hand and the text shape, given one after the other, `GetCursor` answered with the shape that was given, before the pointer moved and after a move. The other results:

| What was looked at | What the trial showed |
| --- | --- |
| The picture under the child | Its colour on the screen was the same |
| A move, a press and a release over a child | They reached the child, with the places that the window has |
| The wheel over a child | It reached the window |
| A child that appears under a pointer that stands still | The child got a move at the same place, and the window was told that the pointer left. Which of the two came first differed |
| The awareness of the scale | It stayed that of each display |

## The colours

The contrast of each text on each background was computed as WCAG 2 defines it. The values of the first drawing were hover `#dedee4` and `#34343a`, shown `#cfcfd8` and `#404048`, and a further colour for a press, `#c2c2cd` and `#4a4a53`.

| Background | Lowest contrast of a text on it, light | Dark | Taken |
| --- | --- | --- | --- |
| Hover, `#dedee4` and `#34343a` | 5.39 | 5.42 | yes |
| Shown, `#cfcfd8` | 4.22 with the error `#b3261e`, 4.66 with `#a8221b` | | with the error `#a8221b` |
| Shown, `#404048` | | 4.498 with the error | no, `#3f3f46` stays, with 4.575 |
| Pressed, `#c2c2cd` and `#4a4a53` | 3.70, and under 4.5 for four of the five texts | 3.84, and under 4.5 for three of the five | no |

The contrast against what is around it is 1.21 on the panel and 1.30 on a raised surface for hover in the light appearance, and 1.27 and 1.16 in the dark one. Shown against hover is 1.16 and 1.18. Before, hover on the panel was 1.10 and 1.16.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The hand over each thing that a press runs, on both systems | One sign for one thing, also where a colour of a person is faint | The arrow on macOS with the colour alone: the two systems would differ, and the colour of a person can be the same as the ground |
| A press has the background of the shown row | It passes with one text changed, and what is pressed looks as what is taken | A further token with the pressed colour of the drawing: seven values of texts, four light and three dark, would have to change to be read on it |
| The error `#a8221b` in the light appearance | The shown row can be darker, and hover has room between it and the panel | A lighter shown row: 1.31 is then the whole range between the panel and the shown row, with hover inside it |
| The arrow over a terminal whose program asked for the mouse, and the text shape with Shift | A press there goes to the program and selects nothing | The text shape: it would promise a selection |
| The arrow over a text that the app shows over a terminal, and a press there that selects nothing | The rows under the text cannot be seen, so a press that selects them copies what nobody chose | The text shape, with the selection of the hidden rows left as it was: it would promise that the text of the app can be selected |
| The arrow for an app that begins in a window in which another app ended | The new app tells a shape only when it differs from the arrow, so the window program goes back to the arrow by itself | The app tells the arrow at its start: one more message for each window, and nothing for a window whose app is missing |
| The shown row and the chosen choice keep their colour and get the hand | A press on them is taken, and their colour says that they are the ones | A colour of their own under the pointer, which would be a further step between shown and pressed |
| A property for the colour of a press | A configuration gives every colour of a node, and the check of the tokens then covers this one | The app mixes it: it could not be checked against the texts of a person's node |
| 15% and 20% of the text for a row and a button that the app draws, 15% and 25% of the background for a first choice | On 20% a supporting text still has 4.85 and 4.69 in the shipped looks. 15% is stronger than the 10% of a chosen row, so a chosen row under the pointer changes too | 10%, which is the ground of a chosen row |
| The least contrast of 1.15 as a check | It is just under the lowest value that is taken, 1.155, and refuses the light value of before, 1.10. It keeps a later change from going back, and does not measure what a person sees: the dark value of before, 1.16 on the panel, passes it, and only the 1.06 on a raised surface fails | No check |
| Child windows of `winsafe` on Windows | Safe code of a package in use, and Windows sets the shape itself | See the table below |

Ways for Windows that were not chosen:

| Way | Why not |
| --- | --- |
| `SetSystemCursor` of `winsafe` | It changes the shape in every program of the computer |
| A message for the shape that is written by hand and sent through `IsDialogMessage` | `winsafe` marks the sending of a message as unsafe, and this call would go around that mark |
| `CoreIndependentInputSource` of the package `windows`, whose `SetPointerCursor` is safe | Its use in a desktop program is not known, and it takes the input of the mouse from the window |
| `InputCursor` of the Windows App SDK | hanji would need its runtime, and the programs need nothing installed |
| A further package that sets the shape | It would only hide the unsafe call |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Do the current state and the available actions match? | The shape and the colour come from what a press reaches | `window`: "What takes no press", "A question and the panel over the window", "Something lies over the row" |
| Screen | Does a change of state move only what the user asked to move? | A fill changes and nothing has another place | `window`: "A row is pressed and released" |
| Screen | Do screen transitions hand over input correctly? | The shape follows what takes the place of a closed thing, and the release goes where it goes today | `window`: "Something else comes under a pointer that stands still", "A press that leaves its button" |
| Layout | Does each region keep its size? | No measure changes | `components`: the sizes of the examples stay |
| Content | Has one thing one name on each screen? | No word is added | none |
| Catalogue | Does each component name its states and tokens? | The button names one token more, and the entries say what a press shows | `catalog`: "The tokens of the button and of the frame" |

## Scenario review

One run searched 28 requirements with 177 scenarios: 211 clauses, 25 of them not shown or shown in part, and 5 behaviors.

A second run searched "The shape of the mouse tells what a press does" and the two requirements on the shape that the window programs show, after the build had changed a sentence of each: 18 clauses, one of them not shown, and 5 behaviors, two of which are the same one on macOS and on Windows.

Ended: 2026-12-31T22:52:57Z

Ended: 2027-01-01T00:20:29Z

Cut:

- "The shape of the mouse takes nothing from the window of Windows" was split: the picture went to "The shape of the mouse leaves the picture on Windows as it is", with its scenario, because the requirement stated two behaviors, what the app is told and what is seen.
- "A look whose words could not be read on the ground" lost the clause on the hand of its THEN, because it joined the ground with the shape, which do not affect each other. "What the app draws by itself" shows the hand over a button.
- "Something lies over the row" was reworded, with a button of the settings under the notice, because a notice stands over the terminals, where the settings are, and not over the list.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A press that begins elsewhere and moves onto a node | "While the left button, pressed over a node that runs a command on a click, is held" | "A press that began elsewhere" |
| A right button, and a press that begins elsewhere, over what the app draws | "while the left button, pressed over them, is held" | "A press that is not one of the button" |
| The edges and the places stay | "The words, the edges and the places stay" | "A button that is not the first choice" |
| A notice goes at the press | The table of the requirement | "A notice" |
| A press on a button that lies on a row | "a press reaches the button, and the row keeps its ground" | "A row of the panel, and a button on it" |
| The contrast of a row, of a notice and of a press alone | "Under the pointer the thing then keeps the ground that it has at rest, and pressed the one that it has under the pointer", which this review made of "the thing keeps the one that it has at rest" | "A look whose words could not be read on the ground", "A look whose words could not be read on the ground of a press alone" |
| A thing that the app draws, under a question, the panel or a notice, takes the ground for the pointer | "What lies under a question, the panel of the computers or a notice does not change its colour any more" of the proposal, and a sentence of the requirement that this review added | "Something lies over a button" |
| A thing that the app draws takes the ground for the pointer while another app is active | "What stands under the mouse shows what a press there does" of the proposal: a press on a window that is not active makes it active and runs nothing. This review added the sentence | "Another app is active" |
| A supporting text on the ground of a pressed row alone | "or with the ground of a row under the pointer or of a pressed one" | "A look whose mix cannot be read on a pressed row" |
| A sentence of a row, and the code that a person types | "A supporting text is a note or a sentence of a row" | "A sentence of a row, and a typed code" |
| A move that is told at the same place when the shape changes | "a change of the shape alone tells the app nothing" | "The shape changes under a pointer that stands still" of `windows` |
| A ratio that is under the least one before it is rounded | "is 1.15 to 1 or more, without rounding" | "A contrast just under the least one" |
| The other pairs of backgrounds, and the dark appearance | "The check of the tokens fails on a lower ratio" | "Each pair that cannot be told apart" |
| The background of the pointer is stronger than that of the shown row | "so is that of the shown row and of the chosen choice, which has to stay stronger than it" of the proposal, and a clause that this review added | "The pointer is stronger than the shown row" |
| The other properties whose value no token gives, a turning sign without a colour | "The check of the tokens fails on a value that no token changes" | "Each other value that no token gives" |
| A token of another kind in the further properties | "on one that changes another property than those of its kind" | "A token used for another kind in the other properties" |
| An example on another background | "has a node with that background around it" | "An example on another background" |
| A background for the pointer or for a press on a node that has none | The table of the properties | "A property of another kind of node" |
| A value that is no colour, no command, no text and no tab | The table of the properties | "A value that is no colour", "A value that is no command, no text and no tab" |
| A document keeps the colour for a press after the pointer left, or shows it on a row around the pressed node or on a node without a command | "A document shows what the app would draw", and a sentence that this review wrote anew | "A press that leaves its row", "A press on a node in a row", "A press on a node without a command" |
| A press on a text over a terminal gives that terminal the keys, and ends a selection above the text | "a press on it gives that terminal the keys and does nothing else, so what is selected stays", which this review wrote from "and nothing else" of the proposal | "A press on a text that stands over a terminal" |
| The hand in the main window while the quick terminal has the keyboard | "What stands under the mouse shows what a press there does" of the proposal: a press on a window that is not active makes it active and runs nothing. This review added "and everywhere in a window that is not active" | "A window that is not active" |
| The hand over the text on a missing app, after an app that gave the hand | "Its button keeps the look and the shape that it has today" of the proposal, and "When an app ends, its window goes back to the arrow" of both systems | "The quick terminal gets another app", on macOS and on Windows |
| One shape for both windows of macOS | "What stands under the mouse shows what a press there does" of the proposal, and "that the `hanji-app` of that window gave last" | "Two windows" of `window` |

Asked:

- none

Dropped:

- "over a menu" was taken out of the two requirements on the shape that the window programs show: a menu is a window of the system, and nothing of this change reaches it.
- "so the size and the look that the person set for them in Windows hold" was taken out of the requirement on Windows. It follows from the sentence before it, which "Each shape" shows, and stands in this design.

Not searched: what this review added.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Whether the shape that a program set is seen on the screen of a computer with a mouse. The computer of the trial has none, so Windows showed no pointer there | A look at a computer with Windows 11 and a mouse |
| Whether a screen reader meets the child windows | A look at the tree that a screen reader gets |
| How strong the colours look to a person | The examples of the catalogue, drawn in both appearances |
