# engine

## Purpose

The engine turns the bytes that a program writes into a screen, a history and a few reports. The holder has one engine for each terminal. It gives the engine bytes and sizes, and takes from it the rows that a viewer needs, the replies for the program, and what the program reported. This spec says what each stream of bytes gives, which sequences count and which are ignored, what each limit does, and what is measured against the reference, libghostty-vt 1.1.0.

How a terminal is started, how a viewer is served and which process holds the engine is in the spec `holder`. How a status becomes the status of a tab is in the spec `tabs`. Drawing, and turning keys, the mouse and a paste into bytes, is in the spec `window`.

Words of this spec:

- `ESC`, `BEL`, `CAN` and `SUB` are the bytes `1B`, `07`, `18` and `1A`. `CSI` is `ESC [`, `OSC` is `ESC ]`, `DCS` is `ESC P`, and `ST` is `ESC \`. Spaces inside a sequence are for the reader and are not sent.
- The main screen is the one that a terminal starts with, and the alternate screen the one that full-screen programs switch to.
- A line is text up to a line end of the program. A row is what fits into the columns, so a line takes one row or more. A row ends softly when its line goes on in the next row, and hard otherwise.
- A row that the caller gets says for each character its code points, the 1 or 2 cells that it takes, its look and its link, and whether the row ends softly.
- The history holds the lines that left the main screen at its top.
- A shell can mark its prompt with `OSC 133 ; A`, the start of a command with `OSC 133 ; C` and its end with `OSC 133 ; D`. It may send none of them, and each requirement on these marks says what holds without them.
- The caller is the program that uses the engine. A name in code type, such as `size-refused`, is a result that the engine gives to its caller.

## Requirements

### Requirement: The engine reaches nothing but its caller

The engine takes bytes and gives back values. It opens no file and no connection, looks up no name, reads no clock, writes no message and starts no thread. What it has for the program, it hands to its caller as bytes.

#### Scenario: A program sends a query, a directory and a link

- **WHEN** a program sends `CSI c`, `OSC 7 ; file://example.com/tmp ST` and a link to `https://example.com`
- **THEN** the caller gets the reply to the first as bytes, and the process of the engine made no call to the network, to a file or to a clock, wrote no message and started no thread

### Requirement: Every stream of bytes is taken

For every stream of bytes, at every size that the engine accepts, each call returns, and after it these hold:

- the cursor is on the screen;
- each character of two cells has both of its cells in one row;
- each row has as many cells as the terminal has columns;
- each limit of this spec is kept.

#### Scenario: Bytes without a meaning

- **WHEN** the inputs of the fuzz corpus of the reference, and streams of random bytes, are given to terminals of 2 columns and 1 row, of 80 by 24 and of 1,000 by 500
- **THEN** each call returns, and the four conditions hold after each

#### Scenario: The size changes between two parts of a stream

- **WHEN** a stream is given in parts, with a change of the size between them, also in the middle of a sequence
- **THEN** each call returns, and the four conditions hold after each

### Requirement: The place where a stream is cut does not matter

The same bytes give the same screen, history, replies and reports, however they are divided into calls. The limit of the replies that wait, the one bell and the last copied text hold for what came between two reads of the caller, so a caller that reads between two calls can get more of these than one that reads after the last.

#### Scenario: One byte at a time

- **WHEN** a recording of a program is given at once to one engine and one byte at a time to another
- **THEN** both have the same screen, history, cursor, modes, replies and reports

#### Scenario: A character is cut

- **WHEN** one call ends after the first two of the three bytes of `한`, and another between U+1F9D1 and the U+200D and U+1F33E that join it
- **THEN** the screen shows `한` and the farmer, each as one character of 2 cells

#### Scenario: The caller takes the replies in between

- **WHEN** a program sends `CSI c` 100,000 times to one engine in one call, and to another in two calls between which the caller takes the replies
- **THEN** the caller gets at most 65,536 bytes of replies from the first and at most 65,536 after each call from the second, and both have the same screen

### Requirement: Bytes that are not UTF-8 become one mark each

Text is UTF-8. Each longest part of a faulty character, as Unicode defines it, is shown as one U+FFFD, and reading goes on with the byte after it.

#### Scenario: A byte that begins nothing

- **WHEN** a program writes `a`, the byte `FF` and `b`
- **THEN** the screen shows `a`, U+FFFD and `b`

#### Scenario: A sequence begins inside a character

- **WHEN** a program writes the first two bytes of `한` and then `CSI 1 m b`
- **THEN** the screen shows U+FFFD and a bold `b`

#### Scenario: A byte that is not allowed after the first one

- **WHEN** a program writes the bytes `E0 80 80`, `ED A0 80` and `F4 90 80 80`, each group in a row of its own
- **THEN** the rows hold 3, 3 and 4 times U+FFFD

### Requirement: Controls of eight bits are not honoured

The bytes `80` to `9F` never begin or end a sequence, neither as they are nor as the characters U+0080 to U+009F in UTF-8. As they are they are faulty UTF-8, and as characters they show nothing.

#### Scenario: The byte 9B in text

- **WHEN** a program writes the byte `9B` and then `31m`
- **THEN** the screen shows U+FFFD and `31m`, and no color is set

#### Scenario: The character U+009B

- **WHEN** a program writes U+009B in UTF-8 and then `31m`
- **THEN** the screen shows `31m`, and no color is set

#### Scenario: The byte 9C inside a title

- **WHEN** a program sends `OSC 2 ; 한 ST`, and the last of the three bytes of `한` is `9C`
- **THEN** the title is `한`, and the screen shows nothing

#### Scenario: Other controls of eight bits in text

- **WHEN** a program writes each of the bytes `84`, `85`, `88`, `8D`, `90` and `9D`, and then each of the characters U+0085, U+0090 and U+009D in UTF-8, with an `x` after each
- **THEN** all stands in one row, with U+FFFD and `x` for each byte and `x` alone for each character, and no tab stop was set

#### Scenario: A string is not ended by them

- **GIVEN** a terminal with the title `one`
- **WHEN** a program sends `OSC 2 ; a`, the byte `9C` and `b ST`, and then `OSC 2 ; a`, the character U+009C in UTF-8 and `b ST`
- **THEN** the title is `one` after the first and `ab` after the second, and the screen shows nothing

### Requirement: Controls inside a control sequence are carried out at once

A control byte below `20`, other than `ESC`, `CAN` and `SUB`, that arrives between `ESC` and the end of a control sequence takes effect at once, and the sequence goes on.

#### Scenario: A line feed inside a cursor movement

- **GIVEN** a cursor in row 1, column 1
- **WHEN** a program sends `CSI 2`, a line feed and `C`
- **THEN** the cursor is in row 2, column 3

#### Scenario: A carriage return inside a cursor movement

- **GIVEN** a cursor in row 1, column 5
- **WHEN** a program sends `CSI 2`, a carriage return and `C`
- **THEN** the cursor is in row 1, column 3

#### Scenario: A control right after `ESC`

- **GIVEN** a cursor in row 1, column 1
- **WHEN** a program sends `ESC`, a line feed and `[ 2 C`
- **THEN** the cursor is in row 2, column 3

### Requirement: `NUL` and `7F` are dropped

The bytes `00` and `7F` have no effect wherever they arrive, also between the bytes of one character.

#### Scenario: In text and inside sequences

- **WHEN** a program sends `a`, `00`, `b`, `7F`, `CSI 3`, `00`, `1`, `7F`, `m` and `c`, and then `OSC 2 ; t`, `00`, `7F`, `u ST`
- **THEN** the screen shows `ab` and a red `c`, and the title is `tu`

#### Scenario: After `ESC`, in a DCS and inside a character

- **WHEN** a program sends `ESC`, `7F` and `[ 31 m`, then `DCS $ q`, `00` and `m ST`, and then the three bytes of `한` with `00` after the first and `7F` after the second
- **THEN** the caller gets the reply to `DCS $ q m ST`, and the screen shows a red `한`

#### Scenario: While a wrap is pending

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, `00`, `7F` and `x`
- **THEN** `x` is in row 2, column 1

### Requirement: A sequence that is cut off has no effect

`CAN` and `SUB` end each sequence that is open, and `ESC` ends it and begins another. `CAN` and `SUB` themselves show nothing, also when no sequence is open. Outside a string, a byte from `80` on ends it too and is read as text. What was open then has no effect. This holds for strings too: an OSC takes effect only when `BEL` or `ST` ends it, and a DCS only when `ST` ends it.

#### Scenario: A color is cut off

- **WHEN** a program sends `CSI 31`, `CAN` and `m`
- **THEN** the screen shows `m` in the default color

#### Scenario: A title is cut off by another sequence

- **GIVEN** a terminal with the title `one`
- **WHEN** a program sends `OSC 2 ; two`, then `CSI 1 m` and `x`
- **THEN** the title is `one`, and the screen shows a bold `x`

#### Scenario: A title ends with BEL

- **WHEN** a program sends `OSC 2 ; two BEL`
- **THEN** the title is `two`, and no bell is reported

#### Scenario: BEL inside a DCS

- **WHEN** a program sends `DCS $ q m`, `BEL`, `CAN` and `x`
- **THEN** there is no reply and no bell, and the screen shows `x`

#### Scenario: Text begins inside a control sequence

- **WHEN** a program writes `CSI 3` and then `한`
- **THEN** the sequence has no effect, and the screen shows `한`

#### Scenario: `CAN` and `SUB` end each kind

- **GIVEN** a terminal with the title `one`
- **WHEN** each of `CSI 31`, `OSC 2 ; two` and `DCS $ q m` is sent to such a terminal, with `CAN` or `SUB` and then `m` after it
- **THEN** the screen shows `m` alone in the default color each time, the title is `one`, and there is no reply

#### Scenario: `SUB` in text

- **WHEN** a program sends `a`, `SUB`, `b`, `CAN` and `c`
- **THEN** the screen shows `abc`

#### Scenario: `ESC` inside a control sequence and a DCS

- **WHEN** a program sends `CSI 3`, `CSI 1 m`, `DCS $ q m`, `CSI 4 m` and `x`
- **THEN** the screen shows `x` alone, bold and underlined and with no other look, and there is no reply

### Requirement: A sequence that the engine does not know leaves no trace

A sequence that this spec does not name is read to its end and changes nothing: no cell, no mode, no reply. A control byte below `20` that this spec does not name changes nothing and shows nothing either. A control sequence is known by its last byte together with its private mark and its intermediate bytes, so that a known last byte with another mark is not taken for the known one.

#### Scenario: A known last byte with another mark or an intermediate byte

- **WHEN** a program sends `CSI > 4 ; 2 m`, `CSI ? 4 m`, `CSI 4 $ m` and `x`
- **THEN** `x` has neither an underline nor another change of its look

#### Scenario: Strings of other terminals

- **WHEN** a program sends `OSC 9 ; 4 ; 0 ; ST`, `OSC 1337 ; x=y BEL`, a picture as `ESC _ G … ST`, `ESC ^ … ST`, `ESC X … ST` and `DCS q … ST`
- **THEN** the screen, the cursor and the modes are as before, and there is no reply

#### Scenario: Other sequences without a meaning

- **GIVEN** a screen with `ab` and the cursor behind it
- **WHEN** a program sends `CSI 5 z`, `ESC Z`, `ESC # 8`, `CSI ? 9999 h` and `x`
- **THEN** the screen shows `abx` and nothing else, the modes are as before, and there is no reply

#### Scenario: Controls without a meaning in text

- **WHEN** a program sends `a`, each of the bytes `01` to `06`, `10` to `17`, `19` and `1C` to `1F`, and `b`
- **THEN** the screen shows `ab`, and there is no reply

### Requirement: One sequence can change several modes

A sequence that sets or takes away modes does so for each mode that it lists, in the order of the list. A number that this spec does not name is skipped alone.

#### Scenario: The mouse is set in one sequence

- **WHEN** a program sends `CSI ? 1000 ; 9999 ; 1006 h`
- **THEN** a read gives a mouse that reports presses in the SGR form
- **AND** after `CSI ? 1000 ; 1006 l` it gives neither

### Requirement: The parameters of a control sequence have limits

A control sequence takes at most 24 parameters, those after a colon counted, and at most 2 intermediate bytes. One with more has no effect, and neither has one with more parameters than its row in this spec names, nor one other than `CSI … m` that holds a colon. An empty parameter at the end is not counted, and `CSI u` without a colon restores the cursor whatever its parameters are. A parameter above 65,535 counts as 65,535.

#### Scenario: The largest number

- **WHEN** a program sends `CSI 99999999999999999999 C` at 80 columns
- **THEN** the cursor is in column 80

#### Scenario: One parameter or one intermediate byte too many

- **WHEN** a program sends `CSI 1 ; 1 ; … ; 31 m` with 25 parameters, the same with a colon for some of the semicolons, `CSI 4 $ $ $ m` and `x`
- **THEN** `x` has the default look

#### Scenario: As many parameters as there may be

- **WHEN** a program sends `CSI 0 ; 0 ; … ; 31 m` with 24 parameters and `x`
- **THEN** `x` is red

#### Scenario: More parameters than the sequence takes

- **GIVEN** the row `abcd` with the cursor in column 3
- **WHEN** a program sends `CSI 1 ; 2 ; 3 H`, `CSI 1 ; 2 C` and `CSI 1 ; 2 K`
- **THEN** the row is `abcd` and the cursor is in column 3

#### Scenario: An empty parameter at the end

- **GIVEN** a cursor in row 1, column 1
- **WHEN** `CSI 2 ; C`, `CSI 2 ; 3 ; H` and `CSI 2 ; ; C` are each sent to such a terminal
- **THEN** the cursor is in row 1, column 3 after the first, in row 2, column 3 after the second, and in row 1, column 1 after the third

#### Scenario: A number just above the limit

- **WHEN** a program sends `CSI ? 65534 $ p`, `CSI ? 65537 $ p` and, from column 1 of 80, `CSI 65537 C`
- **THEN** the replies are `CSI ? 65534 ; 0 $ y` and `CSI ? 65535 ; 0 $ y`, and the cursor is in column 80

#### Scenario: A colon in a sequence that sets no look

- **GIVEN** a terminal of 24 rows whose cursor was saved in row 3, column 4 and is in row 1, column 1
- **WHEN** a program sends `CSI 5:6 H`, `CSI 2:3 r` and `CSI 1:2 u`
- **THEN** the cursor is in row 1, column 1, and the margins are 1 and 24

#### Scenario: The cursor is restored with parameters

- **GIVEN** a cursor that was saved in row 3, column 4 and is in row 1, column 1
- **WHEN** a program sends `CSI 5 u` or `CSI 1 ; 2 ; 3 u`
- **THEN** the cursor is in row 3, column 4

### Requirement: A parameter that is left out is the default of its sequence

An empty parameter is the default of its sequence, and for the sequences that count or name a place, 0 is so too.

#### Scenario: Zero and nothing

- **GIVEN** a cursor in column 1
- **WHEN** a program sends `CSI 0 C` and then `CSI C`
- **THEN** the cursor is in column 3
- **AND** after `CSI 0 ; 0 H` it is in row 1, column 1

#### Scenario: An empty parameter beside a given one

- **GIVEN** a bold look and a cursor in row 3, column 3
- **WHEN** a program sends `CSI ; 5 H`, `CSI ; 31 m` and `x`
- **THEN** `x` is in row 1, column 5, and is red and not bold

#### Scenario: A default that is not 1

- **GIVEN** a full screen of letters with the cursor in row 3, column 3
- **WHEN** a program sends `CSI J`
- **THEN** the screen is empty from the cursor to its end, and the cells before the cursor hold their letters

### Requirement: The strings of a program have limits

A string that passes its limit is dropped as a whole, and what follows its end is read as usual. The engine keeps no more bytes of an open sequence than the limit of its kind.

| String | Limit |
| --- | --- |
| OSC 52, the clipboard | 1,400,000 bytes from `OSC` to its end, and 1,000,000 bytes for the text that its data give |
| Every other OSC | 4,096 bytes from `OSC` to its end |
| DCS | 4,096 bytes from `DCS` to its end |
| `ESC _`, `ESC ^` and `ESC X` | 0 bytes: they are only read to their end |

#### Scenario: A title of one megabyte

- **GIVEN** a terminal with the title `one`
- **WHEN** a program sends an `OSC 2` of 1,000,000 bytes, its end and `x`
- **THEN** the title is `one`, and the screen shows `x`

#### Scenario: A string that does not end

- **WHEN** a program sends `OSC 2 ;` and then 100,000,000 letters without an end
- **THEN** the engine holds at most 4,096 of these bytes, and a following `CAN` and `x` show `x`

#### Scenario: Each kind at its limit

- **WHEN** a program sends a clipboard with a text of 1,000,000 bytes, and a title and a `DCS $ q` of 4,096 bytes each, and then a clipboard with a text of 1,000,001 bytes, and a title and a `DCS $ q` of 4,097 bytes each
- **THEN** the first three take effect, and the other three have none

#### Scenario: What follows a dropped clipboard or DCS

- **WHEN** a program sends an `OSC 52` of 1,400,001 bytes that ends with `BEL`, or a `DCS $ q` of 4,097 bytes that ends with `ST`, and then `x`
- **THEN** nothing is copied, no reply waits, and the screen shows `x`

#### Scenario: Another OSC and another DCS at their limits

- **WHEN** a program sends an `OSC 8` with a link and an `OSC 7501` with a status, of 4,096 bytes each, then one of each of 4,097 bytes, then a `DCS` that the engine does not know of 4,097 bytes with its end, and then `x`
- **THEN** the first two take effect, the next two have none, and the screen shows `x`

#### Scenario: A string that is only read to its end

- **WHEN** a program sends `ESC _`, `ESC ^` or `ESC X`, and then 100,000,000 letters, `ST` and `x`
- **THEN** the engine holds none of the letters at any time, and the screen shows `x`

#### Scenario: A clipboard and a DCS that do not end

- **WHEN** a program sends `OSC 52 ; c ;` or `DCS $ q`, and then 100,000,000 letters without an end
- **THEN** the engine holds at most 1,400,000 of these bytes for the first and at most 4,096 for the second, and a following `CAN` and `x` show `x`

### Requirement: A character is repeated

`CSI n b` repeats the character that was written last, or that a code point joined last, at most as often as the terminal has columns. Each repetition is the character as it was shown, with all its code points, and has the look of the moment and the link that is open then.

#### Scenario: A line is drawn

- **WHEN** a program writes `-` and sends `CSI 9 b`
- **THEN** the screen shows `-` 10 times

#### Scenario: A character is repeated without measure

- **WHEN** a program writes `-` and sends `CSI 65535 b` at 80 columns
- **THEN** `-` was written 81 times in all

#### Scenario: A character of several code points is repeated

- **WHEN** a program writes `e` with U+0301 and sends `CSI 2 b`
- **THEN** the screen shows `e` with U+0301 3 times

#### Scenario: A mark joined an earlier character

- **WHEN** a program writes `ab`, a backspace and U+0301, and sends `CSI b`
- **THEN** the row is `a` with U+0301 2 times

#### Scenario: The character set changed

- **WHEN** a program sends `ESC ( 0`, `q`, `ESC ( B` and `CSI 2 b`
- **THEN** the screen shows `───`

#### Scenario: The look changed

- **WHEN** a program writes `-` and sends `CSI 31 m` and `CSI 2 b`
- **THEN** the screen shows `---`, of which the first has the default look and the other two are red

#### Scenario: A link began

- **WHEN** a program writes `a`, begins a link and sends `CSI 2 b`
- **THEN** the screen shows `aaa`, of which the first has no link and the other two have that link

### Requirement: A number in a sequence does not multiply the work

The work for one sequence is bounded by the size of the screen and not by its numbers. A scroll, an insertion and a deletion count at most the rows of the region or the cells of the row, and add at most as many rows to the history.

#### Scenario: A scroll without measure

- **GIVEN** a main screen of 24 rows, each with text
- **WHEN** a program sends `CSI 2147483647 S`
- **THEN** the screen is empty, and the history has 24 rows more

#### Scenario: An insertion and a deletion without measure

- **GIVEN** a main screen of 24 full rows with the cursor in row 1, column 1
- **WHEN** `CSI 2147483647 L`, `CSI 2147483647 M`, `CSI 2147483647 @` and `CSI 2147483647 P` are each sent to such a terminal
- **THEN** the first two leave the screen empty, the last two leave row 1 empty and the others full, and the history is as before

#### Scenario: The work is counted

- **GIVEN** a screen of 24 rows and 80 columns
- **WHEN** each sequence that scrolls, inserts, deletes, erases or repeats is sent to such a terminal with the count 80 and with the count 65,535
- **THEN** the engine writes as many cells for the second as for the first

### Requirement: A terminal has 2 to 1,000 columns and 1 to 500 rows

A terminal is made with a size in this range, and changes to one. Another size is refused with `size-refused`, and an existing terminal keeps its size and its screen.

#### Scenario: The smallest size

- **GIVEN** a terminal of 2 columns and 1 row
- **WHEN** a program writes `가나`
- **THEN** the screen shows `나`, and the history holds a row with `가`

#### Scenario: One column

- **GIVEN** a terminal of 80 columns
- **WHEN** the caller asks for 1 column
- **THEN** it gets `size-refused`, and the terminal has 80 columns and the same screen

#### Scenario: A new terminal that is too large

- **WHEN** the caller asks for a new terminal of 1,001 columns or of 501 rows
- **THEN** it gets `size-refused` and no terminal

#### Scenario: The largest size

- **WHEN** the caller asks for a new terminal of 1,000 columns and 500 rows
- **THEN** it gets a terminal of that size

#### Scenario: A change inside the range

- **GIVEN** a terminal of 80 by 24
- **WHEN** the caller asks for 1,000 columns and 500 rows, and then for 2 columns and 1 row
- **THEN** the terminal has the size that was asked for each time

#### Scenario: Other sizes outside the range

- **GIVEN** a terminal of 80 by 24 with text
- **WHEN** the caller asks for a change to 1,001 columns, to 501 rows or to 0 rows, and for a new terminal of 1 column or of 0 rows
- **THEN** it gets `size-refused` each time, and the terminal has 80 by 24 and the same screen

### Requirement: The cursor moves by these sequences

The engine honours these movements. A movement past an edge stops at the edge. A movement of the last row of the table moves the rows by one there instead, and the row that this leaves free is empty. What margins change of this is in the requirements on margins.

| Movement | Sequences |
| --- | --- |
| By a count | `CSI n A` up, `CSI n B` and `CSI n e` down, `CSI n C` and `CSI n a` right, `CSI n D` left |
| To column 1 of a row by a count | `CSI n E` down, `CSI n F` up |
| To a place | `CSI row ; column H` and `f`, `CSI column G` and `` CSI column ` ``, `CSI row d` |
| By a control | backspace one left, carriage return to column 1 |
| With a scroll at the edge | line feed, `0B`, `0C` and `ESC D` one down, `ESC E` one down and to column 1, `ESC M` one up |

#### Scenario: Each movement inside the screen

- **GIVEN** a cursor in row 10, column 10 of an empty screen of 80 by 24
- **WHEN** each sequence of the table is sent to such a terminal with the count 2 or the place 5
- **THEN** the cursor is where the table says

#### Scenario: A place outside the screen

- **WHEN** a program sends `CSI 999 ; 999 H` at 80 by 24
- **THEN** the cursor is in row 24, column 80

#### Scenario: A line feed in the last row

- **GIVEN** a cursor in the last row
- **WHEN** a program sends a line feed
- **THEN** the rows move up by one, the last row is empty, and the cursor keeps its column

#### Scenario: A step up in the first row

- **GIVEN** a cursor in row 1
- **WHEN** a program sends `ESC M`
- **THEN** the rows move down by one, the first row is empty, and the cursor is where it was

#### Scenario: A count past each edge

- **GIVEN** a cursor in row 2, column 2 of a full screen of 80 by 24
- **WHEN** `CSI 99 A`, `CSI 99 B`, `CSI 99 C`, `CSI 99 D`, `CSI 99 E`, `CSI 99 F` and two backspaces are each sent to such a terminal
- **THEN** the cursor is in row 1, column 2, in row 24, column 2, in row 2, column 80, in row 2, column 1, in row 24, column 1, in row 1, column 1, and in row 2, column 1, and no row has moved

#### Scenario: The other steps down in the last row

- **GIVEN** a cursor in the last row, column 5
- **WHEN** `0B`, `0C`, `ESC D` and `ESC E` are each sent to such a terminal
- **THEN** the rows move up by one each time, the last row is empty, and the cursor is in column 1 after `ESC E` and in column 5 after the others

### Requirement: A tab moves the cursor to a stop

A tab and `CSI n I` move the cursor to a later tab stop, and `CSI n Z` to an earlier one. Without a stop in the direction of the movement, the cursor goes to the edge.

#### Scenario: A tab

- **WHEN** a program writes `ab`, a tab and `c`
- **THEN** `c` is in column 9

#### Scenario: Several stops at once and back

- **GIVEN** a new terminal
- **WHEN** a program sends `CSI 2 I`, `CSI Z` and `CSI 2 Z`
- **THEN** the cursor is in column 17, then in column 9, then in column 1

#### Scenario: No stop is left to the right

- **GIVEN** a new terminal of 80 columns with the cursor in column 75
- **WHEN** a tab and `CSI 3 I` are each sent to such a terminal
- **THEN** the cursor is in column 80 after each

### Requirement: Tab stops stand at every eighth column

A new terminal has a tab stop at the columns 9, 17, 25 and so on, also in the columns that a change of the size adds. `ESC H` sets a stop at the cursor, `CSI g` takes the one at the cursor away and `CSI 3 g` all.

#### Scenario: A stop of the program

- **WHEN** a program sends `CSI 3 g`, sets a stop in column 5, returns to column 1 and sends two tabs at 80 columns
- **THEN** the cursor is in column 5 after the first and in column 80 after the second

#### Scenario: One stop is taken away

- **GIVEN** a new terminal with the cursor in column 9
- **WHEN** a program sends `CSI g`, returns to column 1 and sends a tab
- **THEN** the cursor is in column 17

#### Scenario: The terminal gets wider

- **WHEN** a terminal of 80 columns gets 120, and a program sends a tab from column 81
- **THEN** the cursor is in column 89

### Requirement: The cursor is saved and restored

`ESC 7`, `CSI s` and `CSI ? 1048 h` save the place of the cursor, the pending wrap, the look, the character sets and whether places count from the margins. `ESC 8`, `CSI u` and `CSI ? 1048 l` restore them. Each screen has one saved cursor, which stays saved until the next one or a reset. Restored without a saved one, the cursor goes to row 1, column 1 of the screen with the default look, the character set is ASCII again, and places count from row 1 of the screen. One that was saved in row 1, column 1 with the default look is a saved one too. After a change of the size, the saved cursor of the main screen is at the same character or the same cell of its line. One with a pending wrap goes behind its character, or behind its cell when that is empty, and keeps the wrap when it is in the last column again. One behind the text of a row that ends hard counts its column from the first free cell after what stands before that row in its line, or from column 1 when nothing does, also when a wide character that begins the row does not fit there. It goes to the cell that it counts to, or to the last column of the row of that free cell, with its pending wrap, when the row has fewer cells left. While the alternate screen is in use after `CSI ? 1049 h`, the one that this sequence saved stays at its cell of the line instead. One in a marked prompt that is emptied stays in its row of the prompt and in its column, behind its cell when a wrap was pending, or in the last column when there are fewer. When its row left the screen, the saved cursor of the main and of the alternate screen is restored to row 1, column 1.

#### Scenario: What was saved comes back

- **GIVEN** the margins 2 and 20 from which places count, the set of line drawing, the color red, and the cursor in row 3 of the screen, column 4
- **WHEN** a program saves the cursor with one of the three sequences, takes the color away, sends `ESC ( B` and `CSI ? 6 l`, moves, and restores with the sequence that belongs to the first
- **THEN** a following `q` is a red `─` in row 3, column 4, and places count from the margins again

#### Scenario: A pending wrap comes back

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, sends `ESC 7`, moves, and sends `ESC 8` and `x`
- **THEN** `x` is in row 2, column 1

#### Scenario: Each screen has its own

- **GIVEN** a main screen whose cursor was saved in row 3, column 4
- **WHEN** a program sends `CSI ? 47 h`, saves the cursor in row 10, column 10, and sends `CSI ? 47 l` and `ESC 8`
- **THEN** the cursor is in row 3, column 4

#### Scenario: Nothing was saved

- **WHEN** a program sends `CSI 1 ; 31 m`, a movement, `ESC 8` and `x` in a new terminal
- **THEN** `x` is in row 1, column 1 and has the default look

#### Scenario: Nothing was saved and places count from a margin

- **WHEN** a program sends `CSI 2 ; 4 r`, `ESC ( 0`, `CSI ? 6 h`, `ESC 8` and `q`, and then `CSI H`, in a new terminal
- **THEN** row 1 is `q`, and the cursor is in row 1, column 1

#### Scenario: It is restored twice

- **GIVEN** a cursor that was saved in row 3, column 4
- **WHEN** a program sends `ESC 8`, a movement and `ESC 8`
- **THEN** the cursor is in row 3, column 4 after each `ESC 8`

#### Scenario: It is saved a second time

- **GIVEN** a cursor that was saved in row 3, column 4
- **WHEN** a program saves it again in row 5, column 6 of the same screen, moves, and sends `ESC 8`
- **THEN** the cursor is in row 5, column 6

#### Scenario: A reset comes after it was saved

- **GIVEN** a cursor that was saved in row 3, column 4
- **WHEN** a program sends `ESC c` or `CSI ! p`, then a movement and `ESC 8`
- **THEN** the cursor is in row 1, column 1

#### Scenario: It was saved in the first place

- **GIVEN** a terminal of 2 columns and 2 rows in which a program wrote `abcdefg` and saved the cursor on the `e` in row 1, column 1, with the default look
- **WHEN** the terminal gets 8 columns and 3 rows, and the program sends `ESC 8`
- **THEN** the cursor is in row 1, column 5, on the `e`

#### Scenario: Its line is wrapped again

- **GIVEN** a terminal of 10 columns with `abcdefghij` in row 1, or with `a` in column 1 and `b` in column 10, in which the cursor was saved in column 8
- **WHEN** the terminal gets 5 columns and the program sends `ESC 8`
- **THEN** the cursor is in row 2, column 3 each time, on the `h` or on the empty cell of the line on which it was saved

#### Scenario: Its line is wrapped again after it was saved with a pending wrap

- **GIVEN** a terminal of 10 columns in which a program wrote `abcdefghij` and saved the cursor
- **WHEN** the terminal gets 5 columns, or 20, and the program sends `ESC 8`
- **THEN** the cursor is on the `j` in row 2, column 5 with a pending wrap at 5 columns, and behind it in row 1, column 11 without one at 20

#### Scenario: The saved place is no longer there

- **GIVEN** a cursor that was saved in column 100
- **WHEN** the terminal gets 80 columns and the program sends `ESC 8`
- **THEN** the cursor is in column 80

#### Scenario: The saved row left the screen

- **GIVEN** a main and an alternate screen of 5 columns and 3 rows, in each of which a program wrote `one`, saved the cursor, and wrote `two` and `end` in the rows below
- **WHEN** each gets 2 rows and the program sends `ESC 8`
- **THEN** the cursor is in row 1, column 1 of each

#### Scenario: It was saved with a pending wrap and its character was erased

- **GIVEN** a terminal of 2 columns in which a program wrote `xx`, saved the cursor, erased the row and wrote `한` from column 2 on
- **WHEN** the terminal gets 3 columns and the program sends `ESC 8`
- **THEN** the cursor is in row 1, column 3, behind the empty cell on which it was saved

#### Scenario: It was saved behind the text of its row

- **GIVEN** a terminal of 10 columns with `ab` in row 1, in which the cursor was saved in column 8 of that row
- **WHEN** the terminal gets 9 columns, or 5, and the program sends `ESC 8`
- **THEN** the cursor is in row 1, in column 8 at 9 columns and in column 5 at 5

#### Scenario: It was saved behind a text that begins further right

- **GIVEN** a terminal of 3 columns in which a program wrote `abcdef`, saved the cursor and sent `CSI X`, so that row 2 is `de`
- **WHEN** the terminal gets 4 columns, where the text of row 2 begins in row 1, column 4, and the program sends `ESC 8`
- **THEN** the cursor is in row 1, column 4, and a wrap is pending

#### Scenario: It was saved behind a text whose wide character does not fit where its row goes on

- **GIVEN** a terminal of 3 columns and 3 rows in which a program wrote two empty lines and `x한`, saved the cursor with its pending wrap and wrote `xx한`, so that the rows are `x한`, `xx` and `한`
- **WHEN** the terminal gets 6 columns, where column 6 of row 2 is free and `한` begins row 3, and the program sends `ESC 8`
- **THEN** the cursor is in row 2, column 6, and a wrap is pending

#### Scenario: It was saved behind a text that goes on in a row with enough cells

- **GIVEN** a terminal of 3 columns in which a program wrote `abcdef`, saved the cursor in row 2, column 3 without a pending wrap and sent `CSI X`, so that row 2 is `de`
- **WHEN** the terminal gets 8 columns, where the text of row 2 begins in row 1, column 4, and the program sends `ESC 8`
- **THEN** the cursor is in row 1, column 6

#### Scenario: It was saved behind the text by the switch to the alternate screen

- **GIVEN** a terminal of 3 columns and 3 rows whose row 1 is `abc` and goes on into row 2, which is `de`, and a program that sent `CSI ? 1049 h` with the cursor in row 2, column 3, once without a pending wrap and once with one
- **WHEN** the terminal gets 4 columns, or 2, and the program sends `CSI ? 1049 l`
- **THEN** the cursor is on the sixth cell of the line at 4 columns, in row 2, column 2, or behind it in column 3 when a wrap was pending, and on that cell in row 3, column 2 at 2 columns, where the wrap is pending again when it was

#### Scenario: It was saved with a pending wrap in a marked prompt

- **GIVEN** a marked prompt of 5 letters at 5 columns, behind which the cursor was saved
- **WHEN** the terminal gets 7 columns and the program sends `ESC 8`
- **THEN** the prompt is empty, and the cursor is in column 6 of its row

#### Scenario: It was saved without a pending wrap in a marked prompt

- **GIVEN** a terminal of 10 columns with a line of output in row 1 and a marked prompt of 14 letters in the rows 2 and 3, behind which the cursor was saved in row 3, column 5
- **WHEN** the terminal gets 8 columns, or 4, and the program sends `ESC 8`
- **THEN** the prompt is empty, and the cursor is in row 3, in column 5 at 8 columns and in column 4 at 4

### Requirement: Erasing

`CSI n J` erases from the cursor to the end of the screen, for 1 from the start of the screen to the cursor, and for 2 the whole screen. `CSI n K` does so for the row of the cursor. `CSI n X` erases a count of cells from the cursor on, at most to the end of the row. None of them moves the cursor or adds to the history.

#### Scenario: Each part

- **GIVEN** a full screen of letters with the cursor in its middle
- **WHEN** each of the seven forms is sent to such a terminal
- **THEN** the cells that the requirement names are empty, all others hold their letters, and the cursor is where it was

#### Scenario: The whole screen is erased

- **GIVEN** a main screen of 24 rows with text and an empty history
- **WHEN** a program sends `CSI 2 J`
- **THEN** the screen is empty, and so is the history

#### Scenario: The whole screen is erased from one of its ends

- **GIVEN** a main screen of 24 rows with text and an empty history
- **WHEN** `CSI J` with the cursor in row 1, column 1, and `CSI 1 J` with the cursor in the last cell are each sent to such a terminal
- **THEN** the screen is empty after each, and so is the history

#### Scenario: More cells than the row has

- **GIVEN** a full screen of letters at 80 columns with the cursor in row 2, column 71
- **WHEN** a program sends `CSI 100 X`
- **THEN** the columns 71 to 80 of row 2 are empty, and all other cells hold their letters

### Requirement: Emptied cells take the background of the moment

A cell that an erasure, a scroll, an insertion or a deletion leaves empty has the background color that is set at that moment, and no other part of the look. The cell that a character leaves empty when it goes to the next row for its width, or when it gets narrower, has the whole look of that character.

#### Scenario: Cells are emptied with a background

- **GIVEN** a full screen of letters, a blue background and an underline
- **WHEN** `CSI K`, `CSI S`, `CSI L` and `CSI P` are each sent to such a terminal
- **THEN** the cells that each leaves empty are blue and have no underline

#### Scenario: A character leaves a cell empty

- **GIVEN** a terminal of 10 columns, a blue background and an underline
- **WHEN** a program writes 9 letters and `한`, or writes U+231A, takes the look away with `CSI m` and writes U+FE0E
- **THEN** the cell that is left empty, in column 10 for the first and in column 2 for the second, is blue and has an underline

### Requirement: Margins bound the scrolling

`CSI top ; bottom r` sets the first and the last row of the region that scrolls and moves the cursor to its first place. A margin that is left out is the first or the last row of the screen, and a bottom below the screen is the last row. The top has to be above the bottom, or the sequence has no effect.

A movement that scrolls at the edge does so at a margin when it begins between the margins. Outside of them it stops at the edge of the screen and moves no row.

#### Scenario: Margins are set

- **GIVEN** a cursor in row 12, column 7
- **WHEN** a program sends `CSI 5 ; 10 r`
- **THEN** the cursor is in row 1, column 1

#### Scenario: A line feed at the bottom margin

- **GIVEN** 24 rows with their numbers as text, and the margins 5 and 10
- **WHEN** a program sends a line feed in row 10
- **THEN** the rows 5 to 9 show 6 to 10, row 10 is empty, and all others are as before

#### Scenario: The margins are the wrong way round

- **GIVEN** the margins 5 and 10
- **WHEN** a program sends `CSI 10 ; 5 r` or `CSI 5 ; 5 r`
- **THEN** the margins and the cursor are as before

#### Scenario: A step up at the top margin

- **GIVEN** 24 rows with their numbers as text, the margins 5 and 10 and the cursor in row 5
- **WHEN** a program sends `ESC M`
- **THEN** row 5 is empty, the rows 6 to 10 show 5 to 9, and all others are as before

#### Scenario: The margins are taken away

- **GIVEN** a terminal of 24 rows with the margins 5 and 10
- **WHEN** a program sends `CSI r`, and then `CSI 5 ; 99 r`
- **THEN** the margins are 1 and 24 after the first, with the cursor in row 1, column 1, and 5 and 24 after the second

#### Scenario: A line feed below the region

- **GIVEN** 24 rows with their numbers as text, the margins 2 and 19 and the cursor in row 24
- **WHEN** a program sends a line feed, and then `CSI 1 ; 1 H` and `ESC M`
- **THEN** no row has moved, and the cursor was in row 24 after the first and is in row 1 after the last

### Requirement: A movement by a count stops at a margin

A movement up by a count that begins at the top margin or below it goes no further than that margin, and one down that begins at the bottom margin or above it no further than that one.

#### Scenario: The cursor is between the margins

- **GIVEN** the margins 5 and 10 and the cursor in row 8
- **WHEN** `CSI 99 A`, `CSI 99 F`, `CSI 99 B` and `CSI 99 E` are each sent to such a terminal
- **THEN** the cursor is in row 5 after the first two and in row 10 after the last two

#### Scenario: The cursor is outside the margins

- **GIVEN** a terminal of 24 rows with the margins 5 and 10
- **WHEN** a program sends `CSI 99 A` from row 3 and from row 12, and `CSI 99 B` from row 3 and from row 12
- **THEN** the cursor is in row 1, in row 5, in row 10 and in row 24

### Requirement: A change of the size takes the margins away

When the size changes, the region that scrolls is the whole screen again.

#### Scenario: The drawer opens under a program with margins

- **GIVEN** a terminal of 40 rows with the margins 1 and 35
- **WHEN** the terminal gets 28 rows, and then 60
- **THEN** the margins are 1 and 28, and then 1 and 60

### Requirement: Places can count from the margins

While `CSI ? 6 h` is set, places count from the top margin and the cursor stays between the margins. Setting this mode and taking it away each move the cursor to the first place.

#### Scenario: Places count from the margin

- **GIVEN** the margins 5 and 10
- **WHEN** a program sends `CSI ? 6 h` and `CSI 1 ; 1 H`
- **THEN** the cursor is in row 5, column 1, and `CSI 6 n` is answered with row 1, column 1

#### Scenario: A place below the bottom margin

- **GIVEN** the margins 5 and 10
- **WHEN** a program sends `CSI ? 6 h` and `CSI 99 ; 1 H`
- **THEN** the cursor is in row 10, column 1

#### Scenario: Other movements past a margin

- **GIVEN** the margins 5 and 10 from which places count
- **WHEN** a program sends `CSI 99 B`, `CSI 99 A` and `CSI 99 d`
- **THEN** the cursor is in row 10, then in row 5, then in row 10

#### Scenario: The mode moves the cursor

- **GIVEN** the margins 5 and 10 and the cursor in row 7, column 3
- **WHEN** a program sends `CSI ? 6 h`, moves the cursor to another place, and sends `CSI ? 6 l`
- **THEN** the cursor is in row 5, column 1 after the first, and in row 1, column 1 after the last

### Requirement: Rows are inserted and deleted

`CSI n L` inserts empty rows at the cursor and `CSI n M` deletes rows from it, both between the margins and only with the cursor between them, and both move the cursor to column 1. Rows that pass a margin are gone.

#### Scenario: Rows are inserted between margins

- **GIVEN** 24 rows with their numbers as text, the margins 5 and 10 and the cursor in row 6, column 2
- **WHEN** a program sends `CSI 2 L`
- **THEN** the rows 5 to 10 show 5, nothing, nothing, 6, 7 and 8, all others are as before, and the cursor is in row 6, column 1

#### Scenario: Rows are deleted between margins

- **GIVEN** 24 rows with their numbers as text, the margins 5 and 10 and the cursor in row 6, column 2
- **WHEN** a program sends `CSI 2 M`
- **THEN** the rows 5 to 10 show 5, 8, 9, 10, nothing and nothing, all others are as before, and the cursor is in row 6, column 1

#### Scenario: The cursor is outside the margins

- **GIVEN** the margins 5 and 10 and the cursor in row 12
- **WHEN** a program sends `CSI 2 M` or `CSI 2 L`
- **THEN** nothing changes

#### Scenario: Rows are deleted at the top of the screen

- **GIVEN** a main screen of 24 rows with text, the cursor in row 1 and an empty history
- **WHEN** a program sends `CSI 2 M`
- **THEN** the first two rows are gone from the screen, and the history is empty

### Requirement: The region is scrolled by a count

`CSI n S` moves the rows between the margins up and `CSI n T` down. Rows that pass a margin are gone, apart from those that the history takes. The cursor stays where it is.

#### Scenario: The region is moved up

- **GIVEN** 24 rows with their numbers as text, and the margins 5 and 10
- **WHEN** a program sends `CSI 2 S`
- **THEN** the rows 5 to 10 show 7, 8, 9, 10, nothing and nothing, and all others are as before

#### Scenario: The region is moved down

- **GIVEN** 24 rows with their numbers as text, and the margins 5 and 10
- **WHEN** a program sends `CSI 2 T`
- **THEN** the rows 5 to 10 show nothing, nothing, 5, 6, 7 and 8, and all others are as before

#### Scenario: The cursor stays

- **GIVEN** the margins 5 and 10 and the cursor in row 8, column 4
- **WHEN** a program sends `CSI 2 S` or `CSI 2 T`
- **THEN** the cursor is in row 8, column 4

#### Scenario: What the history takes

- **GIVEN** a main screen of 24 rows with text and an empty history
- **WHEN** `CSI 2 S` with the margins 5 and 10, `CSI 2 T`, and `CSI 2 S` with the margins 1 and 10 are each sent to such a terminal
- **THEN** the history is empty after the first two and holds 2 rows after the last

### Requirement: Cells are inserted and deleted

`CSI n @` inserts empty cells at the cursor, and `CSI n P` deletes cells from it. Cells that pass the edge of the row are gone. The cursor stays where it is.

#### Scenario: Cells are inserted

- **GIVEN** a terminal of 10 columns and a row `abcdefghij` with the cursor in column 2
- **WHEN** a program sends `CSI 2 @`
- **THEN** the row is `a`, two empty cells and `bcdefgh`

#### Scenario: Cells are deleted

- **GIVEN** a row `abcdef` with the cursor in column 2
- **WHEN** a program sends `CSI 2 P`
- **THEN** the row is `adef`

#### Scenario: Text follows

- **GIVEN** a row `abcdef` with the cursor in column 2
- **WHEN** a program sends `CSI 2 @` or `CSI 2 P`, and then writes `x`
- **THEN** `x` is in column 2

### Requirement: A mode inserts each character

While `CSI 4 h` is set, each character is inserted at the cursor. Cells that pass the edge of the row are gone.

#### Scenario: A character is inserted

- **GIVEN** a row `abc` with the cursor in column 2
- **WHEN** a program sends `CSI 4 h` and writes `X`
- **THEN** the row is `aXbc`

#### Scenario: A character is inserted into a full row

- **GIVEN** a terminal of 10 columns and a row `abcdefghij` with the cursor in column 2
- **WHEN** a program sends `CSI 4 h` and writes `X`
- **THEN** the row is `aXbcdefghi`, and the next row is as before

#### Scenario: The mode ends

- **GIVEN** a row `abc` with the cursor in column 2
- **WHEN** a program sends `CSI 4 h` and `CSI 4 l` and writes `X`
- **THEN** the row is `aXc`

### Requirement: Half of a wide character is never left

When one of the two cells of a wide character is written over, erased, cut off or moved apart from the other, the other cell becomes empty.

#### Scenario: A letter over the second half

- **GIVEN** a row `가b`
- **WHEN** a program writes `x` in column 2
- **THEN** column 1 is empty, column 2 is `x` and column 3 is `b`

#### Scenario: A wide character is pushed over the edge

- **GIVEN** a row of 10 columns with `가` in the columns 9 and 10
- **WHEN** a program inserts one cell in column 1
- **THEN** column 10 is empty

#### Scenario: One half is erased or moved away

- **GIVEN** a row `가b` with the cursor in column 2
- **WHEN** `CSI X` and `CSI @` are each sent to such a terminal
- **THEN** the columns 1 and 2 are empty after each, and `b` is in column 3 after the first and in column 4 after the second

#### Scenario: A letter over the first half

- **GIVEN** a row `가b`
- **WHEN** a program writes `x` in column 1
- **THEN** column 1 is `x`, column 2 is empty and column 3 is `b`

#### Scenario: The first half is erased or deleted

- **GIVEN** a row `가b` with the cursor in column 1
- **WHEN** `CSI X` and `CSI P` are each sent to such a terminal
- **THEN** no part of `가` is left, and `b` is in column 3 after the first and in column 2 after the second

#### Scenario: The screen gets narrower

- **GIVEN** an alternate screen of 10 columns with `가` in the columns 9 and 10
- **WHEN** the terminal gets 9 columns
- **THEN** column 9 is empty

### Requirement: Colors and looks

`CSI … m` sets the look of the characters that follow.

| Look | Values |
| --- | --- |
| Default | 0 or nothing |
| Bold, faint, italic, blinking, reversed, hidden, struck out, overlined | 1, 2, 3, 5 and 6, 7, 8, 9, 53 |
| Underline | 4 and `4:1` straight, `4:2` and 21 double, `4:3` curly, `4:4` dotted, `4:5` dashed |
| End of a look | 22 for bold and faint, 23, 24 and `4:0`, 25, 27, 28, 29, 55 |
| The 16 colors | 30 to 37 and 90 to 97 for the text, 40 to 47 and 100 to 107 for the background |
| One of 256 colors | `38:5:n` and `38;5;n`, with 48 for the background and 58 for the underline |
| A color of red, green and blue | `38:2::r:g:b`, `38:2:r:g:b` and `38;2;r;g;b`, with 48 and 58 as before |
| Default color | 39 for the text, 49 for the background, 59 for the underline |

#### Scenario: Each look

- **WHEN** each value of the table is sent before a letter in a new terminal
- **THEN** the letter has the look of the table and no other

#### Scenario: Each end of a look

- **GIVEN** a terminal in which every look, a color of the text, of the background and of the underline are set
- **WHEN** each value that ends a look or sets a default color, and 0, is sent before a letter in such a terminal
- **THEN** the letter lacks what the table names for the value and has all the rest, and after 0 it has the default look

#### Scenario: Three ways to write one color

- **WHEN** a program sends `CSI 38:2::255:128:0 m`, `CSI 38:2:255:128:0 m` or `CSI 38;2;255;128;0 m` before a letter
- **THEN** the letter has the color red 255, green 128 and blue 0 each time

### Requirement: A faulty part of a look is skipped alone

A value that the table of the looks does not have, and a color with a part above 255 or without all its parts, is skipped. The other values of the same sequence take effect. A value of 38, 48 or 58 with semicolons takes the parts of its color with it.

#### Scenario: An unknown value between two known ones

- **WHEN** a program sends `CSI 1 ; 77 ; 31 m` and `x`
- **THEN** `x` is bold and red

#### Scenario: A color without its last part

- **WHEN** a program sends `CSI 1 ; 38 ; 2 ; 10 ; 20 m` and `x`
- **THEN** `x` is bold and has the default color

#### Scenario: A color with a part above 255

- **WHEN** a program sends `CSI 1 ; 38 ; 2 ; 300 ; 4 ; 4 m` and `x`
- **THEN** `x` is bold, has the default color and has no underline

#### Scenario: A colon without a value

- **WHEN** a program sends `CSI 58:4: m` and `x`
- **THEN** `x` has the default look

#### Scenario: Faulty colors of the background, the underline and the 256

- **WHEN** a program sends `CSI 1 ; 48 ; 2 ; 300 ; 4 ; 4 ; 58 ; 2 ; 300 ; 4 ; 4 ; 38 ; 5 ; 256 m` and `x`
- **THEN** `x` is bold, has the default colors and has no underline

### Requirement: A terminal has at most 65,535 looks at once

The looks that the screens and the history use are counted together, each different one once. When a further one is needed, the looks that nothing uses any more make room first, and then the oldest lines of the history go until one is free. When the screens alone use all of them, the text is written with the default look.

#### Scenario: Looks that nothing uses any more

- **GIVEN** a history of 100 lines
- **WHEN** a program writes the same row 100,000 times, each time in another color
- **THEN** the row has the last color, and the history is as before

#### Scenario: More colors than looks, one after the other

- **WHEN** a program writes 20,000 lines of 20 letters, and every letter has another color
- **THEN** each letter on the screen has its own color, and the history begins at a later line than its limits alone would give

#### Scenario: More colors than looks at once

- **GIVEN** a terminal of 1,000 columns and 100 rows
- **WHEN** a program gives each of its 100,000 cells another color
- **THEN** each cell has its letter, at least the first 65,534 have their own color, and those written after the looks were used up have the default look

#### Scenario: One look in many cells

- **GIVEN** a terminal of 1,000 columns and 100 rows
- **WHEN** a program writes 99,999 red letters and a green one
- **THEN** each letter has its color

#### Scenario: Colors on both screens

- **GIVEN** a main screen of 1,000 columns and 100 rows with 40,000 letters, each in another color
- **WHEN** a program enters the alternate screen and writes 40,000 letters there, each in a further color
- **THEN** the letters of the main screen keep their colors, and at least 25,534 and at most 25,535 of those on the alternate screen have their own

### Requirement: Links

`OSC 8 ; parameters ; address ST` gives the cells that are written after it a link, and `OSC 8 ; ; ST` ends it. Cells with the same address and the same `id` have one link. A link without an `id` reaches from its beginning to its end, and the next one is another link, also with the same address. An address has at most 2,083 bytes and an `id` at most 250, and a link that passes one of them is not begun, so that its text has none. Neither is one whose address is not UTF-8, or whose address or `id` holds one of the characters U+0080 to U+009F. `7F` and a control byte below `20` that does not end the sequence are left out of the address and of the `id`. A look that is set or taken away does not end a link, and neither does a switch of the screen, a soft reset or the end of a command.

#### Scenario: Two parts of one link

- **WHEN** a program writes `ab` and, in another row, `cd`, each with the `id` 1 and the address `https://example.com`
- **THEN** the four cells have the same link with that address

#### Scenario: One address twice without an id

- **WHEN** a program writes `ab` and, in another row, `cd`, each as a link of its own to `https://example.com` without an `id`
- **THEN** `ab` and `cd` have that address and are two links

#### Scenario: An address or an id that is too long

- **WHEN** a program begins a link with an address of 2,084 bytes, or one with an `id` of 251 bytes, and writes `ab`
- **THEN** the screen shows `ab` without a link

#### Scenario: The look changes inside a link

- **WHEN** a program begins a link, writes `a`, sends `CSI 1 m`, writes `b`, sends `CSI m`, writes `c`, ends the link and writes `d`
- **THEN** `a`, `b` and `c` have the link, and `d` has none

#### Scenario: An address that is not text

- **WHEN** a program sends `OSC 8 ; ; https://`, the byte `FF` and `ST`, and writes `ab`
- **THEN** the screen shows `ab` without a link

#### Scenario: A control character in an address or an id

- **WHEN** a program begins a link to `https://a`, U+0085 in UTF-8 and `b`, or one to `https://a` with an `id` of `1` and U+0085, and writes `ab`
- **THEN** the screen shows `ab` without a link

#### Scenario: A control byte in an address and an id

- **WHEN** a program sends `OSC 8 ; id=1`, the byte `01`, `2 ; https://a`, a line feed, the byte `7F` and `b ST`, writes `x`, ends the link, and writes `y` as a link to `https://ab` with the `id` 12
- **THEN** `x` and `y` have the same link with the address `https://ab`, and stand in one row

#### Scenario: Something else changes inside a link

- **WHEN** a program begins a link, sends `CSI ? 47 h`, `CSI ! p`, or `OSC 133 ; C ST` and `OSC 133 ; D ST`, and writes `a`
- **THEN** `a` has the link each time

### Requirement: The links of a terminal have a limit

A terminal keeps the 4,096 links that began last, with at most 1,048,576 bytes of addresses and `id` values together. A link that is used again by its `id` keeps the age of its beginning. A link that is older loses its address, and its text stays.

#### Scenario: Ten thousand links

- **WHEN** a program writes 10,000 rows with another link each
- **THEN** the last 4,096 have their address, and the ones before them have their text and no link

#### Scenario: Links with long addresses

- **WHEN** a program writes 1,000 rows with another link each, whose addresses have 2,083 bytes and which have no `id`
- **THEN** the last 503 have their address, and the ones before them have their text and no link

#### Scenario: Links with long ids

- **WHEN** a program writes 1,000 rows with another link each, whose addresses have 1,000 bytes and whose `id` values have 250
- **THEN** the last 838 have their address, and the ones before them have their text and no link

#### Scenario: The oldest link is used again

- **GIVEN** a terminal in which a program wrote `a` with the `id` 1 and the address `https://example.com`, and then 4,095 letters with another link each
- **WHEN** it writes `b` with the same `id` and the same address, and then `c` with a further link
- **THEN** `a` and `b` have no link, and the 4,095 letters and `c` have theirs

### Requirement: Line drawing characters

`ESC ( 0` and `ESC ) 0` make the first and the second character set the one of line drawing, and with another letter in place of `0` the set is ASCII. The control `0F` chooses the first and `0E` the second. In the set of line drawing the letters `_` to `~` are shown as the characters of the VT100 for them.

#### Scenario: A box

- **WHEN** a program sends `ESC ( 0`, `lqk`, `ESC ( B` and `l`
- **THEN** the screen shows `┌─┐l`

#### Scenario: The second set

- **WHEN** a program sends `ESC ) 0`, `0E`, `q`, `0F` and `q`
- **THEN** the screen shows `─q`

#### Scenario: Each character of the set

- **WHEN** a program sends `ESC ( 0` and the 32 letters from `_` to `~`
- **THEN** the screen shows a blank and `◆▒␉␌␍␊°±␤␋┘┐┌└┼⎺⎻─⎼⎽├┤┴┬│≤≥π≠£·`

#### Scenario: Another letter ends the set

- **WHEN** a program sends `ESC ( 0`, `ESC ( A` and `q`, and then `ESC ) 0`, `ESC ) B`, `0E` and `q`
- **THEN** the screen shows `qq`

### Requirement: The alternate screen begins empty and saves nothing

`CSI ? 1049 h`, `CSI ? 1047 h` and `CSI ? 47 h` switch to the alternate screen, which is empty each time, without the background color that is set, and `l` in place of `h` switches back to the main screen as it was left, or as a change of the size in between made it. `1049` also saves the cursor before it and restores it after it. At every other switch, the one by `CSI ? 1049 h` among them, the cursor stays in its row and its column. Rows that leave the alternate screen are gone. A switch to the screen that is in use has no effect.

#### Scenario: A full-screen program comes and goes

- **GIVEN** a main screen with text and the cursor in row 5
- **WHEN** a program sends `CSI ? 1049 h`, writes 100 rows and sends `CSI ? 1049 l`
- **THEN** the main screen, its cursor and the history are as before

#### Scenario: It is entered a second time

- **WHEN** a program writes in the alternate screen, leaves it and enters it again with `CSI ? 1049 h`, `CSI ? 1047 h` or `CSI ? 47 h`
- **THEN** it is empty each time

#### Scenario: The older sequences

- **GIVEN** a main screen with text
- **WHEN** a program enters the alternate screen with `CSI ? 1047 h` or `CSI ? 47 h`, writes 100 rows and leaves it with `l` in place of `h`
- **THEN** the alternate screen was empty at its beginning, and the text of the main screen and the history are as before

#### Scenario: A background is set at the switch

- **WHEN** a program sends `CSI 44 m` and then `CSI ? 1049 h`, `CSI ? 1047 h` or `CSI ? 47 h`
- **THEN** each cell of the alternate screen is empty and has the default look

#### Scenario: The columns change before the older sequences switch back

- **GIVEN** a main screen of 100 columns with a line of 120 letters, and a program that then sent `CSI ? 1047 h` or `CSI ? 47 h`
- **WHEN** the terminal gets 50 columns and the program sends the same with `l`
- **THEN** the line takes 3 rows with all its letters

#### Scenario: The screen is in use already

- **GIVEN** an alternate screen with text
- **WHEN** a program sends `CSI ? 1049 h`, `CSI ? 1047 h` or `CSI ? 47 h`
- **THEN** the text and the cursor are as before

#### Scenario: The main screen is in use already

- **GIVEN** a main screen with text and the cursor in row 5, column 3, on which no cursor was saved
- **WHEN** a program sends `CSI ? 1049 l`, `CSI ? 1047 l` or `CSI ? 47 l`
- **THEN** the text and the cursor are as before

#### Scenario: The place of the cursor with the older sequences

- **GIVEN** a main screen with the cursor in row 5, column 3
- **WHEN** a program sends `CSI ? 47 h` or `CSI ? 1047 h`, moves the cursor to row 10, column 7, and sends the same with `l`
- **THEN** the cursor was in row 5, column 3 of the alternate screen at its beginning, and is in row 10, column 7 of the main screen at the end

#### Scenario: The place of the cursor after `CSI ? 1049 h`

- **GIVEN** a main screen with the cursor in row 5, column 3
- **WHEN** a program sends `CSI ? 1049 h`
- **THEN** the cursor is in row 5, column 3 of the alternate screen

### Requirement: A switch of the screen leaves the settings of the terminal

The saved cursor and the keyboard stack belong to one screen each. The margins, the look, the character sets, the tab stops and the modes belong to the terminal, so a switch of the screen changes none of them, apart from what the cursor that `CSI ? 1049 l` restores brings with it.

#### Scenario: A program changes settings on the alternate screen

- **WHEN** a program enters the alternate screen with `CSI ? 47 h`, sends `CSI 5 ; 10 r`, `CSI 31 m`, `ESC ( 0`, `CSI ? 6 h` and `CSI ? 7 l`, and leaves it with `CSI ? 47 l`
- **THEN** each of these settings is in force on the main screen

#### Scenario: The cursor is restored on the way back

- **GIVEN** a main screen on which the default look and the set ASCII are in force and places count from row 1
- **WHEN** a program enters the alternate screen with `CSI ? 1049 h`, sends the same five, and leaves it with `CSI ? 1049 l`
- **THEN** the margins are 5 and 10 and the wrapping is off, and the look, the character set and the counting of places are as before

### Requirement: The full reset

`ESC c` makes the terminal as a new one of the same size, with an empty history, without a title, a directory, links or status records. What the caller set, such as the colors, stays, and so does what waits for the caller: replies, a bell and a copied text.

#### Scenario: A used terminal is reset

- **GIVEN** a terminal with text, a history, a title, a status and the alternate screen
- **WHEN** a program sends `ESC c`
- **THEN** a caller that reads it finds what a new terminal of that size has, and its sequence number is higher than before

#### Scenario: Every setting was changed

- **GIVEN** a terminal in which a program changed each mode that this spec names, the look, the margins, the tab stops and the character sets, saved a cursor and put keyboard flags on the stack on each of the two screens, reported a directory and wrote a link
- **WHEN** a program sends `ESC c`
- **THEN** each of these is as in a new terminal, on both screens, and there is no directory and no link

#### Scenario: What belongs to the caller

- **GIVEN** a terminal for which the caller set the colors
- **WHEN** a program sends `CSI c`, `BEL`, `OSC 52 ; c ; YQ== ST`, `ESC c` and `OSC 11 ; ? ST` in one call
- **THEN** the caller gets the replies to both queries, one bell and the text `a`

### Requirement: The soft reset

`CSI ! p` leaves the text and the history and sets back the look, the margins, the character sets, the saved cursor of the screen in use, the shape of the cursor and its blinking, `modifyOtherKeys`, and the modes 4, 6, 7, 25, 1 and 66 to those of a new terminal. The place of the cursor, the title, the directory, the tab stops, the keyboard stacks and every other mode stay.

#### Scenario: A program left its settings behind

- **GIVEN** a terminal with text, a history and the status `working`, in which a program changed each thing that the sequence sets back
- **WHEN** a program sends `CSI ! p`
- **THEN** the text, the history and the status are as before, and each of these things is as in a new terminal

#### Scenario: What the sequence does not set back

- **GIVEN** a cursor in row 20, column 5, the keyboard flags 1, the mouse to all motion in the SGR form, the report of focus, the marking of a paste, a wheel that sends no keys after `CSI ? 1007 l`, no joining after `CSI ? 2027 l`, and a picture that `CSI ? 2026 h` holds
- **WHEN** a program sends `CSI ! p`
- **THEN** each of these is as before

#### Scenario: A title, a directory and tab stops

- **GIVEN** the title `one`, the directory `/tmp`, and a tab stop in column 5 as the only one
- **WHEN** a program sends `CSI ! p`, a carriage return and a tab
- **THEN** the title is `one`, the directory is `/tmp`, and the cursor is in column 5

#### Scenario: A cursor is saved on each screen

- **GIVEN** a cursor that was saved in row 3, column 4 of the main screen, and one in row 10, column 10 of the alternate screen, which is in use
- **WHEN** a program sends `CSI ! p` and `ESC 8`, and then `CSI ? 47 l` and `ESC 8`
- **THEN** the cursor is in row 1, column 1 after the first `ESC 8`, and in row 3, column 4 after the second

### Requirement: The width of a character

Width is counted by Unicode 18.0. A character that Unicode lists as wide or fullwidth, or that is shown as an emoji by default, takes 2 cells. One that joins the character before it takes none. One that would join a character and has none to join is dropped, the vowels and the final consonants of Hangul (`Hangul_Syllable_Type` V and T) among them. Every other takes 1, those of ambiguous width among them, apart from the ones that show nothing: a code point that Unicode lists as ignorable by default (`Default_Ignorable_Code_Point`) and that joins nothing is dropped, other than U+00AD and the Hangul fillers U+115F, U+3164 and U+FFA0, which are blanks as wide as Unicode lists them.

#### Scenario: One of each kind

- **WHEN** a program writes `a`, `한`, `ㄱ`, `Ａ`, `😀`, `─`, `α`, and `e` with U+0301, each in a row of its own
- **THEN** they take 1, 2, 2, 2, 2, 1, 1 and 1 cells

#### Scenario: The published tables

- **WHEN** each code point that takes cells is written alone, and its width is compared with the files of Unicode 18.0 for the East Asian width and for emoji
- **THEN** the ones that take 2 cells are those that the files list as wide, as fullwidth or as shown as an emoji by default

#### Scenario: A space of no width

- **WHEN** a program writes `a`, U+200B, `b`, U+00AD and `c`
- **THEN** `a` and `b` are in the columns 1 and 2, U+00AD takes column 3, and `c` is in column 4

#### Scenario: Hangul fillers

- **WHEN** a program writes U+3164 and `a`, U+FFA0 and `b`, and U+115F with U+1161 and `c`, each in a row of its own
- **THEN** `a` is in column 3, `b` in column 2 and `c` in column 3, and each filler is read back

#### Scenario: A vowel and a final consonant that join nothing

- **WHEN** a program writes `a`, the final consonant U+11AB and `b` in row 1, and the vowel U+1161 at the start of row 2
- **THEN** row 1 is `ab`, row 2 is empty, and the cursor is in row 2, column 1

### Requirement: Characters that a reader sees as one share a place

Code points that Unicode 18.0 joins into one grapheme cluster are one character on the screen. A cluster is as wide as its first code point, and 2 cells when it holds another code point that is wide by itself.

#### Scenario: An emoji of several code points

- **WHEN** a program writes a farmer (U+1F9D1, U+200D, U+1F33E), a waving hand with a skin tone (U+1F44B, U+1F3FD) and the flag of Korea (U+1F1F0, U+1F1F7)
- **THEN** each takes 2 cells and is read back with all its code points

#### Scenario: The published cases

- **WHEN** each line of the test file for grapheme clusters that Unicode publishes for 18.0 is written, without the lines that hold a control character, and without those that begin with a code point that is dropped or hold one behind a character that it does not join
- **THEN** the characters on the screen are divided where the file divides them

#### Scenario: A narrow character is joined by a wide one

- **WHEN** a program writes U+2764, which takes 1 cell, with U+200D and U+1F525
- **THEN** they are one character of 2 cells

#### Scenario: Narrow code points alone

- **WHEN** a program writes `n` with U+0303, and `a` with U+0308 and U+0301
- **THEN** each of the two is one character of 1 cell

### Requirement: A Hangul syllable takes two cells in both of its forms

A syllable that is written as one code point and the same syllable written as its letters each take 2 cells, as one character. The code points are kept as they were written.

#### Scenario: A file name of macOS

- **WHEN** a program writes `한글` as six letters of U+1100 to U+11FF
- **THEN** it takes 4 cells, as two characters of three code points each

#### Scenario: Old Korean letters

- **WHEN** a program writes a leading letter followed by U+D7B0 and U+D7CB
- **THEN** the three take 2 cells as one character

#### Scenario: One syllable in both forms

- **WHEN** a program writes `한` as U+D55C, and in another row as U+1112, U+1161 and U+11AB
- **THEN** each is one character of 2 cells, and each is read back with the code points with which it was written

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

### Requirement: A character that grows at the edge moves as a whole

When a code point makes the character in the last column 2 cells wide, the character moves to the start of the next row, and the row that it left ends softly. With `CSI ? 7 l` it stays as it was, and the code point is dropped.

#### Scenario: A heart in the last column

- **GIVEN** a terminal of 10 columns with U+2764 in column 10
- **WHEN** U+FE0F follows
- **THEN** column 10 is empty, the heart is in the columns 1 and 2 of the next row, and the row that it left ends softly

#### Scenario: Wrapping is off

- **GIVEN** the same terminal after `CSI ? 7 l`
- **WHEN** U+FE0F follows U+2764 in column 10
- **THEN** the heart stays in column 10 with 1 cell, and is read back as U+2764 alone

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

### Requirement: A character holds at most 16 code points

Further code points that would join it are dropped.

#### Scenario: A letter under a thousand marks

- **WHEN** a program writes `a`, 1,000 times U+0301 and `b`
- **THEN** the screen shows an `a` with 15 marks and `b` in column 2

### Requirement: A mark without a character before it is dropped

A code point that joins the character before it, and has none before it in its row, is dropped. The character before it is the one that ends in the cell left of the cursor, or, when the cursor stayed in the last column after a character was written there, that character. An empty cell there is none.

#### Scenario: A mark at the start

- **WHEN** a program writes U+0301 in column 1 of an empty row
- **THEN** the row is empty

#### Scenario: A mark behind an empty cell

- **GIVEN** a row with `a` in column 1, and an empty row
- **WHEN** a program moves the cursor to column 5 of each and writes U+0301
- **THEN** the first row holds `a` without a mark, and the second is empty

#### Scenario: A mark on a character in the last column

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters and U+0301, once with a pending wrap and once after `CSI ? 7 l`
- **THEN** the tenth letter has the mark each time

### Requirement: The wrap waits for the next character

A character in the last column leaves the cursor there with a wrap that is pending, and the next character goes to the next row, whose predecessor then ends softly. The wrap is dropped by each movement of the cursor, by setting margins, by `CSI ? 7 l`, and by each erasure, insertion and deletion except an erasure from the cursor on by `CSI K` or `CSI J`. `CSI X` erases the character in the last column and drops the wrap. A look, a query, another mode and an OSC that does not move the cursor leave it pending. So do a tab and `CSI n I` in the last column, and `ESC M` in the first row of the region or of the screen, which lead nowhere for the cursor.

#### Scenario: A full row and a line feed

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, a carriage return, a line feed and `x`
- **THEN** `x` is in row 2, and no row between is empty

#### Scenario: A look, a query and a mode come in between

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, `CSI 31 m`, `CSI 6 n`, `CSI ? 2004 h` and `x`
- **THEN** a red `x` is in row 2, column 1

#### Scenario: A link ends at the edge

- **GIVEN** a terminal of 10 columns
- **WHEN** a program begins a link, writes 10 letters, ends the link with `OSC 8 ; ; ST` or sends `OSC 2 ; one ST`, and writes `x`
- **THEN** row 1 holds the 10 letters, and `x` is in row 2, column 1

#### Scenario: A tab in the last column comes in between

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, then a tab or `CSI 3 I`, and then `x`
- **THEN** row 1 holds the 10 letters, and `x` is in row 2, column 1

#### Scenario: A step up in the first row comes in between

- **GIVEN** a terminal of 10 columns and 3 rows, once without margins and once with the margins 2 and 3
- **WHEN** a program writes `abcdefghij` in row 1, `ESC M` and `x`
- **THEN** `x` is in row 2, column 1 each time, before `bcdefghij` without margins, and below `abcdefghij` with them

#### Scenario: Something that drops the wrap comes in between

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, then one of `CSI 1 ; 10 H`, `CSI ? 7 l`, `CSI 1 K`, `CSI 2 K`, `CSI 1 J`, `CSI 2 J`, `CSI X`, `CSI @` and `CSI P`, and then `x`
- **THEN** `x` is in row 1, column 10

#### Scenario: A movement comes in between

- **GIVEN** a terminal of 10 columns and 3 rows with 10 letters in row 2, behind which a wrap is pending
- **WHEN** a program sends one of these movements and then `x`
- **THEN** `x` is in row 1, column 10 after `CSI A` and `ESC M`, in row 2, column 10 after `CSI C`, `CSI a`, `CSI 10 G`, `` CSI 10 ` ``, `CSI 2 d` and `CSI 2 ; 10 f`, in row 3, column 10 after `CSI B`, `CSI e`, a line feed, `0B`, `0C` and `ESC D`, in row 2, column 9 after `CSI D`, `CSI Z` and a backspace, and in column 1 of row 1 after `CSI F`, of row 2 after a carriage return, and of row 3 after `CSI E` and `ESC E`

#### Scenario: The last character is erased while a wrap is pending

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes `abcdefghij` and sends `CSI X`
- **THEN** row 1 is `abcdefghi` with an empty last cell, and the cursor is in column 10 without a pending wrap

#### Scenario: Wrapping is turned off and on again

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, `CSI ? 7 l`, `CSI ? 7 h` and `x`
- **THEN** `x` is in row 1, column 10, and row 2 is empty

#### Scenario: Margins or rows come in between

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, then one of `CSI 1 ; 5 r`, `CSI L` and `CSI M`, and then `x`
- **THEN** `x` is in row 1, column 1

#### Scenario: An erasure from the cursor on comes in between

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 letters, then `CSI K` or `CSI J`, and then `x`
- **THEN** `x` is in row 2, column 1

#### Scenario: A line goes on in the next row

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 12 letters
- **THEN** row 1 ends softly, and row 2 holds the last two letters and ends hard

### Requirement: Without wrapping the last column is written over

While `CSI ? 7 l` is set, a character in the last column replaces the one there.

#### Scenario: Wrapping is off

- **GIVEN** a terminal of 10 columns
- **WHEN** a program sends `CSI ? 7 l` and writes 12 letters
- **THEN** column 10 holds the twelfth, and row 2 is empty

### Requirement: A wide character needs two cells of one row

When one column is left in the row, a wide character goes to the start of the next row. The last cell stays empty, and the row ends softly. While `CSI ? 7 l` is set, the character is not shown, and the cursor stays.

#### Scenario: One column is left

- **GIVEN** a terminal of 10 columns with 9 letters in row 1
- **WHEN** a program writes `한`
- **THEN** column 10 of row 1 is empty, row 1 ends softly, and `한` is in the columns 1 and 2 of row 2

#### Scenario: The last cell held a letter

- **GIVEN** a terminal of 10 columns with 10 letters in row 1 and the cursor on the tenth
- **WHEN** a program writes `한`
- **THEN** column 10 of row 1 is empty, and `한` is in the columns 1 and 2 of row 2

#### Scenario: One column is left and wrapping is off

- **GIVEN** the same row after `CSI ? 7 l`
- **WHEN** a program writes `한` and `x`
- **THEN** `x` is in column 10, and row 2 is empty

### Requirement: Erasing after a full row takes no letter

While a wrap is pending, the cursor counts as after the last column for `CSI K` and `CSI J`. They erase nothing of its row and leave the wrap pending.

#### Scenario: Colored text that ends at the edge

- **GIVEN** a terminal of 10 columns
- **WHEN** a program writes 10 red letters, `CSI m`, `CSI K`, `CSI J` and `x`
- **THEN** row 1 holds the 10 letters, and `x` is in row 2

#### Scenario: Text stands below the full row

- **GIVEN** a terminal of 10 columns with text in the rows 2 and 3
- **WHEN** a program writes 10 letters in row 1 and `CSI J`
- **THEN** row 1 holds the 10 letters, and the rows 2 and 3 are empty

### Requirement: A row that lost its end no longer goes on

A row that ends softly ends hard from the moment on at which its last cell is erased, deleted or pushed out by an insertion, or a character is written into it without a wrap after it.

#### Scenario: The end of a wrapped row is erased

- **GIVEN** a line of 15 letters at 10 columns
- **WHEN** a program erases row 1 from column 5 on
- **THEN** row 1 and row 2 are two lines

#### Scenario: The end of a wrapped row is written again

- **GIVEN** a line of 15 letters at 10 columns
- **WHEN** a program writes `x` in row 1, column 10 and moves to row 2
- **THEN** row 1 and row 2 are two lines

#### Scenario: The end of a wrapped row is deleted or pushed out

- **GIVEN** a line of 15 letters at 10 columns with the cursor in row 1, column 3
- **WHEN** `CSI P`, `CSI @`, and `CSI 4 h` with a letter are each sent to such a terminal
- **THEN** row 1 and row 2 are two lines after each

### Requirement: A row whose continuation is gone no longer goes on

A row that ends softly, on the screen or as the last of the history, ends hard from the moment on at which the row that it goes on into is no longer its continuation: when the first cell of that row is erased, deleted or pushed away by an insertion, when a character is written into that cell and the cursor did not come into the row by the wrap, and when that row moves away or another row takes its place.

#### Scenario: The second row of a line is erased and written again

- **GIVEN** a line of 15 letters at 10 columns
- **WHEN** a program moves to row 2, sends `CSI 2 K` and writes `x`
- **THEN** row 1 and row 2 are two lines

#### Scenario: The second row of a line is written over

- **GIVEN** a line of 15 letters at 10 columns, followed by a line feed
- **WHEN** a program moves to row 2, column 1 and writes `other`
- **THEN** row 1 and row 2 are two lines

#### Scenario: Another row comes after the first

- **GIVEN** a line of 15 letters at 10 columns with text in row 3 and the cursor in row 2
- **WHEN** `CSI L`, `CSI M`, and `CSI 2 ; 5 r` with `CSI T` are each sent to such a terminal
- **THEN** row 1 ends hard after each

#### Scenario: The start of the line is in the history

- **GIVEN** a line whose first row is the last of the history and whose second row is the first of the screen
- **WHEN** a program sends `CSI 2 J` and writes `x` in row 1
- **THEN** the row of the history and row 1 are two lines

#### Scenario: A shell writes the first character of the row again

- **GIVEN** a terminal of 10 columns
- **WHEN** a shell writes 11 letters, a carriage return and the eleventh letter again
- **THEN** row 1 ends softly, and the 11 letters are one line

### Requirement: Rows that leave the main screen at its top are kept

A row that moves out at the top of the main screen goes to the history, when a line feed, `0B`, `0C`, `ESC D`, `ESC E`, a wrap or `CSI n S` moves the whole screen or a region that begins at row 1. It takes its text, its looks, its links and whether it ended softly.

#### Scenario: Lines scroll out

- **GIVEN** a main screen of 24 rows
- **WHEN** a program writes the lines 1 to 100
- **THEN** the history holds the lines 1 to 76 and the screen the lines 77 to 100

#### Scenario: A row leaves with all that it has

- **GIVEN** a main screen of 100 columns whose first two rows hold a line of 150 red letters with a link
- **WHEN** a program sends `CSI 2 S`
- **THEN** the history holds the two rows with the color and the link, and the first ends softly

#### Scenario: Text is written above a fixed box

- **GIVEN** a program that draws a box in the rows 20 to 24 and sets the margins 1 and 19
- **WHEN** it writes 30 lines at the bottom of that region
- **THEN** each line that left at row 1 is in the history once and in order, and the box is as before

#### Scenario: The region begins below row 1

- **GIVEN** the margins 2 and 24
- **WHEN** a program writes 30 lines in that region
- **THEN** the history is as before

#### Scenario: Each way to move the screen up by one row

- **GIVEN** a full main screen with an empty history and a wrap that is pending in the last row
- **WHEN** a line feed, `0B`, `0C`, `ESC D`, `ESC E` and a letter are each sent to such a terminal
- **THEN** the history holds the row that was the first of the screen after each

### Requirement: A change of the rows keeps the end of the text in place

With fewer rows, empty rows below the text and the cursor go first, and then rows leave at the top into the history. When the columns grow at the same time, an empty row that has a background goes as every other empty row below the text and the cursor. With more rows, rows come back from the end of the history when the last row holds text or the cursor, and empty rows are added below when it does not or when the history has no more. A cursor whose row left the screen goes to row 1 and keeps its column. The same rule holds for the alternate screen, whose rows are dropped instead and never come back. When the columns get fewer at the same time, its rows are cut first, and one whose text stood only in the columns that go counts as empty. A cursor with a pending wrap on it goes behind its character when the columns grow.

#### Scenario: The drawer opens and closes

- **GIVEN** a main screen of 40 rows full of text, with the cursor in the last row, and a history of 100 rows
- **WHEN** the terminal gets 28 rows and then 40 again, and the program wrote nothing in between
- **THEN** the screen, the cursor and the history are as at the start

#### Scenario: Space below the text

- **GIVEN** a main screen of 40 rows with text in the first 10 and the cursor in row 10
- **WHEN** the terminal gets 28 rows and then 40 again
- **THEN** the 10 rows are at the top each time, and the history is as before

#### Scenario: The history is empty

- **GIVEN** a main screen of 28 rows full of text and an empty history
- **WHEN** the terminal gets 40 rows
- **THEN** the text is in the rows 1 to 28, and 12 empty rows follow

#### Scenario: The row of the cursor leaves the screen

- **GIVEN** a main screen of 40 rows full of text with the cursor in row 5, column 7
- **WHEN** the terminal gets 28 rows
- **THEN** the cursor is in row 1, column 7

#### Scenario: A full-screen program gets fewer rows and then more

- **GIVEN** an alternate screen of 40 rows full of text with the cursor in the last row
- **WHEN** the terminal gets 28 rows and then 40 again
- **THEN** the last 28 of these rows are at the top, 12 empty rows follow, and the history is as before

#### Scenario: Empty rows go first and then rows of text

- **GIVEN** a main screen of 40 rows with text in the first 35, the cursor in row 35 and an empty history
- **WHEN** the terminal gets 28 rows
- **THEN** the history holds the first 7 of these rows, and the screen the other 28

#### Scenario: The last row holds the cursor alone

- **GIVEN** a main screen of 28 rows with text in the first 10 and the cursor in the last row, and a history of 100 rows
- **WHEN** the terminal gets 40 rows
- **THEN** the last 12 rows of the history are at the top of the screen, and the cursor is in row 40

#### Scenario: The last row holds text and not the cursor

- **GIVEN** a main screen of 28 rows full of text with the cursor in row 5, and a history of 100 rows
- **WHEN** the terminal gets 40 rows
- **THEN** the last 12 rows of the history are at the top of the screen, and the cursor is in row 17

#### Scenario: Space below the text of a full-screen program

- **GIVEN** an alternate screen of 40 rows with text in the first 10 and the cursor in row 10, column 7
- **WHEN** the terminal gets 28 rows, and then 5
- **THEN** the 10 rows are at the top after the first, and the last 5 of them after the second, with the cursor in row 5, column 7

#### Scenario: The last text of a full-screen program stands in the columns that go

- **GIVEN** an alternate screen of 4 columns and 2 rows with `xx` in row 1, an `x` in row 2, column 3, and the cursor in row 1, column 1
- **WHEN** the terminal gets 2 columns and 1 row
- **THEN** row 1 is `xx`

#### Scenario: The row of the cursor leaves the alternate screen

- **GIVEN** an alternate screen of 40 rows full of text with the cursor in row 5, column 7
- **WHEN** the terminal gets 28 rows
- **THEN** the cursor is in row 1, column 7

#### Scenario: An empty row with a background while the columns grow

- **GIVEN** a main screen of 4 columns and 4 rows with `1`, `2` and `abcde`, blue empty cells behind the `e` to the end of row 4, and the cursor in row 1, column 1
- **WHEN** the terminal gets 6 columns and 3 rows
- **THEN** the rows are `1`, `2` and `abcde`, and the history is empty

#### Scenario: A wrap is pending on the alternate screen while the columns grow

- **GIVEN** an alternate screen of 10 columns in which a program wrote 10 letters
- **WHEN** the terminal gets 12 columns
- **THEN** the cursor is in column 11 of the same row, without a pending wrap

### Requirement: The main screen follows the size while the alternate screen is in use

A change of the size while the alternate screen is in use changes the main screen and its history as it does while the main screen is in use, with the cursor that was left there, except that it does not empty a marked prompt. No text of the main screen is lost by it, and `CSI ? 1049 l` restores the cursor at the character at which it was left.

#### Scenario: The columns change under a full-screen program

- **GIVEN** a main screen of 100 columns with a line of 120 letters and the cursor behind it, and a program that then sent `CSI ? 1049 h`
- **WHEN** the terminal gets 50 columns and the program sends `CSI ? 1049 l`
- **THEN** the line takes 3 rows with all its letters, and the cursor is right behind the last one

#### Scenario: The drawer opens and closes under a full-screen program

- **GIVEN** a main screen of 40 rows full of text and a history of 100 rows, and a program that then sent `CSI ? 1049 h`
- **WHEN** the terminal gets 28 rows and then 40 again, and the program sends `CSI ? 1049 l`
- **THEN** the main screen, its cursor and the history are as they were before the program entered

#### Scenario: A marked prompt begins in the history

- **GIVEN** a main screen of 5 columns and 2 rows with a marked prompt of 13 letters, whose first 5 are in the history, and a program that then sent `CSI ? 1049 h`
- **WHEN** the terminal gets 7 columns and the program sends `CSI ? 1049 l`
- **THEN** the history and the screen together hold the 13 letters as one line

### Requirement: A change of the columns wraps the lines again

On the main screen, the rows of each line are joined where they end softly and divided at the new width. A hard end stays an end. An empty cell belongs to its line when it has a background or stands before the cursor or under it, and otherwise only when text follows it. The cell that a wide character leaves empty at the end of a row is not one of them while a wide character stands first in the next row, and it has the whole look of that character, on the screen and in the history alike. It stays such a cell, with the look that it has, when a wrap that was pending behind it brings a wide character to that place. Once a narrower one took that place it is, on the screen also when a wide one takes the place again, and in the history not then. The cursor stays at the same character or the same cell of its line, and one with a pending wrap stays behind its character, or goes to row 1 when that place left the screen. The last row stays the last when it held text or the cursor, and otherwise the first row stays the first. No character of the text is lost or doubled by it, and none changes its look or its link.

#### Scenario: A long line and a narrow window

- **GIVEN** a line of 150 letters at 100 columns, followed by the line `end`
- **WHEN** the terminal gets 50 columns and then 100 again
- **THEN** the line takes 3 rows and then 2, and `end` is a line of its own each time

#### Scenario: A line that lies in the history and on the screen

- **GIVEN** a line whose first rows are in the history and whose last rows are on the screen
- **WHEN** the columns change
- **THEN** its text, its looks and its links, read from the history and the screen together, are the same

#### Scenario: A wide character at the new edge

- **GIVEN** the line `a한글` at 10 columns
- **WHEN** the terminal gets 4 columns
- **THEN** the rows are `a한` with an empty last cell, and `글`
- **AND** at 10 columns again the line is `a한글` without a gap

#### Scenario: A wide character with a look at the new edge

- **GIVEN** the line `abc한xyz` with a red and underlined `한` on a blue background, once on the screen and once in the history of a terminal of 10 columns
- **WHEN** the terminal gets 4 columns, and the rows of the second line come back to the screen
- **THEN** the last cell of the row `abc` is empty and has the red color, the underline and the blue background of `한` in both

#### Scenario: A cell that wide characters left empty at two widths

- **GIVEN** a terminal of 5 columns and 1 row in which a program wrote `abcdefghi`, a red and underlined `한`, a blue `글` over it, `jklmnopqrst` without a look and a line feed
- **WHEN** the terminal gets 10 columns, and then a second row
- **THEN** the last cell of the row `abcdefghi` is empty and has the blue color of `글` without an underline

#### Scenario: A narrower character takes the place of a wide one

- **GIVEN** a terminal of 5 columns in which a program wrote `abcd한`, a carriage return and `x`, so that `x` begins row 2
- **WHEN** the terminal gets 10 columns
- **THEN** the line is `abcd`, an empty cell and `x`

#### Scenario: A wide character takes the place of a narrower one again

- **GIVEN** a terminal of 5 columns in which a program wrote `abcd한`, a carriage return, `x`, a carriage return and `한`, once with 3 rows, and once with 1, so that `abcd` is in the history
- **WHEN** the terminal gets 10 columns
- **THEN** the line is `abcd`, an empty cell and `한` with 3 rows, and `abcd한` without a gap with 1

#### Scenario: A wrap is pending behind the cell that a wide character left empty

- **GIVEN** a terminal of 5 columns in which a program saved the cursor with a pending wrap behind column 5 of row 1, emptied the row, wrote `abcd한`, sent `ESC 8` and wrote `글`, so that `글` begins row 2
- **WHEN** the terminal gets 10 columns
- **THEN** the line is `abcd글` without a gap

#### Scenario: The wrap that was pending brings a wide character with another look

- **GIVEN** a terminal of 5 columns in which a program saved the cursor with a pending wrap behind column 5 of row 1, emptied the row and wrote `abcd` and a red and underlined `한`
- **WHEN** the program sends `ESC 8` and writes `글`, which has no look
- **THEN** the empty cell of row 1 is red and underlined

#### Scenario: Empty cells between two words

- **GIVEN** a row at 10 columns with `a` in column 1, `b` in column 8 and cells between them that were never written
- **WHEN** the terminal gets 4 columns, and then 10 again
- **THEN** the rows are `a` with 3 empty cells and 3 empty cells with `b`, and then `b` is in column 8 of the row of `a`

#### Scenario: The cursor in the middle of a line

- **GIVEN** a cursor on the 120th letter of a line at 100 columns
- **WHEN** the terminal gets 50 columns
- **THEN** the cursor is on that letter, in the third row of the line

#### Scenario: The last row is in use

- **GIVEN** a main screen of 24 rows, each a line of 100 letters, with the cursor in the last row
- **WHEN** the terminal gets 50 columns
- **THEN** the screen holds the last 12 lines, and the history the 12 before them

#### Scenario: The last row is empty

- **GIVEN** a main screen of 24 rows with 3 lines of 100 letters in the first 3, the cursor in row 3 and an empty history
- **WHEN** the terminal gets 50 columns
- **THEN** the lines are in the rows 1 to 6, and the history is empty

#### Scenario: The character of the cursor leaves the screen

- **GIVEN** a main screen of 24 rows, each a line of 100 letters, with the cursor in row 1, once on a letter and once behind the last letter with a pending wrap
- **WHEN** the terminal gets 50 columns
- **THEN** the cursor is in row 1 without a pending wrap, and the character on which or behind which it stood is in the history

#### Scenario: The last row holds the cursor alone

- **GIVEN** a main screen of 24 rows with 3 lines of 100 letters in the first 3, the cursor in row 24 and an empty history
- **WHEN** the terminal gets 50 columns
- **THEN** the cursor is in row 24, and the history holds the first 3 rows of the text

#### Scenario: The last row holds text and not the cursor

- **GIVEN** a main screen of 24 rows with a line of 100 letters in row 1, `end` in row 24, the cursor in row 2 and an empty history
- **WHEN** the terminal gets 50 columns
- **THEN** `end` is in row 24, and the history holds the first 50 of the letters

#### Scenario: The cursor stands behind the text

- **GIVEN** a row `abc` at 100 columns with the cursor in column 60
- **WHEN** the terminal gets 50 columns, and then 100 again
- **THEN** the cursor is in column 10 of the row after `abc`, and then in column 60 of the row `abc`

#### Scenario: A wrap is pending

- **GIVEN** a terminal of 10 columns in which a program wrote 10 letters
- **WHEN** the terminal gets 20 columns and the program writes `x`
- **THEN** `x` is in column 11 of the same row

#### Scenario: Cells with a background

- **GIVEN** a row at 100 columns with 10 letters and 90 cells that `CSI K` emptied with a blue background, followed by the line `end`
- **WHEN** the terminal gets 50 columns, and then 100 again
- **THEN** the row takes 2 rows whose 90 empty cells are blue, and then is as at the start

### Requirement: The alternate screen is not wrapped again

At a change of the columns each row of the alternate screen is cut at the new width or gets empty cells at its end.

#### Scenario: A full-screen program at a smaller width

- **GIVEN** an alternate screen of 100 columns with a full row of letters
- **WHEN** the terminal gets 80 columns
- **THEN** the row holds its first 80 letters, and the next row is as before

#### Scenario: A full-screen program at a larger width

- **GIVEN** an alternate screen of 80 columns with a full row of letters
- **WHEN** the terminal gets 100 columns
- **THEN** the row holds its 80 letters and 20 empty cells, and the next row is as before

### Requirement: A mark of the shell counts with further parts

`OSC 133` with `A`, `C` or `D` counts also when further parts follow the letter after a `;`. A part that this spec does not name changes nothing. An `A` with the part `k=s` marks a further row of a prompt that began before, and begins none.

#### Scenario: Marks with parts that the engine does not know

- **GIVEN** a shell that sends `OSC 133 ; C ; cmdline=x ST` before a command
- **WHEN** the command sets the keyboard flags 1 and writes `abc`, and the shell sends `OSC 133 ; D ; 0 ; aid=12 ST`, `OSC 133 ; A ; cl=m ; aid=12 ST` and `$`
- **THEN** the flags are 0, `abc` is in row 1 and `$` in row 2, column 1

#### Scenario: The second row of a prompt

- **GIVEN** a shell that sent `OSC 133 ; A ST` and its prompt in row 5, and `OSC 133 ; A ; k=s ST` and a further prompt in row 6
- **WHEN** the columns change
- **THEN** the rows 5 and 6 are empty

### Requirement: A marked prompt begins a line of its own

`OSC 133 ; A` moves the cursor to the start of the next row, as a carriage return and a line feed do, when it is not in column 1. A row above that ended softly into the row of the prompt then ends hard. A prompt without a mark goes on where the output ended.

#### Scenario: Output without a line feed at its end

- **WHEN** a command writes `abc`, and the shell sends `OSC 133 ; A ST` and `$`
- **THEN** `abc` is in row 1 and `$` in row 2, column 1

#### Scenario: The cursor is in column 1

- **WHEN** a command writes `abc`, a carriage return and a line feed, and the shell sends `OSC 133 ; A ST` and `$`
- **THEN** `$` is in row 2, and no row between is empty

#### Scenario: The row above goes on into the row of the prompt

- **GIVEN** a terminal of 10 columns
- **WHEN** a command writes 11 letters and a carriage return, and the shell sends `OSC 133 ; A ST` and `$`
- **THEN** `$` is in row 2, column 1, and row 1 and row 2 are two lines

#### Scenario: The shell sends no mark

- **WHEN** a command writes `abc`, and the shell writes `$`
- **THEN** row 1 is `abc$`

### Requirement: A marked prompt is cleared before the lines are wrapped

A shell that sends `OSC 133 ; A` before its prompt and `OSC 133 ; C` before a command draws its prompt again after a change of the size. When the columns change on the main screen after an `A` without a `C`, the rows from the prompt on are emptied first, and stay as many rows as they were. A line above that went on into the prompt ends with its last cell that has text or a background. The cursor stays in its row of these and in its column, or in the last column when there are fewer. A prompt whose `A` carries `redraw=0` stays, and a prompt without a mark is wrapped again as every other line. So is a marked prompt while the alternate screen is in use, since the shell does not draw its prompt again while another program has the terminal. When the columns change on the main screen after that, the prompt is emptied from the row on in which it begins since it was wrapped again, also when that row is in the history. A row that the end of the line above shares with the prompt after such a wrap is emptied whole, and it counts as the beginning of the prompt from then on: one more wrap under the alternate screen takes the first cell of that row for the first cell of the prompt.

#### Scenario: A shell waits at its prompt

- **GIVEN** a line of output, and a marked prompt of 90 letters at 100 columns
- **WHEN** the terminal gets 60 columns
- **THEN** the output is there, and the rows from the prompt on are empty

#### Scenario: A prompt of more than one row

- **GIVEN** a line of output in row 1, and a marked prompt of 190 letters at 100 columns in the rows 2 and 3, with the cursor in row 3, column 91
- **WHEN** the terminal gets 60 columns
- **THEN** the output is in row 1, the rows from 2 on are empty, and the cursor is in row 3, column 60

#### Scenario: The column of the cursor is still there

- **GIVEN** a line of output in row 1, and a marked prompt of 130 letters at 100 columns in the rows 2 and 3, with the cursor in row 3, column 31
- **WHEN** the terminal gets 60 columns
- **THEN** the rows from 2 on are empty, and the cursor is in row 3, column 31

#### Scenario: A line above goes on into a prompt that begins in the history

- **GIVEN** a main screen of 5 columns and 2 rows with a marked prompt in row 2, and a program that then wrote 18 letters from row 1, column 1 on, so that the first row of the prompt is in the history
- **WHEN** the terminal gets 7 columns and 4 rows
- **THEN** the first 5 letters are there, and the rows from the prompt on are empty

#### Scenario: A line above goes on into the prompt with an empty cell

- **GIVEN** a main screen of 5 columns with a marked prompt in row 2, and a program that then wrote `abcd한` with a blue background from row 1, column 1 on, so that `한` is in row 2
- **WHEN** the terminal gets 7 columns
- **THEN** row 1 is `abcd` with one blue empty cell behind it, and the rows from 2 on are empty

#### Scenario: A command runs

- **GIVEN** a shell that sent `OSC 133 ; C`, and a program that printed a line since
- **WHEN** the columns change
- **THEN** the prompt and the line are there

#### Scenario: The shell does not draw it again

- **GIVEN** a prompt that was marked with `OSC 133 ; A ; redraw=0`
- **WHEN** the columns change
- **THEN** the prompt is there

#### Scenario: The shell sends no mark

- **GIVEN** a line of output, and a prompt of 90 letters at 100 columns without a mark
- **WHEN** the terminal gets 60 columns
- **THEN** the output is there, and the prompt takes 2 rows

#### Scenario: A full-screen program has the terminal

- **GIVEN** a line of output, a marked prompt of 90 letters at 100 columns, and a program that then sent `CSI ? 1049 h`
- **WHEN** the terminal gets 60 columns and the program sends `CSI ? 1049 l`
- **THEN** the output is there, and the prompt takes 2 rows with all its letters

#### Scenario: A prompt that begins in the history was wrapped again under a full-screen program

- **GIVEN** a main screen of 4 columns and 2 rows with a marked prompt of 10 letters, whose first 4 are in the history, and a program that sent `CSI ? 47 h` before the terminal got 3 columns and `CSI ? 47 l` after it
- **WHEN** the terminal gets 5 columns and then 6 rows
- **THEN** no letter of the prompt is in the history or on the screen

#### Scenario: A prompt of several lines was wrapped again in the history

- **GIVEN** a terminal of 5 columns and 1 row with the line `output` and a marked prompt of the lines `abcdefg`, `hijklmn` and `op`, and a program that sent `CSI ? 47 h` before the terminal got 3 columns and `CSI ? 47 l` after it
- **WHEN** the terminal gets 4 columns
- **THEN** `output` is there, and no letter of the prompt is in the history or on the screen

#### Scenario: A line above filled its rows when the prompt was wrapped again

- **GIVEN** a main screen of 10 columns with a marked prompt in row 2, a program that then wrote 31 letters from row 1, column 1 on, and one that sent `CSI ? 47 h` before the terminal got 5 columns and `CSI ? 47 l` after it
- **WHEN** the terminal gets 6 columns
- **THEN** the first 10 letters are there, and the rows from the prompt on are empty

#### Scenario: The line above shares a row with the prompt

- **GIVEN** a main screen of 10 columns and 4 rows with a marked prompt in row 2, a program that then wrote 31 letters from row 1, column 1 on, and one that sent `CSI ? 47 h` before the terminal got 4 columns and `CSI ? 47 l` after it, so that the letters 9 and 10 stand in one row with the first letters of the prompt
- **WHEN** the terminal gets 5 columns
- **THEN** the first 8 letters are there, and no other

#### Scenario: A shared row is wrapped once more under a full-screen program

- **GIVEN** the same screen after the same wrap, and a program that sent `CSI ? 47 h` before the terminal got 10 columns again and `CSI ? 47 l` after it
- **WHEN** the terminal gets 11 columns
- **THEN** no letter is there, as the row that began with letter 9 now begins with letter 1

#### Scenario: Text below the cursor

- **GIVEN** a line of output in row 1, a marked prompt in row 2, `menu` in row 3 and the cursor in row 2, column 3, at 100 columns
- **WHEN** the terminal gets 60 columns
- **THEN** the rows from 2 on are empty, and the cursor is in row 2, column 3

#### Scenario: The rows of the prompt in the history

- **GIVEN** a main screen of 5 columns and 2 rows with the line `output` and a marked prompt of 13 letters, so that 3 rows are in the history
- **WHEN** the terminal gets 7 columns
- **THEN** the history holds `output` and one empty row, and both rows of the screen are empty

### Requirement: Clearing the history

`CSI 3 J` on the main screen empties the history and leaves the screen as it is. On the alternate screen it has no effect.

#### Scenario: On the main screen

- **WHEN** a program sends `CSI 3 J` on a main screen with a history of 100 rows
- **THEN** the history has no row, and the screen is as before

#### Scenario: In a full-screen program

- **WHEN** a program sends `CSI 3 J` on the alternate screen and then leaves it
- **THEN** the history is as before

### Requirement: The history has two limits

The history holds at most 10,000 lines and at most 4,194,304 bytes, with everything counted that is reserved for it. When one of these limits would be passed, the oldest lines go, as many as are needed. The looks and the links themselves belong to the terminal, have limits of their own and are not counted to the history.

#### Scenario: The limit in lines

- **WHEN** a program writes 50,000 lines of 20 letters
- **THEN** the history holds the last 10,000 of the lines that left the screen

#### Scenario: The limit in bytes

- **WHEN** a program writes 50,000 lines of 1,000 letters in a new terminal
- **THEN** the history holds at most 4,194,304 bytes, and what it holds are the last lines without a gap, at least 4,000 of them

#### Scenario: What the limit in bytes counts

- **WHEN** a program writes 50,000 lines in which every letter has another look and another link than the one before it
- **THEN** the memory that is reserved for the history, with the text, the places at which a look or a link begins, the places of the lines and the space that is not filled, is at most 4,194,304 bytes

#### Scenario: Looks and links that the screen holds

- **GIVEN** two terminals of 100 columns and 24 rows with the margins 1 and 10, of which one shows 1,400 letters in the rows 11 to 24, each with another color and another link, whose addresses have 700 bytes
- **WHEN** a program writes the same 50,000 lines of 1,000 letters in the rows 1 to 10 of each
- **THEN** the histories of both hold the same lines

### Requirement: A line without an end is kept in parts

A line of the history that has 16,384 cells or more takes no further row. The next row of the same line begins a line of its own there, which counts as one of the 10,000.

#### Scenario: A line passes the length

- **WHEN** a program writes a line of 20,000 letters at 100 columns, and then lines until it left the screen
- **THEN** the history holds it as two lines, of 16,400 and of 3,600 letters

#### Scenario: The parts count as lines

- **GIVEN** a history of 9,999 lines of one letter at 100 columns and an empty screen
- **WHEN** a program writes a line of 20,000 letters, and then empty lines until exactly that line has left the screen
- **THEN** the oldest of the 9,999 lines is gone, and the other 9,998 are there

#### Scenario: A gigabyte without a line feed

- **WHEN** a program writes 1,000,000,000 letters without a line feed at 100 columns
- **THEN** the history keeps its limits, and holds the letters that left the screen last, in order

### Requirement: A row of the main screen and of the history keeps its number

The rows of the history have numbers, from the oldest on. The rows of the main screen go on with the numbers after the last row of the history, so that a row keeps its number when it leaves the screen. The rows of the alternate screen have no numbers. When old lines go, the other rows keep their numbers. When a row goes into the history from a region that ends above the last row of the screen, each row below the region gets a number that is one higher, in the same numbering, and counts as changed.

#### Scenario: A row leaves the screen

- **GIVEN** a row of the main screen with the number 120
- **WHEN** a program writes lines until that row is in the history
- **THEN** a read of the row 120 gives it

#### Scenario: Old lines go

- **GIVEN** a history that is full, and a row in it with the number 5,000
- **WHEN** a program writes lines, and older lines than that row go
- **THEN** a read of the row 5,000 gives the same row

#### Scenario: A full-screen program is in use

- **WHEN** a caller reads the alternate screen
- **THEN** no row that it gets has a number

#### Scenario: The numbers have no gap

- **GIVEN** a new terminal of 24 rows in which a program wrote the lines 1 to 100
- **WHEN** a caller reads the history and the screen
- **THEN** the numbers of the 76 rows of the history rise by one from the oldest on, and the first row of the screen has the number after the last of them

#### Scenario: A line is written above a fixed box

- **GIVEN** a main screen of 24 rows whose first row has the number 120, a box in the rows 20 to 24, the margins 1 and 19, and a caller that read
- **WHEN** a program writes a line feed in row 19, and the caller reads with its number
- **THEN** it gets the same numbering, 121 as the number of the first row, and the rows of the box among those that changed

### Requirement: The history is read by rows

A read names the numbering, the first row and a count, and gives the rows that are kept in that range at the columns that the terminal has, the number of the oldest row and the number of rows. A range ends with the history: the rows of the screen come with a read of the screen alone.

#### Scenario: Old rows went

- **GIVEN** a history in which the rows up to 4,999 went
- **WHEN** a caller reads 100 rows from the row 4,950
- **THEN** it gets the rows 5,000 to 5,049, and 5,000 as the oldest

#### Scenario: The rows after a change of the columns

- **GIVEN** a history of lines of 150 letters
- **WHEN** the columns go from 200 to 80 and back to 200
- **THEN** the rows are the same as at the start

#### Scenario: Lines that are longer than a row

- **GIVEN** a terminal of 80 columns whose history holds 100 lines of 150 letters
- **WHEN** a caller reads 10 rows from the oldest on
- **THEN** it gets the first 5 lines in rows of 80 and of 70 letters, and 200 as the number of rows

#### Scenario: The range goes past the end of the history

- **GIVEN** a main screen with text and a history of 200 rows
- **WHEN** a caller reads 100 rows from the tenth row before the end of the history on, once as it is and once after `CSI ? 2026 h` and 5 rows that a program scrolled out
- **THEN** it gets the last 10 rows of the history each time, and no row of the screen

### Requirement: Some changes begin another numbering

A change of the columns, `CSI 3 J`, a reset, rows that come back to the screen and a row that the history cannot take for want of memory begin another numbering, and a read with an earlier one gives `history-changed` and the present numbering.

#### Scenario: A caller knows an earlier numbering

- **GIVEN** a caller that knows the numbering of a terminal of 80 columns
- **WHEN** the terminal gets 100 columns, gets `CSI 3 J`, gets `ESC c` or takes rows back to the screen, and the caller then reads with that numbering
- **THEN** it gets `history-changed` with the present numbering, and no row

#### Scenario: The history cannot take a row

- **GIVEN** a caller that knows the numbering of a terminal without a history, and a system that gives no more memory
- **WHEN** a program scrolls a row out, and the caller then reads the history with that numbering
- **THEN** it gets `history-changed` with the present numbering, and no row

### Requirement: A read gives the rows that changed since a number

Each terminal has a sequence number that only rises. Each row of the screen has the number of the last change of its content, a scroll that moved it included. A caller that names a number gets the rows with a higher one, whole, together with the number for its next read, the size, which screen it is, the cursor, the modes, the numbering of the rows and, on the main screen, the number of its first row. Without a number, or with one that is higher than the present, it gets every row.

#### Scenario: One row changed

- **GIVEN** a caller that read up to the number that it was given
- **WHEN** a program writes one letter, and the caller reads with that number
- **THEN** it gets one row, whole

#### Scenario: Nothing changed

- **WHEN** a caller reads twice, and no byte came in between
- **THEN** the second read gives no row

#### Scenario: The cursor moved

- **WHEN** a program moves the cursor alone, and a caller reads with its number
- **THEN** it gets the new place of the cursor and no row

#### Scenario: The other screen

- **WHEN** a program switches to the alternate screen, or the size changes, and a caller reads with its number
- **THEN** it gets every row

#### Scenario: No number, or a number from elsewhere

- **WHEN** a caller reads without a number, or with one above the present one
- **THEN** it gets every row and the present number

#### Scenario: The number of the first row

- **GIVEN** a main screen whose first row has the number 120
- **WHEN** a program scrolls 5 rows out and a caller reads, and the program then enters the alternate screen and the caller reads again
- **THEN** the first read gives 125 as the number of the first row, and the second gives the same numbering and no number of a row

#### Scenario: Rows are scrolled inside margins

- **GIVEN** 24 rows with text, the margins 5 and 10, and a caller that read up to the number that it was given
- **WHEN** a program sends `CSI S`, and the caller reads with that number
- **THEN** it gets the rows 5 to 10 and no other

#### Scenario: What comes with the rows

- **GIVEN** a terminal of 80 by 24
- **WHEN** a program enters the alternate screen and sends `CSI ? 2004 h` and `CSI 3 ; 4 H`, and a caller reads
- **THEN** it gets 80 by 24 as the size, the alternate screen as the one in use, the marking of a paste as set, and the cursor in row 3, column 4

### Requirement: Callers read without touching each other

A caller that puts the rows of each read over the ones it has, has the same screen as one that reads every row, whatever was read by others in between, and however many changes lay between two of its reads.

#### Scenario: Two readers of different speed

- **GIVEN** two callers that begin with a full read
- **WHEN** a program writes in 100 parts, the first caller reads after each and the second after the last alone
- **THEN** both have the screen that a full read gives

### Requirement: A picture that is being drawn is not shown

From `CSI ? 2026 h` to `CSI ? 2026 l` a read gives the screen, the cursor and the end of the history as they were when `CSI ? 2026 h` came, and its number belongs to that state. The numbering of the rows, which screen is in use, and whether the cursor is shown and in which shape are of that state too. The other modes are the present ones, since input goes to the program as it is now. A row of the history that goes in between, by `CSI 3 J` or at a limit, is gone at once. The bytes in between take effect as usual and are seen after the end. A second `CSI ? 2026 h` before the end changes nothing.

#### Scenario: A read in the middle

- **GIVEN** a screen that shows `old`
- **WHEN** a program sends `CSI ? 2026 h`, erases the screen and writes `new`, and a caller reads
- **THEN** it gets `old`, and after `CSI ? 2026 l` a read with its number gives `new`

#### Scenario: The beginning comes twice

- **GIVEN** a screen that shows `old`
- **WHEN** a program sends `CSI ? 2026 h`, erases the screen, writes `new` and sends `CSI ? 2026 h` again, and a caller reads
- **THEN** it gets `old`

#### Scenario: The next picture begins at once

- **GIVEN** a program that ends one picture with `CSI ? 2026 l` and begins the next in the same call
- **WHEN** a caller reads after that call
- **THEN** it gets the whole first picture and nothing of the second

#### Scenario: A row that changed before and after the beginning

- **WHEN** a row is written before and after `CSI ? 2026 h` in the same call, a caller reads, the picture ends, and the caller reads with its number
- **THEN** the second read gives that row

#### Scenario: Rows leave the screen in the middle

- **WHEN** a program scrolls 5 rows out after `CSI ? 2026 h`, and a caller reads the screen and the history
- **THEN** each row is in one of the two and in no more than one

#### Scenario: The cursor and the modes change in the middle

- **GIVEN** a shown cursor in row 3, column 4
- **WHEN** a program sends `CSI ? 2026 h`, moves the cursor, sends `CSI ? 25 l`, `CSI ? 2004 h` and `CSI > 1 u`, and a caller reads
- **THEN** it gets a shown cursor in row 3, column 4, the marking of a paste as set, and the keyboard flags 1

#### Scenario: The history is cleared in the middle

- **GIVEN** a main screen that shows `old`, and a history of 100 rows
- **WHEN** a program sends `CSI ? 2026 h` and `CSI 3 J`, erases the screen and writes `new`, and a caller reads the screen, and the history with the numbering that it got
- **THEN** it gets `old` and no row of the history
- **AND** after `CSI ? 2026 l` a read gives `new` with another numbering

### Requirement: A picture that does not end can be ended

The caller can end the hold that `CSI ? 2026 h` began, since the engine has no clock. Reads then give the present state, until the program begins another picture. A change of the size ends the hold too.

#### Scenario: A program stops in the middle

- **GIVEN** a program that sent `CSI ? 2026 h`, wrote `half` and hangs
- **WHEN** the caller ends the hold and reads
- **THEN** it gets `half`

#### Scenario: The program goes on with another picture

- **GIVEN** a screen that shows `half` after the caller ended a hold
- **WHEN** the program sends `CSI ? 2026 h`, erases the screen and writes `new`, and the caller reads
- **THEN** it gets `half`

#### Scenario: The size changes in the middle

- **WHEN** the size changes after `CSI ? 2026 h`, and a caller reads
- **THEN** it gets the present state at the new size

### Requirement: The replies to queries are these

| Query | Reply |
| --- | --- |
| `CSI c` | `CSI ? 62 ; 22 ; 52 c` |
| `CSI > c` | `CSI > 1 ; 0 ; 0 c` |
| `CSI > q` | `DCS > \| hanji`, a space, the version of hanji, `ST` |
| `CSI 5 n` | `CSI 0 n` |
| `CSI 6 n` | `CSI row ; column R` |
| `CSI ? n $ p` and `CSI n $ p` | `CSI ? n ; v $ y` and `CSI n ; v $ y`, with 1 for a mode that is set, 2 for one that is not, and 0 for one that this spec does not name |
| `CSI ? u` | `CSI ? flags u`, the keyboard flags in force |
| `CSI 18 t` | `CSI 8 ; rows ; columns t` |
| `DCS $ q m ST`, `DCS $ q SP q ST` and `DCS $ q r ST` | `DCS 1 $ r`, the look, the shape of the cursor or the margins, `ST` |
| `DCS $ q` with another text | `DCS 0 $ r ST` |
| `OSC 10 ; ? ST` and `OSC 11 ; ? ST` | the color of the text or the background, `rgb:` with four hexadecimal digits for each part |
| `OSC 7501 ; ? ST` | `OSC 7501 ; ? : states=idle,working,done,blocked,error : kinds=permission,question,auth ST`, without the spaces |

A reply to an OSC ends as the query did, with `BEL` or with `ST`. A query for a color that the caller did not set gets no reply.

A reply to `DCS $ q` gives the setting as the control sequence that makes it in a new terminal, without its `CSI`. That of a look begins with 0 and goes on with the values of the table of the looks, in the order of that table. That of the default shape of the cursor has the number 0, whether the cursor blinks or not.

#### Scenario: Each query

- **WHEN** each query of the table is sent to a terminal of 80 by 24
- **THEN** the caller gets the reply of the table for it, and the screen is as before

#### Scenario: What Codex asks at its start

- **WHEN** a program sends in one write `CSI ? u`, `CSI 8 $ p`, `CSI ? 1007 $ p`, `CSI c` and `CSI 6 n`
- **THEN** the replies are `CSI ? 0 u`, `CSI 8 ; 0 $ y`, `CSI ? 1007 ; 1 $ y`, `CSI ? 62 ; 22 ; 52 c` and `CSI 1 ; 1 R`, in this order

#### Scenario: A query ends with BEL

- **GIVEN** a terminal for which the caller set the colors
- **WHEN** a program sends `OSC 11 ; ? BEL` and `OSC 11 ; ? ST`
- **THEN** the first reply ends with `BEL` and the second with `ST`

#### Scenario: The colors are not known

- **GIVEN** a terminal for which the caller set no colors
- **WHEN** a program sends `OSC 11 ; ? ST` and `CSI c`
- **THEN** the only reply is the one to `CSI c`

#### Scenario: A mode is asked for that is not set

- **WHEN** a program sends `CSI ? 2004 $ p` and `CSI 4 $ p` in a new terminal
- **THEN** the replies are `CSI ? 2004 ; 2 $ y` and `CSI 4 ; 2 $ y`

#### Scenario: Settings are asked for

- **GIVEN** a terminal of 24 rows in which a program sent `CSI 1 ; 31 m`, `CSI 48;2;1;2;3 m`, `CSI 4 SP q` and `CSI 5 ; 10 r`
- **WHEN** a program sends `DCS $ q m ST`, `DCS $ q SP q ST` and `DCS $ q r ST`
- **THEN** the replies are `DCS 1 $ r 0 ; 1 ; 31 ; 48:2::1:2:3 m ST`, `DCS 1 $ r 4 SP q ST` and `DCS 1 $ r 5 ; 10 r ST`
- **AND** in a new terminal they are `DCS 1 $ r 0 m ST`, `DCS 1 $ r 0 SP q ST` and `DCS 1 $ r 1 ; 24 r ST`

#### Scenario: The default shape of the cursor blinks

- **WHEN** a program sends `CSI ? 12 h` and `DCS $ q SP q ST` in a new terminal
- **THEN** the reply is `DCS 1 $ r 0 SP q ST`

### Requirement: No reply holds text from the output

A reply is built from the state of the terminal and from fixed text. No byte of a query, of a title, of a link, of a directory, of a report or of the screen is part of one, apart from the number of a mode, which is written anew as a number.

#### Scenario: A faulty request for a setting

- **WHEN** a program sends `DCS $ q`, the text `; rm -rf ~`, a line feed and `ST`
- **THEN** the reply is `DCS 0 $ r ST`

#### Scenario: Queries that would hand something out

- **GIVEN** a terminal with a title, a link, a directory, a status record with a message, and a clipboard that was written
- **WHEN** a program sends `CSI 21 t`, `OSC 52 ; c ; ? ST`, `OSC 50 ; ? ST`, `CSI 1 ; 1 ; 1 ; 1 ; 24 ; 80 * y`, `DCS + q 544e ST`, `OSC 7501 ; ? x ST` and the control `05`
- **THEN** there is no reply

#### Scenario: Each query while there is text to hand out

- **GIVEN** a terminal whose title, link, directory, status message and screen each hold the word `secret`
- **WHEN** a program sends each query of the table of the replies
- **THEN** no reply holds that word

#### Scenario: The number of a mode is written anew

- **WHEN** a program sends `CSI ? 0001007 $ p`
- **THEN** the reply is `CSI ? 1007 ; 1 $ y`

### Requirement: Replies wait for the caller in order and within a limit

Replies are given in the order of their queries. At most 65,536 bytes of them wait for the caller. A reply that does not fit is dropped whole, and those that wait are kept.

#### Scenario: A flood of queries

- **WHEN** a program sends `CSI c` 100,000 times in one call
- **THEN** the caller gets at most 65,536 bytes, all of them whole replies

#### Scenario: Other queries came before the flood

- **WHEN** a program sends `CSI 5 n`, `CSI 6 n` and then `CSI c` 100,000 times in one call
- **THEN** the first reply is `CSI 0 n`, the second `CSI 1 ; 1 R`, and all others are those to `CSI c`

### Requirement: The title

`OSC 0 ; text ST` and `OSC 2 ; text ST` set the title that the caller reads. It has at most 1,024 bytes and is cut after the last whole character that fits. Control characters are taken out. A text that is not UTF-8 leaves the title as it was.

#### Scenario: Both sequences

- **WHEN** a program sends `OSC 0 ; one ST` and then `OSC 2 ; two ST`
- **THEN** the title is `one` after the first and `two` after the second

#### Scenario: A long title

- **WHEN** a program sets a title of 1,023 letters and `한`
- **THEN** the title is the 1,023 letters

#### Scenario: A title with a line feed

- **WHEN** a program sends `OSC 0 ; a`, a line feed and `b ST`
- **THEN** the title is `ab`

#### Scenario: A title that is not text

- **GIVEN** the title `one`
- **WHEN** a program sends `OSC 2 ;`, the byte `FF` and `ST`
- **THEN** the title is `one`

### Requirement: The working directory

`OSC 7 ; file://host/path ST` gives the caller the host and the path, with `%` sequences turned into the bytes they stand for. The engine compares and looks up neither. An address without a host, as `file:///path`, gives an empty host. An address of another kind, a `%` without two hexadecimal digits after it, a path that is longer than 1,024 bytes after the decoding, and a host or a path that is not UTF-8 or holds a control character leave the directory as it was.

#### Scenario: A folder with a Korean name

- **WHEN** a shell sends `OSC 7 ; file://mac.local/Users/a/%ED%95%9C%20b ST`
- **THEN** the caller reads the host `mac.local` and the path `/Users/a/한 b`

#### Scenario: A directory that is not taken

- **GIVEN** the directory `/tmp`
- **WHEN** a program sends `OSC 7` with `http://mac.local/a`, with a path of 1,025 bytes, with `file:///a%FF`, with `file:///tmp/a%0Ab`, with `file://mac%FF/a`, with `file://mac%0A/a` and with `file://mac.local/Users/a/100%`
- **THEN** the directory is `/tmp` after each

#### Scenario: A path that is longer before the decoding

- **WHEN** a shell sends `OSC 7 ; file:///`, 511 times `%C3%A9`, `a` and `ST`
- **THEN** the caller reads the path of 1,024 bytes that is `/`, 511 times `é` and `a`

#### Scenario: An address without a host

- **WHEN** a shell sends `OSC 7 ; file:///Users/a/b ST`
- **THEN** the caller reads an empty host and the path `/Users/a/b`

#### Scenario: A folder of another computer

- **WHEN** a shell sends `OSC 7 ; file://elsewhere.example/no/such ST`, and neither the host nor the folder is known to this computer
- **THEN** the caller reads the host `elsewhere.example` and the path `/no/such`, and the engine made no call to the network or to a file

### Requirement: The clipboard is written and never read

`OSC 52 ; c ; data ST` hands the text of the data, which is base64 of UTF-8 with or without its padding, to the caller, and so does an empty first part. Control characters in the data are taken out before the data are decoded. Another first part, `?`, empty data, data that do not decode to UTF-8 and data that give a text of more than 1,000,000 bytes have no effect, and leave a text that waits for the caller as it is. Of several texts that wait for the caller, the last one is kept.

#### Scenario: A program copies

- **WHEN** a program sends `OSC 52 ; c ; 7ZWc ST` or `OSC 52 ; ; 7ZWc ST`
- **THEN** the caller gets the text `한`

#### Scenario: The padding is left out

- **WHEN** a program sends `OSC 52 ; c ; YQ ST`
- **THEN** the caller gets the text `a`

#### Scenario: A program copies twice

- **WHEN** a program sends `OSC 52 ; c ; 7ZWc ST` and `OSC 52 ; c ; YQ== ST`, and the caller then reads
- **THEN** it gets the text `a` alone

#### Scenario: Nothing is copied

- **WHEN** a program sends `OSC 52 ; p ; 7ZWc ST`, `OSC 52 ; s ; 7ZWc ST`, `OSC 52 ; pc ; 7ZWc ST`, `OSC 52 ; c ; ? ST`, `OSC 52 ; c ; ST`, `OSC 52 ; c ; *** ST`, `OSC 52 ; c ; /w== ST`, whose data are the byte `FF`, and an `OSC 52 ; c ;` whose data give a text of 1,000,001 bytes
- **THEN** the caller gets nothing

#### Scenario: What copies nothing leaves the text that waits

- **WHEN** a program sends `OSC 52 ; c ; 7ZWc ST`, and then each sequence of the scenario "Nothing is copied"
- **THEN** the caller gets `한`

#### Scenario: The data are wrapped

- **WHEN** a program sends `OSC 52 ; c ; 7Z`, a carriage return, a line feed and `Wc ST`
- **THEN** the caller gets `한`

### Requirement: The bell

A `BEL` outside a string is told to the caller. Any number of them between two reads are told as one.

#### Scenario: Many bells

- **WHEN** a program sends 1,000 `BEL` in one call
- **THEN** the caller is told of one bell

### Requirement: The modes that input depends on are told

The engine keeps these modes and gives them with each read. It encodes no key and no movement of the mouse.

| Mode | Sequence | In a new terminal |
| --- | --- | --- |
| Cursor keys send the application form | `CSI ? 1 h` | off |
| The keypad sends the application form | `ESC =`, `CSI ? 66 h`, and `ESC >` for off | off |
| The mouse reports presses, also drags, or all motion | `CSI ? 1000 h`, `1002`, `1003`; one ends the other, and any of them with `l` ends the one in force | none |
| The mouse reports in the SGR form | `CSI ? 1006 h` | off |
| The wheel sends cursor keys on the alternate screen | `CSI ? 1007 h` | on |
| Focus is reported | `CSI ? 1004 h` | off |
| A paste is marked | `CSI ? 2004 h` | off |
| The level of `modifyOtherKeys`, 0 or 2 | `CSI > 4 ; 2 m` for level 2, and `CSI > 4 m` with another level or none for level 0 | level 0 |
| The cursor is shown, and its shape and blinking | `CSI ? 25 h`, `CSI n SP q`, `CSI ? 12 h` | shown, the default shape of the viewer |

#### Scenario: Each mode

- **WHEN** each mode of the table is changed from its value in a new terminal and then changed back
- **THEN** a read gives the changed value and then the one of the column for a new terminal

#### Scenario: One kind of mouse report replaces another

- **WHEN** a program sends `CSI ? 1003 h`, `CSI ? 1000 h` and `CSI ? 1000 l`
- **THEN** a read gives presses after the second, and none after the third

#### Scenario: A program takes back another kind than it set

- **WHEN** a program sends `CSI ? 1003 h` and then `CSI ? 1000 l` or `CSI ? 1002 l`
- **THEN** a read gives none

#### Scenario: Modes are set and nothing is encoded

- **WHEN** a program sets each mode of the table
- **THEN** the caller gets the modes with its next read, and no byte for the program

#### Scenario: A level of modifyOtherKeys that is not kept

- **WHEN** a program sends `CSI > 4 ; 2 m` and then `CSI > 4 ; 1 m`
- **THEN** a read gives level 2 after the first, and level 0 after the second

### Requirement: The keyboard flags of a program are kept in a stack

`CSI > flags u` puts the keyboard flags 0 to 31 of the kitty protocol on a stack, `CSI < n u` takes entries off, and `CSI = flags ; way u` changes those in force: it replaces them for 1 and without a way, adds for 2 and takes away for 3, and makes an entry when the stack is empty. Flags above 31 have no effect. The main and the alternate screen have a stack each, of 8 entries, and that of the alternate screen is empty each time that screen is entered. A ninth entry drops the oldest, and taking off more than there are leaves none, with the flags 0.

#### Scenario: A program sets and takes back

- **WHEN** a program sends `CSI > 1 u`, `CSI = 2 ; 2 u`, `CSI = 1 ; 3 u`, `CSI = 8 ; 1 u` and `CSI < u`
- **THEN** the flags are 1, then 3, then 2, then 8, then 0

#### Scenario: The flags are changed without a way

- **WHEN** a program sends `CSI > 3 u` and then `CSI = 4 u`
- **THEN** the flags are 3, then 4

#### Scenario: The flags are changed on an empty stack

- **WHEN** a program sends `CSI = 5 ; 1 u` and then `CSI < u` in a new terminal
- **THEN** the flags are 5, then 0

#### Scenario: Flags above 31

- **WHEN** a program sends `CSI > 31 u`, `CSI > 32 u`, `CSI = 32 u` and `CSI < u`
- **THEN** the flags are 31 after each of the first three, and 0 after the last

#### Scenario: Two screens

- **GIVEN** the flags 1 on the main screen
- **WHEN** a program enters the alternate screen, sends `CSI > 15 u` and leaves it
- **THEN** the flags are 15 there and 1 after it

#### Scenario: More entries than there is room for

- **WHEN** a program puts the flags 1 to 9 on the stack and takes 8 entries off
- **THEN** the flags are 0
- **AND** they are 0 after `CSI < 5 u`

#### Scenario: The oldest entry goes

- **WHEN** a program puts the flags 1 to 9 on the stack and then takes 7 entries off
- **THEN** the flags are 9 before and 2 after it

#### Scenario: Another program enters the alternate screen

- **GIVEN** a program that entered the alternate screen, sent `CSI > 15 u` and left it without `CSI < u`
- **WHEN** another program enters the alternate screen
- **THEN** the flags are 0

### Requirement: A command that ended leaves its input modes behind

At the first `OSC 133 ; D` or `OSC 133 ; A` after an `OSC 133 ; C`, what only a running program holds goes back. The keyboard stack of the main screen, `modifyOtherKeys`, the modes of the mouse, its SGR form among them, of the wheel, of focus and of a paste, the forms of the cursor keys and of the keypad, and whether the cursor is shown become what they were at that `C`. An alternate screen that was entered since then is left as by the `l` of the sequence that entered it, and a held picture ends. Without these marks they stay as the command left them, until a program or a reset changes them or the program of the terminal ends.

#### Scenario: An agent in the drawer is killed

- **GIVEN** a shell with marks in which a command set the keyboard flags 1, the level 2 of `modifyOtherKeys`, the mouse to all motion in the SGR form, the report of focus, the marking of a paste and the application forms of the cursor keys and of the keypad, and sent `CSI ? 1007 l`
- **WHEN** the command is killed, and the shell marks its next prompt
- **THEN** each of these is as it was before the command

#### Scenario: The shell itself uses the flags

- **GIVEN** a shell that has the flags 5 when it sends `OSC 133 ; C`
- **WHEN** a command sets others and the shell sends `OSC 133 ; D`
- **THEN** the flags are 5

#### Scenario: The shell sends no mark

- **GIVEN** a shell without marks in which a command set the keyboard flags 1
- **WHEN** the command is killed, and the shell writes its next prompt
- **THEN** the flags are 1

#### Scenario: A full-screen command is killed in a picture

- **GIVEN** a shell with marks and the text `before` on the main screen, and a command that sent `CSI ? 1049 h`, `CSI > 15 u`, `CSI ? 25 l` and `CSI ? 2026 h`
- **WHEN** the command is killed, and the shell sends `OSC 133 ; D ST`, `OSC 133 ; A ST` and `$`
- **THEN** a read gives the main screen with `before` and `$`, a shown cursor and the keyboard flags 0

#### Scenario: The shell sets a mode after the end of a command

- **WHEN** a shell sends `OSC 133 ; C ST`, `OSC 133 ; D ST`, `CSI > 1 u` and `OSC 133 ; A ST`
- **THEN** the flags are 1

### Requirement: The end of the program puts the input modes back

When the caller says that the program of the terminal ended, what only a running program holds goes back. The keyboard stacks of both screens, the level of `modifyOtherKeys`, the forms of the cursor keys and of the keypad, and the modes of the mouse, of the wheel, of focus and of a paste become those of a new terminal, and a hidden cursor is shown. The alternate screen is left as by the `l` of the sequence that entered it, and a held picture ends. The text of the main screen and the history stay, and so does the cursor apart from what leaving the alternate screen does to it.

#### Scenario: An agent ends without taking its modes back

- **GIVEN** a program that set the keyboard flags 1 on both screens, the level 2 of `modifyOtherKeys`, the application forms of the cursor keys and of the keypad, the mouse to all motion in the SGR form, the report of focus and the marking of a paste, that sent `CSI ? 1007 l`, and that wrote `bye`
- **WHEN** the caller says that the program ended, and reads
- **THEN** each of these modes is as in a new terminal, the screen shows `bye`, and the history and the place of the cursor are as before

#### Scenario: A full-screen program ends without leaving its screen

- **GIVEN** a main screen with text, the cursor in row 5 and a history, and a program that sent `CSI ? 1049 h` and `CSI ? 25 l` and wrote 100 rows
- **WHEN** the caller says that the program ended, and reads
- **THEN** it gets the main screen with its text and a shown cursor in row 5, and the history is as before

#### Scenario: A program ends in the middle of a picture

- **GIVEN** a program that sent `CSI ? 2026 h` and wrote `error`
- **WHEN** the caller says that the program ended, and reads
- **THEN** it gets `error`

### Requirement: The status that a program reports is kept as records

`OSC 7501 ; key=value : … ST` puts a record in the place of the one with the same `id`, or of the main record without an `id`. A record has a state (`idle`, `working`, `done`, `blocked` or `error`), and `kind`, `progress`, `app`, `title` and `msg` where they were given. A change of the screen in use leaves the records.

#### Scenario: An agent waits for a permission

- **WHEN** a program sends `OSC 7501 ; state=blocked:kind=permission:app=claude-code:msg=7ZWc ST`
- **THEN** the main record is `blocked` with the kind `permission`, the app `claude-code` and the message `한`

#### Scenario: The next report leaves something out

- **GIVEN** that record
- **WHEN** the program sends `OSC 7501 ; state=working ST`
- **THEN** the main record is `working` without a kind, an app and a message

#### Scenario: The screen in use changes

- **GIVEN** a main record that is `working`
- **WHEN** the program enters the alternate screen and leaves it
- **THEN** the main record is as before each time

#### Scenario: Each state with its further values

- **WHEN** a program reports each of the states `idle`, `working`, `done`, `blocked` and `error` with `title=7ZWc`, and `working` also with `progress=40`
- **THEN** the main record has the state that was reported and the title `한` each time, and the progress 40 while it is `working` and none otherwise

#### Scenario: A record with an id is reported twice

- **GIVEN** a main record that is `idle`
- **WHEN** a program sends `OSC 7501 ; state=working:id=a ST` and `OSC 7501 ; state=done:id=a ST`
- **THEN** there are two records, the main one is `idle`, and `a` is `done`

### Requirement: A record without an app has that of the record above it

An `id` with `/` names a child of the part before it, and a record without an `app` has that of the nearest record above it. When the record above goes and this one stays, it keeps the app that it had.

#### Scenario: A child of the agent reports

- **GIVEN** a main record with the state `working` and the app `claude-code`
- **WHEN** the program sends `OSC 7501 ; state=blocked:id=task/1 ST`
- **THEN** there are two records, and the second has the app `claude-code`

#### Scenario: The nearest record has an app of its own

- **GIVEN** a main record with the app `claude-code` and a record `task` with the app `codex`
- **WHEN** the program sends `OSC 7501 ; state=working:id=task/1 ST`
- **THEN** the record `task/1` has the app `codex`

#### Scenario: The record above goes

- **GIVEN** a main record that is `working` with the app `claude-code`, and a record `a` that is `error` and was reported without an app
- **WHEN** the caller says that the program ended
- **THEN** `a` alone is left, with the app `claude-code`

### Requirement: The caller gets every status record

The caller gets all records that the terminal keeps, each with its `id`. The engine counts the reports that it takes, those with the state `clear` among them. The count only rises and goes on after a reset, and the engine gives with each record the count at its last report and the count at which the record got its present state. Which record the row of a tab shows is in the spec `tabs`.

#### Scenario: Several records

- **GIVEN** a main record that is `working`, and the records `a` and `b` that were then reported as `blocked` in this order
- **WHEN** the caller reads the records
- **THEN** it gets the three, and the count at the last report is highest for `b` and lowest for the main record

#### Scenario: The same state is reported again

- **GIVEN** a main record that is `done`
- **WHEN** the program reports `done` with another message
- **THEN** the count at the last report is higher than before, and the count of the present state is the same

#### Scenario: Another state came in between

- **GIVEN** a main record that is `done`, and a caller that read it
- **WHEN** the program reports `working` and `done` in one call, and the caller reads again
- **THEN** the record is `done`, and the count of the present state is higher than before

#### Scenario: A report is dropped

- **GIVEN** a main record that is `working`
- **WHEN** the program sends `OSC 7501 ; state=paused ST` and then reports `working` again
- **THEN** the count at the last report is higher by one than before

#### Scenario: A report clears a record in between

- **GIVEN** a main record that is `working`, and a record `a` that was reported after it
- **WHEN** the program sends `OSC 7501 ; state=clear:id=a ST` and then reports `working` again
- **THEN** the count at the last report of the main record is higher by two than that of `a` was

#### Scenario: The terminal is reset in between

- **GIVEN** a main record that is `done`, and a caller that read it
- **WHEN** the program sends `ESC c` and reports `done`, and the caller reads again
- **THEN** both counts of the record are higher than before

### Requirement: What a status report may leave open

Around a key and a value, spaces are taken off. A pair without `=`, with an unknown key or with a sign outside `A-Za-z0-9_.,+/=-` in its value is skipped, apart from such a sign in `id`, `msg` or `title`, for which the whole report is dropped, and of a key that comes twice the last one counts. A `kind` without `blocked`, a `progress` without `working` or `blocked`, and an unknown `kind`, a `progress` that is not 0 to 100 and an `app` that is not 1 to 32 signs of `A-Za-z0-9_.+-` count as not given.

#### Scenario: Pairs that say nothing

- **WHEN** a program sends `OSC 7501 ; state=idle:state=working:color=red:x:app=a!b:progress=101:kind=auth ST`
- **THEN** the main record is `working` without an app, a progress and a kind

#### Scenario: Spaces around a key and a value

- **WHEN** a program sends an `OSC 7501` with `state=working:app=codex` and a space on both sides of each word
- **THEN** the main record is `working` with the app `codex`

#### Scenario: Values that do not fit

- **WHEN** a program sends `OSC 7501 ; state=done:progress=50 ST`, or `state=blocked:kind=other` with an `app` of 33 letters
- **THEN** the main record is `done` without a progress, or `blocked` without a kind and an app

### Requirement: A faulty status report changes nothing

A report with a sign outside `A-Za-z0-9_.,+/=-` in the value of its `id`, `msg` or `title` is dropped whole, also when the key comes again with a sound value, so that it never lands on another record. A report is also dropped whole when it has no `state` or an unknown one, when its `id` is not 1 to 8 parts of 1 to 32 signs of `A-Za-z0-9_.+-` with `/` between them, or passes 128 bytes, when a key passes 16 bytes, when `msg` passes 2,732 bytes or `title` 256 as they are sent, and when one of these two is not base64 of UTF-8 or holds a control character.

#### Scenario: Each fault

- **GIVEN** a main record with the state `working`
- **WHEN** a report with each of these faults is sent, among them `state=paused`, `state=done:id=a//b` and a `msg` with a line feed in it
- **THEN** the records are as before after each

#### Scenario: A sign that is not allowed in an id, a message or a title

- **GIVEN** a main record that is `working`, and no other record
- **WHEN** a program sends `OSC 7501 ; state=done:id=a!b ST`, `OSC 7501 ; state=done:msg=7Z*Wc ST` and `OSC 7501 ; state=done:title=7Z*Wc ST`
- **THEN** the main record is `working` after each, and there is no other record

#### Scenario: A sound value follows the faulty one

- **GIVEN** a main record that is `working`, and no other record
- **WHEN** a program sends `OSC 7501 ; state=done:id=a!b:id=a ST`, `OSC 7501 ; state=done:msg=7Z*Wc:msg=7ZWc ST` and `OSC 7501 ; state=done:title=7Z*Wc:title=7ZWc ST`
- **THEN** the main record is `working` after each, and there is no other record

### Requirement: A program takes its status back

A report with the state `clear` takes away its record and those whose `id` begins with that `id` and `/`, and without an `id` every record.

#### Scenario: A part of the records is cleared

- **GIVEN** the records main, `a`, `a/b` and `ab`
- **WHEN** a program sends `OSC 7501 ; state=clear:id=a ST`
- **THEN** main and `ab` are left

#### Scenario: All are cleared

- **GIVEN** the same records
- **WHEN** a program sends `OSC 7501 ; state=clear ST`
- **THEN** there is no record

### Requirement: The status of a program ends with it

When the caller says that the program of the terminal ended, and at `OSC 133 ; A`, the records that are `idle`, `working` or `blocked` go, and `done` and `error` stay. Without a mark, the records of a command that a shell ran stay until a report or a reset takes them away or the program of the terminal ends.

#### Scenario: The program of the terminal ended

- **GIVEN** a main record that is `done`, and the records `a`, `b`, `c` and `d` that are `error`, `idle`, `working` and `blocked`
- **WHEN** the caller says that the program ended
- **THEN** the main record and `a` are left

#### Scenario: A shell marks its next prompt

- **GIVEN** a shell in which an agent that reported `working` was killed
- **WHEN** the shell sends `OSC 133 ; A ST`
- **THEN** there is no record

#### Scenario: Records in every state at the next prompt

- **GIVEN** a main record that is `done`, and the records `a`, `b`, `c` and `d` that are `error`, `idle`, `working` and `blocked`
- **WHEN** the shell sends `OSC 133 ; A ST`
- **THEN** the main record and `a` are left

#### Scenario: The shell sends no mark

- **GIVEN** the same shell
- **WHEN** it writes its next prompt without a mark
- **THEN** the main record is `working`

### Requirement: A terminal keeps 64 status records

A report that would make a sixty-fifth record takes away the one that was reported longest ago.

#### Scenario: One record too many

- **GIVEN** 64 records of which `a` was reported first, and `a` was then reported again
- **WHEN** a report with a new `id` comes
- **THEN** there are 64 records, `a` is there, and the one that was reported second is gone

### Requirement: The whole state can be written down and read back

The engine gives its whole state as bytes that begin with the version of their form: both screens, the history, the modes, the stacks, the records, the sequence number, a hold, what waits for the caller, and a sequence or a character that had only partly arrived. An engine that is made from them answers each read and each later byte as the first one would. An engine reads its own form and each earlier one.

#### Scenario: In the middle of everything

- **GIVEN** a recording of a program that sets modes and keyboard flags on both screens, holds its pictures, reports a status, copies a text and rings the bell, cut at each of 1,000 places, inside sequences, characters and held pictures too
- **WHEN** the state is written at the cut, with the replies, the text and the bell that the caller did not take yet, and read by another engine, and both are read, get the rest of the recording and are read again
- **THEN** both give the same screen, history, cursor, modes, keyboard flags, numbers, status records, replies, copied text and bell each time

#### Scenario: The version comes first

- **WHEN** the states of a new terminal and of a used one of another size are written
- **THEN** both begin with the same bytes, and these are the version of the form

#### Scenario: A stored state of each form

- **GIVEN** the states that the repository keeps, one of each form up to the present one, that of the first form from a terminal of 2 columns and 1 row in which a program wrote `a`
- **WHEN** an engine reads each of them
- **THEN** it answers each read as a terminal of the same size that got the same output

#### Scenario: A state at its limits

- **GIVEN** a terminal whose history holds 10,000 lines, with a status whose title has 192 bytes and whose message has 2,049 bytes, and a copied text of 1,000,000 bytes that waits for the caller
- **WHEN** its state is written and read by another engine
- **THEN** the second engine is made, and answers each read as the first

### Requirement: The written state of a terminal has a ceiling

The written state of a terminal of at most 200 columns and 50 rows takes at most 16,777,216 bytes, and that of a larger one, up to 1,000 columns and 500 rows, at most 201,326,592 bytes, whatever bytes the terminal got.

#### Scenario: Output that is made to cost memory

- **WHEN** a terminal of 200 columns and 50 rows gets the output that the requirement on the memory of a terminal names, and its state is written after each kind
- **THEN** no written state is larger than 16,777,216 bytes

#### Scenario: The largest terminal

- **WHEN** a terminal of 1,000 columns and 500 rows gets the same output on its main and on its alternate screen, and its state is written after each kind
- **THEN** no written state is larger than 201,326,592 bytes

### Requirement: A state that cannot be read is refused

Bytes with a later form, bytes that are cut off, bytes that break a rule of this spec and bytes that hold or reserve more than output can make an engine hold give `state-not-read` and no engine.

The read does not check the following, and a state that differs in one of them alone from one that output makes is read: that a waiting reply is one that the engine sends, that the cells of a character agree with its width, that the code points of a cell are one character, that both halves of a wide character have one look, the mark, the parameters and the intermediate bytes of an open sequence, that the cursor is within the margins while origin mode is set, that no prompt is on the alternate screen, that a marked prompt has no more rows in the history than the history holds, that the alternate screen is empty while the main one is in use, that the last row of a screen does not go on, that a cursor is saved when the entry of the alternate screen says so, and that a held picture agrees with the numbering and the rows of the history. The engine that is made from such a state keeps every limit of this spec with each later byte.

#### Scenario: A later form

- **WHEN** an engine reads a state whose version is one above its own
- **THEN** it gives `state-not-read` and no engine

#### Scenario: A state that is cut off

- **WHEN** a written state is cut off before each one of its bytes in turn and read
- **THEN** each read gives `state-not-read` and no engine

#### Scenario: A state that breaks a rule

- **WHEN** an engine reads states that are whole and of its own form, one for each rule on what a state holds that is no limit, each breaking that rule alone: the fewest columns, the cursor, the one that was left on the main screen and the margins, a wrap that is pending in another column than the last or while the wrap is off, a value that is none of its kind, the numbers of the changes, the marked prompt, the halves of a wide character, an empty cell, a row that ends hard, the last character, the numbers of the looks, a look or a link that there is not, a link that comes twice or has no address, the places, the rows, the text and the cells of the lines of the history, a line that goes on, a held picture and its rows, a character and a string that arrived in part, the start of a path, an empty copied text, the signs of an `id` and of an app, a kind and a progress in a state that has none, the order and the counts of the records, an `id` that two records have, an app that is not that of the record above, a text that is not UTF-8, and a control character in a cell, in a line of the history, in a link, in an open string, in the title, in the directory or in a record
- **THEN** each read gives `state-not-read` and no engine

#### Scenario: A state that holds more than output can make

- **WHEN** an engine reads states that are whole and of its own form, one for each limit on what output can make a terminal hold, each with one more than that limit: the columns and the rows, the cells of a row, the end of the margins, the place of the saved cursor, the lines of the history, the places that are reserved for them, the bytes of the history and those before its oldest line, the cells and the bytes of one line, the code points of a character, the looks, the links, their bytes together and those of one address and of one `id`, the waiting replies, the bytes of an open clipboard, of another open OSC and of an open DCS, the parameters and the intermediate bytes of a sequence, each with the one that was too many, the title, the path of the directory and the path with its host, the status records, the bytes and the parts of their `id` and the signs of a part, their app, progress, title and message, the keyboard stack of each screen and the one from the start of a command, the keyboard flags, and the copied text
- **THEN** each read gives `state-not-read` and no engine

#### Scenario: A state that differs in what is not checked

- **WHEN** an engine reads states that are whole and of its own form, one or more for each thing that the read does not check, each of which differs from a state that output makes in that thing alone, and each engine that is made then gets output that moves the cursor, writes characters, scrolls, answers a request and changes the screen in use
- **THEN** each state is read, and each engine keeps every limit of this spec after each part of that output

#### Scenario: A damaged state

- **WHEN** a written state is changed in each one of its bytes in turn and read
- **THEN** each read gives `state-not-read` or an engine for which the conditions of the requirement on every stream hold

### Requirement: The memory of a terminal has a ceiling

A terminal of at most 200 columns and 50 rows takes at most 16,777,216 bytes of memory, and a larger one, up to 1,000 columns and 500 rows, at most 201,326,592 bytes, whatever bytes it gets.

#### Scenario: Output that is made to cost memory

- **WHEN** a terminal of 200 columns and 50 rows gets, one after the other, 100 MB each of long lines, of characters with 16 code points, of new colors, of new links, of status records and of open strings
- **THEN** the memory that it holds never passes 16,777,216 bytes

#### Scenario: The largest terminal

- **WHEN** a terminal of 1,000 columns and 500 rows gets the same output on its main and on its alternate screen
- **THEN** the memory that it holds never passes 201,326,592 bytes

### Requirement: A size without memory for it is refused

When the system gives the engine no memory, a new terminal and a change of the size are refused with `no-memory`, and an existing terminal keeps its size and its screen.

#### Scenario: A new terminal

- **GIVEN** a system that gives no more memory
- **WHEN** the caller asks for a new terminal
- **THEN** it gets `no-memory` and no terminal

#### Scenario: A change of the size

- **GIVEN** a system that gives no more memory
- **WHEN** the caller asks for more columns
- **THEN** it gets `no-memory`, and the terminal is as before

### Requirement: A want of memory ends nothing

When the system gives the engine no memory while bytes are taken, the oldest lines of the history go to make room, and when that is not enough, what needed the memory is dropped: the line, the look, the string, the held picture, or the further code points of a character. The caller is told that something was dropped.

#### Scenario: The history makes room

- **GIVEN** a main screen with a history of 1,000 lines, and a system that gives no more memory than the engine gave back
- **WHEN** a program writes 100 lines
- **THEN** these lines are there in order, and the lines that are missing are the oldest of the history

#### Scenario: Each request for memory fails in turn

- **WHEN** a recording is given again and again, and each time the memory that the system gives ends at another request of the engine
- **THEN** each call returns, each cell has the same first code point as without a failure, and the caller is told each time something was dropped

#### Scenario: What needed the memory is dropped and no more

- **GIVEN** a system that gives no more memory, and a terminal without a history
- **WHEN** a program scrolls a row out, writes `a` in a new look, sends a title, sends `CSI ? 2026 h` and changes a row, and writes `e` with U+0301, each to such a terminal
- **THEN** the row is not in the history, `a` has the default look, the title is as before, the present row is read at once, and `e` stands without the mark
- **AND** each time the rest of the terminal is as with memory, and the caller is told that something was dropped

### Requirement: Every other call without memory gives an error

A read of the screen, of the history or of the records, the writing of the state and the reading of a state that lack memory give `no-memory`, and an engine that was there is as before the call. The process that uses the engine goes on.

#### Scenario: A read lacks memory

- **GIVEN** a terminal with text and a history, and a system that gives no more memory
- **WHEN** the caller reads the screen and the history, and writes the state
- **THEN** each call gives `no-memory`, and the same calls give the text and the history when there is memory again

#### Scenario: A state is read back without memory

- **GIVEN** a sound state that was written, and a system that gives no more memory
- **WHEN** an engine reads that state
- **THEN** it gives `no-memory` and not `state-not-read`, and no engine

#### Scenario: Each request of these calls fails in turn

- **WHEN** each of these calls is made again and again, and each time another single request for memory fails
- **THEN** each call returns, with its result or with `no-memory`

### Requirement: The rules of the parser hold for every state and every byte

For each state of the parser and each of the 256 bytes there is exactly one next state and one action, and

- `ESC` leads to the beginning of a sequence from every state, and `CAN` and `SUB` to text;
- outside a string, a byte from `80` on leads to text, so that no such byte is taken for a control;
- a string takes effect at no other step than the one of its end.

#### Scenario: Every state and every byte

- **WHEN** each state is given each of the 256 bytes
- **THEN** the next state and the action keep the three rules

#### Scenario: A rule is broken

- **WHEN** one of the rules is changed in a copy, such as a `CAN` that stays in its string
- **THEN** the check of the rules refuses the copy

### Requirement: A digit never takes a parameter past its limit

For each value of a parameter and each digit the next value is at most 65,535 and not lower than the one before.

#### Scenario: Every value and every digit

- **WHEN** each value from 0 to 65,535 is given each of the 10 digits
- **THEN** the next value keeps the rule

#### Scenario: The limit is left out

- **WHEN** a digit passes 65,535 in a copy
- **THEN** the check of the rule refuses the copy

### Requirement: A movement ends on the screen from every place

For each place, each count and each size, a movement ends on the screen.

#### Scenario: Every place, every count and every size

- **WHEN** the rule is checked for each of them
- **THEN** no movement ends outside the screen

#### Scenario: The edge is missed by one

- **WHEN** a movement ends one column past the edge in a copy
- **THEN** the check of the rule refuses the copy

### Requirement: No order of changes and reads shows a wrong screen

In every order of written rows, scrolls, switches of the screen, changes of the size, beginnings and ends of a held picture, and reads of two callers,

- the rows that a caller has after a read are those of the state that the read stands for;
- a read during a held picture stands for the state at its beginning;
- the number that a caller gets never falls.

#### Scenario: Every order of a small terminal

- **WHEN** every order of these steps is tried on a terminal of 2 rows with 2 callers and 6 changes
- **THEN** the three rules hold after each step

#### Scenario: A safeguard is left out

- **WHEN** the number does not rise at the beginning of a held picture, or one mark of change is shared by both callers
- **THEN** there is an order in which a caller has a wrong row

### Requirement: No change of the size loses text

In every order of written characters, line feeds and changes of the size on the main screen, and of changes of the size while the alternate screen is in use, without an erasure and within the limits of the history, the text of the history and the screen together, joined at the soft ends, is the text that was written.

#### Scenario: Every order of a small terminal

- **WHEN** every order of up to 6 of these steps is tried with 2 to 4 columns, 1 to 3 rows and a character of two cells among the text
- **THEN** the rule holds after each step

#### Scenario: Orders with the alternate screen

- **WHEN** every order of up to 6 steps is tried in which the program also enters and leaves the alternate screen
- **THEN** the rule holds for the main screen and its history after each step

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

### Requirement: The history takes no more memory than that of the reference

For each recording on the main screen, repeated until 10,000 rows of 200 columns are saved, the history takes at most as many bytes of memory as that of the reference after it compressed all it can.

#### Scenario: Each recording on the main screen

- **WHEN** both hold the same 10,000 rows of a recording, the reference compressed all it can, and the memory of both is measured in the same way in one run
- **THEN** the bytes of the engine are at most those of the reference

### Requirement: The speed is measured against the reference

On the same computer and in the same run, the engine takes output that is heavy with color and the redraws of a full-screen program at least as fast as the reference, and large plain ASCII text at least half as fast. No other statement on its speed is made.

#### Scenario: Color and redraws

- **WHEN** both take, on one computer and in one run, 32 MiB of the recording of Claude Code on the main screen, and of the recordings of Claude Code and vim on the alternate screen
- **THEN** the best of 7 passes of the engine takes at most the processor time of the best of 7 passes of the reference, for each

#### Scenario: Plain text

- **WHEN** both take, on one computer and in one run, 32 MiB of lines of ASCII letters
- **THEN** the best of 7 passes of the engine takes at most twice the processor time of the best of 7 passes of the reference

#### Scenario: What the repository says of the speed

- **WHEN** the documents of the repository and the report of the measurement are read
- **THEN** they state no other result on the speed of the engine than those of the two measurements
