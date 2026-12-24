# A wrap pending behind a gap

## Why

A wide character that does not fit at the end of a row leaves the last cell empty and goes to the next row. That cell is not a cell of the line while a wide character stands first in the next row, so a wider window joins the two rows without it.

The engine counts that cell to the line after one sequence of acts: the cursor comes to stand behind the cell with a pending wrap, and the program writes a wide character, which the wrap brings to the first place of the next row. At the next change of the columns the line holds an empty cell that no program wrote, and every character behind it stands one cell further.

A cursor comes to stand there in two ways: `ESC 8` restores one that was saved with a pending wrap in that place, and `CSI ? 47 l` brings the cursor of the other screen with its pending wrap.

The comparison with libghostty-vt found it: the reference joins the rows without the cell.

## What Changes

- The row keeps what it knows of that cell when a pending wrap behind it brings a wide character to the next row. A narrower character that the wrap brings there makes the cell one of the line, as it does today.
- The requirement "A change of the columns wraps the lines again" says so in a sentence of its own, with a scenario.

## What stays out

- The look of that cell when the wide character that the wrap brings has another look than the one that left the cell empty. The cell keeps the look that it has until the columns change.
- A change of the columns while the wrap is still pending behind that cell. The cursor then stands on the second cell of the wide character, in the engine and in the reference alike, and the next character is written there.
- A read of the history gives its last row a soft end without what the row knows of that cell. No reader outside the engine asks a row for it.
