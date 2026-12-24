## MODIFIED Requirements

### Requirement: A program can turn the joining off

The joining into clusters is on in a new terminal, and `CSI ? 2027 l` turns it off until `CSI ? 2027 h`. While it is off, each code point that has a width takes its own cells, and one without a width, U+FE0F and U+FE0E after any code point among them, joins the character before it and leaves the width of that character as it is. A code point that Unicode lists as ignorable by default and that joins nothing, such as U+200B, is dropped while it is off as well. A character that was written while the joining was off keeps that width when a code point without a width joins it after the joining is on again.

#### Scenario: A new terminal

- **WHEN** a program writes the farmer of three code points in a new terminal
- **THEN** it takes 2 cells

#### Scenario: Selectors while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes U+2764 with U+FE0F, and U+231A with U+FE0E
- **THEN** the first takes 1 cell and the second 2, and each is read back with its selector

#### Scenario: A selector after a code point that is no base for it while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes U+1F33E with U+FE0E, and `x` with U+FE0F
- **THEN** the first takes 2 cells and the second 1, and each is read back with its selector

#### Scenario: A space of no width while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes `x`, U+200B and `y`
- **THEN** `x` and `y` are in the columns 1 and 2, and `x` is read back alone

#### Scenario: A program counts code points

- **WHEN** a program sends `CSI ? 2027 l` and writes the farmer of three code points
- **THEN** it takes 4 cells
- **AND** after `CSI ? 2027 h` another farmer takes 2

#### Scenario: Hangul letters while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes `한` as three letters
- **THEN** it takes 2 cells

#### Scenario: A mark behind a character from before the joining was on again

- **WHEN** a program sends `CSI ? 2027 l`, writes U+2764 with U+FE0F, sends `CSI ? 2027 h` and writes U+0301
- **THEN** the heart holds the mark and still takes 1 cell

### Requirement: Recorded programs give the screen of the reference

For recordings of Claude Code on the main and on the alternate screen, of Codex CLI, of zsh and of vim, the engine and the reference have the same screen after every 4,096 bytes and at the end: the code points, the width and the look of each cell, the cursor, the screen in use and the modes that both have. The histories are not compared, and the report says so. The reference is for tests alone: no program of `Hanji.app` is built from it or from the crate that compares with it. These are the only differences that are allowed, and each one that occurs is reported with the place in the recording:

| Where | The engine | The reference |
| --- | --- | --- |
| `CSI K` and `CSI J` while a wrap is pending | erase nothing of the row and keep the wrap | erase the last cell and drop the wrap |
| A string that another sequence cuts off | has no effect | takes effect as far as it came |
| A byte from `80` on inside a control sequence, a `DCS`, or a string of `ESC _`, `ESC ^` or `ESC X` | ends it and is text | can be taken for a control |
| `CSI ? 47 h` after an earlier use, and a switch to the screen in use | begins with an empty screen, and has no effect | shows the earlier content, and can clear the screen or move the cursor |
| The alternate screen after an earlier use | begins with an empty keyboard stack | keeps the earlier entries |
| A row whose continuation was erased or moved away, after a change of the columns | ends its line | can be joined with what stands after it |
| `_` in the set of line drawing | a blank | `_` |
| `CSI 2 J` at a marked prompt | adds nothing to the history | moves the screen into the history |
| A character of more than 16 code points | keeps 16 | keeps 64 |
| `CSI n b` with a number above the columns | writes as many as there are columns | writes n |
| The tab stops after a change of the columns | keeps those that a program set, with a stop at every eighth of the added columns | sets them anew at every eighth column |
| A change of the columns after `CSI ? 7 l` | joins and breaks the lines as with the wrap on | leaves the rows as they are |
| U+2E3B | takes 1 cell, its width in Unicode 18.0 | takes 2 cells |
| `OSC 133 ; D` or `OSC 133 ; A` after a command | sets back what only a running program holds | keeps what the command left |
| The count 0 of `CSI n I`, `Z`, `L`, `M`, `S`, `T`, `P`, `a` and `e` | counts as 1 | does nothing |
| `7F` in text, and `00` or `7F` between the bytes of one character | have no effect | is shown in a cell, and end the character with U+FFFD |
| `CSI n e` past the bottom margin | stops at the margin | goes past it |
| `CSI n Z` while a wrap is pending | drops the wrap | keeps the wrap |
| `CSI ? 1047 l` while a wrap is pending | keeps the wrap | drops the wrap |
| A character that was written in the last column after `CSI ? 7 l`, when the wrap is turned on again | has no wrap pending | has a wrap pending |
| After `CSI 4 h`, a character that takes a second cell by a later code point, or goes to the next row for its width | is inserted there too | writes over what stands there |
| `CSI ? 1000 h`, `1002` or `1003` while another of them is in force, and one of them with `l` | ends the other, and ends the one in force | leaves the other set, and ends its own alone |
| A character whose later code point would take a cell alone | is as wide as its first code point, and 2 cells when it holds one that is wide by itself | takes 2 cells |
| Code points that Unicode 18.0 joins or divides | are joined and divided as Unicode 18.0 does | are joined and divided by rules of its own |
| U+FE0E or U+FE0F after `CSI ? 2027 l`, behind a character whose first code point is no pictograph of Unicode 18.0, such as `x` or `#` | joins the character | is dropped |
| A code point that joins the character before it and has none before it, such as U+0903 | is dropped | can take a cell |
| A code point that joins, with the cursor on the second half of a wide character, or moved into the last column | joins the character that ends left of the cursor, and is dropped when there is none | joins the character under the cursor |
| `CSI n b` after a character of several code points | repeats the whole character | repeats one code point of it |
| `CSI n b` after a character of one code point that joins one like itself, such as U+1112 or U+1F1F0 | writes each repetition as a character of its own | joins the repetitions as text that a program writes |
| `CSI n b` after a change of the character set | repeats the character as it was shown | shows its letter in the set in force |
| A cursor that is restored outside the margins while places count from them | goes to the nearest row between them | goes to its row |
| A marked prompt at a change of the size | is emptied when the columns change on the main screen, wherever the cursor stands, stays when the rows alone change, and is wrapped again while the alternate screen is in use | is emptied at each change of the size when the cursor is not above it, and stays when it is |
| A cursor whose row left the screen at a change of the size | goes to row 1 and keeps its column | goes to row 1, column 1 |
| A cursor on a wide character that a change of the columns puts into the next row | goes with the character | stays on the empty cell at the end of the row before |
| The rows of the history that are on the screen after a change of the size | are as many as keep the last row the last when it held text or the cursor | can be more or fewer, with empty rows below |
| Empty rows below the text and the cursor with a saved cursor in them, when the rows get fewer | go first | stay, and rows leave at the top |
| The empty cell that a wide character left at the end of a row, when a narrower character took its place in the next one, after a change of the columns | stays in the line | is left out of the line |
| The cell with a background that a wide character leaves empty behind the text, after a change of the columns | stays in its line | is not counted to its line |
| `ESC M` in the first row of the screen above the margins while a wrap is pending | keeps the wrap | drops the wrap |
| `CSI n X` that leaves the last cell of a row that goes on | leaves the row going on | ends its line |
| The look of the empty cell before a wide character that goes to the next row at a change of the size | is the whole look of the character | is the default look |
| The look of the empty cell that a wide character left, when its row no longer goes on | stays | is the background of the moment |
| The cursor that was left behind the text of the main screen, after a change of the columns under the alternate screen | is restored at the same cell of its line | is restored at the row and the column of its own saved place |
| A cursor that was saved on the alternate screen and whose row left | goes to row 1, column 1 | goes to row 1 and keeps its column |
| A character that a later code point makes 2 cells wide, after a change of the look | keeps its look in both cells | gets the look in use in its second cell, and in both when it goes to the next row |
| The look without a background of an empty cell that belongs to no line, after a change of the columns | goes, and a row that holds nothing else counts as empty | can stay, and keep a row that holds nothing else |
| A code point that Unicode lists as ignorable by default and that joins nothing, such as U+200B, after `CSI ? 2027 l` | is dropped | joins the character before it |

#### Scenario: The recorded programs

- **WHEN** each recording is given to both
- **THEN** no cell, no cursor, no screen in use and no mode differs apart from the rows of the table, and the report names how many places were compared, how many fell under the table and where in the recording each of these is

#### Scenario: The places of the comparison

- **WHEN** an output of 30,600 bytes is given to both
- **THEN** the screens are compared at 8 places, after each 4,096 bytes and at the end, and the report names that number

#### Scenario: The programs that users get

- **WHEN** what `hanji`, `hanji-app`, `hanji-holder` and `hanji-enclave` of `Hanji.app` are built from is listed
- **THEN** neither libghostty-vt nor `hanji-engine-reference` is in the list of any of them

#### Scenario: The histories differ

- **GIVEN** a recording after which the screens are the same and the histories are not
- **WHEN** it is given to both
- **THEN** the comparison passes, and its report says that the histories were not compared

#### Scenario: A stream of random sequences

- **GIVEN** streams made by a generator of the sequences that this spec names, with changes of the size while the cursor is in the last row
- **WHEN** each stream is given to both
- **THEN** no cell, no cursor and no mode differs apart from the rows of the table
