# A menu of the terminal

## Why

A press of the right button over a terminal shows nothing, unless the program in it asks for the mouse. A row of the agent list answers the same press with a menu. A person who looks for copying, pasting or finding with the mouse finds them in the menu bar of macOS alone, and on Windows only behind the menu of the title bar.

## What changes

- A press of the right button over a terminal opens a menu at the pointer: `복사` while text of that terminal is selected, `붙여넣기`, and `찾기`.
- Each item does what the item of the same name in the menu `편집` does, for the terminal under the pointer.

## What stays

- A program that asks for the mouse gets the press and no menu opens. With Shift held at the press the menu opens there too, as Shift selects there.
- The press changes no selection.
- The left button with Control held selects, as before.
- The menus of the rows of the agent list, and what a configuration gives a node for a secondary click.

## Limits

- The three items are fixed. A configuration can neither add an item nor take one out.
- A person whose mouse has one button finds the items in the menu `편집`, as before.

## Capabilities

- `window`: the menu of a terminal.
