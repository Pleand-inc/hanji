## ADDED Requirements

### Requirement: Control edits a text field on Windows

While a text field of hanji has the keyboard on Windows, a key of the table does what stands beside it, and no program gets a byte of it. Another key with Control does in the field what it did without this requirement, and so does each of these keys where no text field has the keyboard: in a terminal its program gets it. On macOS no key of the table does what stands beside it here. What a field is, what a word is, and what a move does to a selection gives the requirement `Every text field of hanji takes the same keys` of the spec `window`.

| Pressed on Windows | Act in the field |
| --- | --- |
| Control with A, C, X, V or Z | that of `cmd` with the letter |
| Control with Y, Control and Shift with Z | that of `cmd+shift+z` |
| Control with Insert, Shift with Insert | that of `cmd+c`, and that of `cmd+v` |
| Control with the left arrow | moves the cursor back to the start of a word |
| Control with the right arrow | moves the cursor on to the start of the next word, and behind the last word to the end of the text |
| Control with Backspace, Control with Delete | deletes the selected part, and where no part is selected, what Control with the left or with the right arrow would pass |
| Control with Home, Control with End | moves the cursor to that side of the text |
| Control and Shift with an arrow to a side, Home or End | moves the cursor as Control with that key, and selects what it passes |

Control and Shift with A, C, X or V are `cmd` with that letter, and with Backspace or Delete `cmd` with that key. Delete with Shift does what Delete does, and the clipboard stays as it is. A syllable that is being composed is finished before one of these keys acts.

#### Scenario: The whole text is selected and written over

- **GIVEN** a find bar with `error` in its field
- **WHEN** the person presses A with Control and types `warn`
- **THEN** the field holds `warn`

#### Scenario: A text is carried from one field to another

- **WHEN** the person types `서랍` into the command palette, presses A and then X with Control, closes the palette, opens the field for the name of the shown tab, and presses V with Control
- **THEN** the field of the palette is empty after the second key, and the name that is being edited is `서랍`

#### Scenario: A part of the text is copied

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses the left arrow with Control and Shift, and C with Control
- **THEN** the clipboard holds `login`, and the field holds `fix the login`

#### Scenario: Words and sides

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses with Control the left arrow, Backspace, Home and Delete, one after the other
- **THEN** the field holds `fix login` after the second and `login` after the last

#### Scenario: On to the next word

- **GIVEN** a field that holds `fix the login` with the cursor at its start
- **WHEN** the person presses the right arrow with Control, then twice with Control and Shift, and types `a`
- **THEN** the cursor stands before `the` after the first, `the login` is selected after the third, and the field then holds `fix a`

#### Scenario: The sides with Shift

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses Home with Control and Shift, and types `a`
- **THEN** the field holds `a`

#### Scenario: The configuration binds the key

- **WHEN** `init.scm` binds `ctrl+a` to `new-tab`, and the person presses A with Control while the command palette is open, and again after it is closed
- **THEN** the text of the palette is selected and no tab opens at the first, and a tab opens at the second

#### Scenario: The key is held

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person holds the left arrow with Control until Windows has repeated it twice
- **THEN** the cursor stands before `fix`

#### Scenario: A terminal has the keyboard

- **WHEN** the tab runs a program that prints each byte that it reads, no text field is open, and the person presses with Control A, C, V, X, Z, Y, both arrows to a side, Backspace, Delete, Home, End and Insert, Insert with Shift, and with Control and Shift Z, both arrows to a side, Home and End
- **THEN** the program prints what it printed for each before this requirement, the bytes 1, 3, 22, 24, 26 and 25 for the letters among it

#### Scenario: A letter of AltGr

- **WHEN** the layout is Polish, and the person presses A with AltGr in a field that holds `b` with the cursor at its end
- **THEN** the field holds `bą`

#### Scenario: Each field

- **GIVEN** each of the five fields in turn, with `1234` in it, and a terminal behind it whose program prints each byte that it reads
- **WHEN** the person presses with Control A, C, X, Z, Y, Z and X, and then V
- **THEN** the clipboard holds `1234`, the field is empty after the third, the fifth and the seventh key, it holds `1234` after the fourth, the sixth and the last, and the program prints nothing

#### Scenario: The other keys and the program behind the field

- **GIVEN** the name of a tab that is being edited, with `fix the login` in it, and a terminal behind it whose program prints each byte that it reads
- **WHEN** the person presses with Control both arrows to a side, Backspace, Delete, Home, End and Insert, Insert with Shift, and with Control and Shift both arrows to a side, Home and End
- **THEN** the program prints nothing

#### Scenario: A move ends the selection

- **GIVEN** a field that holds `fix login` with the whole text selected
- **WHEN** the person presses with Control the left arrow, in other cases the right arrow, Home and End, and types `a`
- **THEN** the field holds `fix alogin`, and in the other cases `fix logina`, `afix login` and `fix logina`

#### Scenario: The keys of Insert

- **GIVEN** a field that holds `login` with the whole text selected
- **WHEN** the person presses Insert with Control, End, and Insert with Shift
- **THEN** the field holds `loginlogin`

#### Scenario: A selected part is deleted

- **GIVEN** a field that holds `fix the login`, with `the` selected
- **WHEN** the person presses Backspace with Control, and in another case Delete with Control
- **THEN** the field holds `fix ` and ` login` and nothing between them

#### Scenario: To the end

- **GIVEN** a field that holds `login` with the cursor at its start
- **WHEN** the person presses End with Control and types `a`, and in another case End with Control and Shift and types `a`
- **THEN** the field holds `logina`, and in the other case `a`

#### Scenario: Control and Shift go on being cmd

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses with Control and Shift A, C, X and V, then Backspace, then Z and Home with Control alone, and then Delete with Control and Shift
- **THEN** the clipboard holds `fix the login`, and the field is empty after X, holds `fix the login` after V, is empty after Backspace, and is empty after Delete

#### Scenario: Delete with Shift

- **GIVEN** a clipboard with `ls`, and a field that holds `fix the login`, with `login` selected
- **WHEN** the person presses Delete with Shift
- **THEN** the field holds `fix the `, and the clipboard holds `ls`

#### Scenario: What was taken back is done again

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, Z with Control, and Y with Control, and in another case Z with Control and Shift in the place of Y
- **THEN** the field holds `login` after the second key, and `logi` after the last in both cases

#### Scenario: A key that the table does not hold

- **WHEN** `init.scm` binds `ctrl+g` to `new-tab`, and the person presses G with Control while the command palette is open, and while the name of a tab is being edited
- **THEN** the palette closes and a tab opens, as without this requirement, and the name that is being edited stays as it is and no tab opens

#### Scenario: A syllable is being composed

- **GIVEN** the find bar on a Windows that types Korean, with `한` in its field that is still being composed
- **WHEN** the person presses A with Control, C with Control, and types `a`
- **THEN** the clipboard holds `한`, and the field `a`

#### Scenario: The keys on macOS

- **WHEN** the person presses on macOS with Control each key of the table, and Insert with Shift, while the find bar holds `서랍` after a Backspace that was taken back, and in another case with the whole text selected
- **THEN** the field holds `서랍` with the cursor where it was and what was selected, and the clipboard holds what it held

### Requirement: A sign that Unicode shows as text is drawn as text on Windows

Unicode gives some characters a form as text and one as an emoji. It names the form that such a character has by itself, and U+FE0E behind the character asks for the text and U+FE0F for the emoji. `hanji.exe` draws the form that is asked for, and the one that Unicode names where none is asked for: U+2699, U+2733 and U+23FA as text and U+2B50 as an emoji. A sign that has no form as an emoji, such as U+2717, is drawn as text. It does so in a label, in a text field and in a cell.

The form as text has the one colour of the text that it stands in. Its glyph is that of the family of the text, or of the first of the described families that has one, and where none of them has one that of Segoe UI Symbol. A character that is a part of an emoji of several, such as U+261D with a colour of the skin behind it, is drawn with the others as that emoji.

#### Scenario: The gear of the settings

- **WHEN** the window shows the line `설정` under the list of the tabs, in the light and in the dark look
- **THEN** each dot of the gear has the colour of the word `설정`, that of the ground or one between the two

#### Scenario: The signs of an agent

- **WHEN** a program writes U+23FA, U+2733, U+2714, U+2139 and U+26A0 in red, then U+2717 and U+273B, which have no form as an emoji, in red too, and the tab gets the title `✳ login`
- **THEN** each of the seven is drawn in red in its one cell, and the sign in the row of the tab in the colour of its name

#### Scenario: A text field

- **WHEN** the find bar holds U+2699, U+2B50 with U+FE0E, U+2B50, and U+2699 with U+FE0F
- **THEN** the first two are drawn in the colour of the text of the field, and the last two in the colours of their emoji

#### Scenario: An emoji

- **WHEN** a picture holds U+1F600, U+2B50, U+2699 with U+FE0F, U+25B6 with U+FE0F, U+261D with U+1F3FD, U+2764 with U+FE0F, U+200D and U+1F525, and `1` with U+FE0F and U+20E3, each once in a label and once in cells
- **THEN** each of them is drawn in the colours of its emoji, and U+2764 with the three characters behind it as one emoji and not as two beside each other

#### Scenario: An emoji that is asked for as text

- **WHEN** a picture holds U+2B50 with U+FE0E in a label and in a cell
- **THEN** both are drawn in the colour of their text

#### Scenario: The family of the text has the sign

- **WHEN** a cell holds U+25B6 in Cascadia Mono, which has a glyph for it, in another case the description names Consolas and then Cascadia Mono, of which only the second has one, and in a third case the cell holds U+2699, for which neither has one
- **THEN** it is drawn with the glyph of Cascadia Mono in the first two cases, and with that of Segoe UI Symbol in the third

#### Scenario: Two families have the sign

- **WHEN** the description names Cascadia Mono and then Segoe UI Symbol, in another case these two in the other order, and a cell holds U+25B6, for which both have a glyph
- **THEN** it is drawn with the glyph of the family that is named first, each time

#### Scenario: A letter and a digit

- **WHEN** a picture holds a label with `a1#`, and one with `a`, `1` and `#` each with U+FE0E behind it
- **THEN** the letters, digits and signs are drawn in the family of the label in both
