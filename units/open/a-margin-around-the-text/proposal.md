# A margin at the sides of a terminal

## Why

The text of a terminal begins at the very line that parts it from the list of the agents, and in a window without the list at the edge of the window. The first letter of each row touches that line. A person who reads the output or marks it from its first letter has no space there.

## What changes

- The text of a terminal stands 8 points apart from the left and the right edge of its place: in a tab, in its drawer and in the quick terminal.
- A line `set window-padding-x 0` takes the margin away, and another number makes it narrower or wider. In Scheme the option is `:window-padding-x`.
- A press in the margin counts for the nearest cell, so that a text can be marked from its first letter without aiming.

## What stays

- The top and the bottom of a terminal: its first row begins at the upper edge as before.
- The 20 columns that a terminal keeps in a narrow window.
- A configuration of a person that places the terminals itself goes on working. Its terminals get the margin inside the places that it gives them.

## Limits

- A terminal has up to two columns less than before at the default size of the text.
- A terminal that is made as narrow as hanji allows, 20 columns, has no margin.
- A program that fills its screen with a colour leaves the margin in the background of the terminals.

## Capabilities

- `window`: the margin and what it does to the cells.
- `lisp`, `lines`: the option.
