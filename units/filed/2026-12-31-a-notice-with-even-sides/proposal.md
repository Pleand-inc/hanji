# A notice with even sides

## Why

The box of a notice has the width that its words are reckoned to need, and the words begin at its left edge. On macOS the reckoning gives a sentence of 46 letters 80 points too many, so that 14 points stand before the words and 94 after them. The box looks as if a word were missing. On Windows the reckoning gives a short sentence too little: `복사하지 못했어요` needs 107.6 points and gets 107, so that its last letter goes and `…` stands in its place.

## What changes

- The words of a notice stand in the middle of its box, with as much room before them as after them.
- A sentence that hanji says is read whole, on macOS and on Windows.
- The box is nearer to the width that the words need.

## What stays

- The place, the colours, the font and the lines of a notice, and the 480 points that its words take at most.

## Limits

- The width is still reckoned and not measured, so that the room beside the words differs by some points from one sentence to the next, and a sentence that is drawn a little narrower than 480 points can go on in a second line.

## Capabilities

- `window`: the words in the box of a notice.
