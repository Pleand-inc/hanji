# Whole box of an ended program

## Why

When the agent of a tab ends, or a shell fails at its start, a box over the terminal says so and names the key that starts it again. The box is centred on the lowest four rows of the terminal and is higher than they are wherever a row has less than 21 points. Its lower edge then stands under the end of the terminal, which is the end of the window, and is cut off.

## What changes

- The box stands at the end of the terminal, with 8 points between its lower edge and that end, as the buttons at the end of the list have.
- The blank above and below its text is 12 points in place of 24, so the box covers less of what the program left.
- In a terminal that is too low for the box, those two blanks are smaller. The box stays in its terminal: it covers nothing of the agent above a drawer, and two boxes of one tab do not meet.

## What stays

- The width of the box, the blank at the sides of its text, its text and its colours.
- What Enter and the other keys do.
- The text that stands in place of a terminal whose program could not start, and the box of a question. Both are centred in their place.

## Capabilities

- `tabs`: "A tab stays when its agent ends by itself" and "The drawer stays open when its shell fails at the start" give the new place and height. The quick terminal takes them from the second.
