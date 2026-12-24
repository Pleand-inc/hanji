# A prompt wrapped under the alternate screen

## Why

A shell that marks its prompt draws it again after a change of the size, so the engine empties the rows from the prompt on when the columns change on the main screen. While a full-screen program has the terminal, the shell does not draw, and the engine wraps the prompt again as every other line.

After such a wrap the engine no longer knew where the prompt begins. It took the first row of the screen for it and counted no row of the prompt in the history. When the program then left the alternate screen and the columns changed again, the first rows of a prompt that begins in the history stayed there, and came back onto the screen when the terminal got more rows. In another case the mark stood a row too early, and the end of the output above the prompt was emptied with it.

The comparison with libghostty-vt found it, with a prompt of 10 letters at 4 columns and 2 rows.

## What Changes

- A wrap under the alternate screen keeps the place where the prompt begins: its row on the screen, or the count of its rows in the history, at the new width.
- The requirement "A marked prompt is cleared before the lines are wrapped" says that the prompt is emptied from the row in which it begins since that wrap, with three scenarios.

## What stays out

- A line above that goes on into the prompt and shares a row with it after the wrap. The row is emptied whole, with the letters of the line above that stand in it, and after one more change of the columns under the alternate screen the mark can stand above the prompt. Remembering the column of the prompt would add a value to the state that is written and read.
- A row of the prompt that the history could not take for want of memory is still counted as one of its rows, by a reading of the code.
- A prompt whose first row is pushed out by rows that are inserted between margins loses its mark while its later rows stay, by a reading of the code.
