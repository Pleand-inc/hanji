## MODIFIED Requirements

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
