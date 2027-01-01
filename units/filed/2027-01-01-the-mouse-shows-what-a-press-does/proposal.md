# The mouse shows what a press does

## Why

Nothing in hanji looks as if it could be pressed. The shape of the mouse is the arrow over everything, over a terminal too. The colour that a row, a button or a choice has under the pointer differs from what is around it by a contrast of 1.06 to 1.18, measured on Windows 11, which is hardly seen. A question, the panel of the computers, a text in the place of a terminal and a window without a holder have no colour under the pointer at all, and nothing changes while it is pressed.

What stands under the mouse shows what a press there does, by the shape of the mouse and by its colour, decided in one place for macOS and Windows.

## What changes

- The shape of the mouse is the hand over each thing that a press runs, the text shape over a field and over a terminal in which a press selects, and the arrow elsewhere.
- The background under the pointer is stronger, and so is that of the shown row and of the chosen choice, which has to stay stronger than it.
- What is pressed has the background of what is shown or chosen until the release.
- The buttons and the rows that the app draws by itself, and a notice, get a ground for the pointer. The buttons and the rows get one for a press too.
- What lies under a question, the panel of the computers or a notice does not change its colour any more, because a press does not reach it.
- What the app draws by itself shows the pointer only while the window is active, as the nodes do today.
- A press on a text that the app shows over a terminal, such as the one on a program that ended, gives that terminal the keys and nothing else. Today it also selects the rows that the text covers, and opens a link among them while Command is held.
- A node of a configuration can have a background for a press, `:pressed-background`.
- The red of an error is a little darker in the light appearance, so that it can be read on the stronger background of the shown row.

Each thing that the pointer meets:

| Thing | Shape today | Shape after | Colour under the pointer today | After | While it is pressed, after |
| --- | --- | --- | --- | --- | --- |
| A row of the list, a tab of the bar | arrow | hand | faint | stronger | as the shown one |
| The shown row, the shown tab | arrow | hand | its own | its own | its own |
| A button of the list, of the bar and of the settings | arrow | hand | faint | stronger | as a shown row |
| A choice of the settings | arrow | hand | faint | stronger | as the chosen one |
| The chosen choice | arrow | hand | its own | its own | its own |
| A row and a button of the panel of the computers | arrow | hand | none | a ground | a stronger ground |
| A button of a question, of a text in the place of a terminal, and of a window without a holder | arrow | hand | none | a ground | a stronger ground |
| A notice | arrow | hand | none | a ground | it goes at the press |
| A link, while Command is held | arrow | hand | the line under it | the same | the same |
| A terminal and the quick terminal | arrow | text | none | none | none |
| A terminal whose program asked for the mouse | arrow | arrow | none | none | none |
| The field of the find bar, of a name and of the panel | arrow | text | none | none | none |
| The rest of the find bar, of the settings, of a box and of the list | arrow | arrow | none | none | none |

## What stays

- What every other press does, and the places and the sizes of all things.
- The colours of the shown row and of the chosen choice in the dark appearance.
- A secondary click shows no colour of its own.
- The pointer over a node tells nothing that is told in no other way.
- The code for Windows holds no unsafe, and no package is added.

## Limits

- A colour that a person set by a line or in a file of their own stays theirs, also where it is faint. A person's own component has no colour for a press until it names one. The hand comes in each case.
- When the shape of Windows cannot be changed in the way that the design names, this unit gives Windows the colours alone: the requirements of the spec `windows` are left out of it, and those of the spec `window` on the shape then name macOS.
- The text that a window shows when the file of the app is missing is drawn without the app. Its button keeps the look and the shape that it has today.

## Capabilities

- `window`: the shape, the colour of a press, what lies over a node, the grounds of what the app draws by itself, and the shape on macOS.
- `windows`: the shape on Windows.
- `design-tokens`: three values, the property for a press, and the least contrast of a background for the pointer.
- `components`: each target has the two backgrounds.
- `lisp`: the property `:pressed-background`, in the app and in a document.
- `catalog`: the tokens of the button.
- `lines`: the printed value of `color-background-shown`.
