# Differences without a row

## Why

The comparison of the engine with libghostty-vt tells a difference as a fault unless a row of the table in the requirement "Recorded programs give the screen of the reference" allows it. Long runs of random streams left three kinds of difference without a row, and in each the engine does what its spec says:

- A character that a later code point makes 2 cells wide after the program changed the look. The engine keeps the look of the character in both cells, as a character has one look. The reference gives the second cell the look in use.
- An empty cell with a look and no background that belongs to no line, such as the cell that a character leaves when a later code point makes it narrower. At a change of the columns the engine lets the look go, as the requirement "A change of the columns wraps the lines again" counts such a cell to no line. The reference can keep it, and with it a row that holds nothing else.
- A code point that shows nothing and joins nothing, such as U+200B, while the joining is off. The engine drops it, as the requirement "The width of a character" says of the code points that Unicode lists as ignorable by default, other than U+00AD and the Hangul fillers. The reference joins it to the character before it.

A fourth difference was a fault of the comparison: after a row was ended, it did not see that a character was written over one like itself, and repeated another character than the engine for `CSI n b`.

## What Changes

- The table gets a row for each of the three kinds, and the comparison follows the engine there and reports the row.
- The requirement "A program can turn the joining off" says that a code point that shows nothing and joins nothing is dropped while the joining is off as while it is on, with a scenario. Its sentence on code points without a width read as if such a code point joined the character before it. Its sentence on a character from before the joining was on again says what the engine does when a selector joins it.
- The requirement "Variation selectors change the width of an emoji" says that a character that gets wider has the look that it was written with in both cells.
- The requirement on the comparison says that the comparison goes on behind a difference of the table, and ends where it cannot bring the reference to what the engine has.
- The comparison sees a character that is written over one like itself.
- The code of the engine does not change. Its tests get the scenarios that the spec had no test for.

## What stays out

- The fault of the engine that the same runs found: a marked prompt that was wrapped again under the alternate screen keeps its first rows in the history at the next change of the columns. It gets a unit of its own.
- Differences that the comparison told before this change and still tells: streams with `CSI 4 h` among the ones that the generators of these three kinds made, U+00AD followed by a mark while the joining is on, and a character in a row that goes on after `CSI n X`. None was judged against the spec.
