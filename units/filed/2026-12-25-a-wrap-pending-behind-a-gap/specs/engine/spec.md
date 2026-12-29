## MODIFIED Requirements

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

