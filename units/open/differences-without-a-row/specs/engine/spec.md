## MODIFIED Requirements

### Requirement: A program can turn the joining off

The joining into clusters is on in a new terminal, and `CSI ? 2027 l` turns it off until `CSI ? 2027 h`. While it is off, each code point that has a width takes its own cells, and one without a width, U+FE0F and U+FE0E after any code point among them, joins the character before it and leaves the width of that character as it is. A code point that shows nothing and joins nothing, such as U+200B, is dropped while it is off as while it is on: the requirement "The width of a character" says which code points these are. A character that was written while the joining was off changes its width after the joining is on again only by what the code point that joins it does by itself: a mark leaves the width as it is, and U+FE0F after a base for it makes the character 2 cells wide.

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

- **WHEN** a program sends `CSI ? 2027 l` and writes `x`, U+200B, `y`, U+2060 and `z`
- **THEN** `x`, `y` and `z` are in the columns 1, 2 and 3, and each is read back alone

#### Scenario: A soft hyphen while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes `a`, U+00AD and `b`
- **THEN** U+00AD takes column 2, and `b` is in column 3

#### Scenario: A mark while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes `e`, U+0301 and `x`
- **THEN** `e` takes 1 cell and is read back with the mark, and `x` is in column 2

#### Scenario: A program counts code points

- **WHEN** a program sends `CSI ? 2027 l` and writes the farmer of three code points
- **THEN** it takes 4 cells as two characters, and the first is read back with its U+200D
- **AND** after `CSI ? 2027 h` another farmer takes 2

#### Scenario: The other screen while it is off

- **WHEN** a program sends `CSI ? 2027 l` and `CSI ? 1049 h` and writes the farmer of three code points
- **THEN** it takes 4 cells, and so does a farmer that is written on the main screen after `CSI ? 1049 l`

#### Scenario: Hangul letters while it is off

- **WHEN** a program sends `CSI ? 2027 l` and writes `한` as three letters
- **THEN** it takes 2 cells

#### Scenario: A mark behind a character from before the joining was on again

- **WHEN** a program sends `CSI ? 2027 l`, writes U+2764 with U+FE0F, sends `CSI ? 2027 h` and writes U+0301
- **THEN** the heart holds the mark and still takes 1 cell

#### Scenario: A selector behind a character from before the joining was on again

- **WHEN** a program sends `CSI ? 2027 l`, writes U+2764, sends `CSI ? 2027 h` and writes U+FE0F
- **THEN** the heart holds the selector and takes 2 cells

### Requirement: Variation selectors change the width of an emoji

While the joining into clusters is on, U+FE0F after a code point that Unicode lists as a base for it makes the character 2 cells wide, U+FE0E makes it 1 cell wide, and after another code point both are dropped. When a character gets narrower, its second cell becomes empty, and the cursor goes to the cell behind the character, without a pending wrap. A character that gets wider has the look that it was written with in both cells, whatever look is in use when the selector comes.

#### Scenario: A heart in both forms

- **WHEN** a program writes U+2764 with U+FE0F, and U+231A with U+FE0E
- **THEN** the first takes 2 cells and the second 1

#### Scenario: A letter with a selector

- **WHEN** a program writes `x` with U+FE0F, or `x` with U+FE0E
- **THEN** the screen shows `x` in 1 cell, without the selector

#### Scenario: Text after a character that got narrower

- **WHEN** a program writes U+231A, U+FE0E and `x`
- **THEN** the watch is in column 1 and `x` in column 2

#### Scenario: A character at the edge gets narrower

- **GIVEN** a terminal of 10 columns with U+231A in the columns 9 and 10 and a wrap that is pending
- **WHEN** U+FE0E and `x` follow
- **THEN** the watch is in column 9 and `x` in column 10 of the same row

#### Scenario: Nothing is written into the cell that is left

- **WHEN** a program writes U+231A, U+FE0E, `CSI 3 G` and `x`
- **THEN** the watch is in column 1, column 2 is empty, and `x` is in column 3

#### Scenario: The look changes before the selector

- **WHEN** a program writes U+2764, sends `CSI 1 ; 44 m` and writes U+FE0F, once in column 1 and once in the last column
- **THEN** both cells of the heart have the default look each time, in its row the first time and in the next row the second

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
| A code point that shows nothing and joins nothing, such as U+200B, after `CSI ? 2027 l` | is dropped | joins the character before it |

Where a row of the table applies, the comparison brings the reference to what the engine has and goes on, so that a difference behind it that no row allows is still told. Where it cannot bring the reference there, it ends at that place, and the report names the row and the place.

#### Scenario: The recorded programs

- **WHEN** each recording, of Claude Code on the main and on the alternate screen, of Codex CLI, of zsh and of vim, is given to both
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

#### Scenario: A row of the table applies in a stream

- **WHEN** a stream holds U+2764, `CSI 1 m` and U+FE0F, or a bold empty cell alone in its row before a change of the columns, or `CSI ? 2027 l`, `x` and U+200B
- **THEN** the screens are the same to the end of the stream, and the report names the row and the place of each

#### Scenario: A difference of no row behind one of the table

- **WHEN** a stream holds one of these three, and behind it `_` in the set of line drawing while the row of that `_` is taken out of the table
- **THEN** that difference is told

#### Scenario: The reference cannot be brought to the engine

- **GIVEN** a main screen of 9 columns and 2 rows after `CSI 44 m` and `CSI 2 T`
- **WHEN** the terminal gets 2 columns and 6 rows
- **THEN** the comparison ends there without a fault, and the report names the row of the rows of the history and the place

#### Scenario: A character is written over one like itself

- **GIVEN** a row that a change of the columns ended
- **WHEN** a program writes a character over an equal one, in another place than the last one that it wrote, and sends `CSI b`
- **THEN** the screens are the same, as both repeat that character
