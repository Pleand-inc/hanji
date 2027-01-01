## ADDED Requirements

### Requirement: Every text field of hanji takes the same keys

A key of the table does the same in each text field: that of the name of a tab, of the find bar and of the command palette, and those of the panel in which a computer is chosen, for the name of an organization and for a code. It does so also where the configuration binds the key, and no program gets a byte of it.

| Key | Act in the field |
| --- | --- |
| `cmd+a` | selects the whole text |
| `cmd+c` | copies the selected part, and does nothing where no part is selected |
| `cmd+x` | copies the selected part and deletes it, and does nothing where no part is selected |
| `cmd+v` | puts the first line of the text of the clipboard in the place of the selected part, which stays where the clipboard holds nothing to paste |
| `cmd+z` | takes back the last change, by the requirement `A text field takes back its changes` |
| `cmd+shift+z` | does again what was taken back, by the requirement `A text field does again what was taken back` |
| the left and the right arrow | move the cursor by a character, with `opt` by a word, with `cmd` to that side of the text |
| `home`, `end` | move the cursor to that side of the text |
| `shift` with an arrow, `home` or `end` | moves the cursor as without `shift`, and selects what it passes |
| Backspace, Delete | delete the selected part. Where no part is selected they delete the character before or behind the cursor, with `opt` up to where the word ends, with `cmd` up to that side of the text |

A move without `shift` leaves nothing selected: an arrow alone then stands at that side of what was selected, and each other move goes from the cursor. A move with `shift` while a part is selected moves the end at which the cursor stands, and the other end stays; after `cmd+a` the cursor stands at the end of the text. A word is one of the words that the rules of Unicode part a text into and that holds a letter or a digit, so the words of `src/main.rs` are `src` and `main.rs`.

#### Scenario: The name of a tab is selected whole

- **GIVEN** a tab named `로그인`, whose name is being edited with the cursor at its end and nothing selected
- **WHEN** the person presses `cmd+a` and types `결제`
- **THEN** the field holds `결제`

#### Scenario: The name of a tab is cut and pasted

- **GIVEN** a tab named `로그인`, whose name is being edited with the whole name selected
- **WHEN** the person presses `cmd+x`, types `a` and presses `cmd+v`
- **THEN** the field is empty after the first key and holds `a로그인` after the last, and the clipboard holds `로그인`

#### Scenario: Each field is selected, copied and pasted over

- **GIVEN** each of the five fields in turn, with `1234` in it and `ls` selected in the terminal behind it
- **WHEN** the person presses `cmd+a` and `cmd+c`, with `56` and a second line in the clipboard `cmd+a`, `cmd+v`, `cmd+a`, `cmd+x` and twice `cmd+z`, and then `cmd+shift+z`
- **THEN** the clipboard holds `1234` after the second key and `56` after the sixth, the field holds `56` after the fourth, nothing after the sixth, `56` after the seventh, `1234` after the eighth and `56` after the last, and no program got a byte

#### Scenario: Each field is moved through and deleted in

- **GIVEN** each of the five fields in turn, with `12 34` in it and the cursor at its end
- **WHEN** the person presses the left arrow with `opt`, the right arrow, `shift` with `end`, Backspace, `home`, Delete, the right arrow with `cmd`, and Backspace with `opt`
- **THEN** the field holds `12 3` after Backspace, `2 3` after Delete and `2 ` after the last, and no program got a byte

#### Scenario: Each field takes the other moves and deletions

- **GIVEN** each of the five fields in turn, with `12 34 56` in it and the cursor at its end, and a configuration that binds each of the keys with `cmd` or `opt` to `new-tab`
- **WHEN** the person presses the left arrow with `cmd`, the right arrow with `opt`, Delete with `opt`, `shift` with `opt` and the right arrow, the left arrow, `end`, `shift` with the left arrow, `shift` with `home`, the right arrow, the left arrow with `opt`, Backspace with `cmd`, and Delete with `cmd`
- **THEN** the cursor stands at the start and then behind `12`, the field holds `12 56`, ` 56` is selected, the cursor stands behind `12` and then at the end, `6` is selected and then the whole text, the cursor stands at the end and then before `56`, the field holds `56`, and it is empty
- **AND** no tab opens, and no program got a byte

#### Scenario: A picture is in the clipboard

- **GIVEN** each of the five fields in turn, with `1234` in it and the whole text selected, and a clipboard with a picture alone
- **WHEN** the person presses `cmd+v`
- **THEN** the field holds `1234`, and the whole text is selected

#### Scenario: Nothing is selected

- **GIVEN** a clipboard with `ls`, `error` selected in the terminal behind, and each of the five fields in turn with `1234` in it and nothing selected
- **WHEN** the person presses `cmd+c`, and then `cmd+x`
- **THEN** the field and the clipboard hold what they held

#### Scenario: The configuration binds the key

- **WHEN** `init.scm` binds `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z`, `cmd+shift+z`, `opt+left` and `opt+backspace` to `new-tab`, and the person presses each of them in each of the five fields in turn
- **THEN** each does in the field what the table says, and no tab opens

#### Scenario: The cursor and the deleting by words and to the sides

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses the left arrow with `opt`, `shift` with the left arrow and `opt`, Backspace, and Backspace with `cmd`
- **THEN** the cursor stands before `login`, `the ` is selected, the field holds `fix login`, and it holds `login`

#### Scenario: On by words, and to the sides with cmd

- **GIVEN** a field that holds `fix the login` with the cursor at its start
- **WHEN** the person presses the right arrow with `opt`, Delete with `opt`, the right arrow with `cmd`, the left arrow with `cmd`, and Delete with `cmd`
- **THEN** the cursor stands behind `fix`, the field holds `fix login`, the cursor stands at its end and then at its start, and the field is empty

#### Scenario: One character at a time

- **GIVEN** a field that holds `한글ab` with the cursor at its end
- **WHEN** the person presses the left arrow, Backspace, the left arrow, the right arrow, `shift` with the left arrow, and Delete, and Delete once more
- **THEN** the field holds `한글b` after the second key, `글` is selected after the fifth, and the field holds `한b` after the sixth and `한` after the last

#### Scenario: A selection grows and shrinks

- **GIVEN** a field that holds `login` with the cursor behind `lo`
- **WHEN** the person presses `shift` with the right arrow twice, `shift` with the left arrow, and `shift` with `home`
- **THEN** `g`, `gi`, `g` and `lo` are selected, one after the other

#### Scenario: A selection of everything is made smaller

- **WHEN** the person presses `cmd+a` in a field that holds `login`, and `shift` with the left arrow
- **THEN** `logi` is selected

#### Scenario: A selected part is deleted whole

- **GIVEN** a field that holds `fix the login`, with `th` selected
- **WHEN** the person presses Backspace with `opt`, in other cases Backspace with `cmd`, Delete with `opt` and Delete with `cmd`
- **THEN** the field holds `fix e login` in each case

#### Scenario: Shift selects to a side

- **GIVEN** a field that holds `fix login` with the cursor behind `fix`
- **WHEN** the person presses `shift` and `cmd` with the right arrow, in other cases `shift` and `cmd` with the left arrow, `shift` with `home`, and `shift` with `opt` and the right arrow
- **THEN** ` login` is selected, and in the other cases `fix`, `fix` and ` login`

#### Scenario: Home and End

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses `home`, types `a`, presses `shift` with `end`, types `b`, presses `home` and `end`, and types `c`
- **THEN** the field holds `abc`

#### Scenario: A move ends the selection

- **GIVEN** the name `fix login` that is being edited, with the whole name selected
- **WHEN** the person presses the left arrow and types `a`, in other cases the right arrow, `home`, `end`, and the left arrow with `opt`
- **THEN** the field holds `afix login`, and in the other cases `fix logina`, `afix login`, `fix logina` and `fix alogin`

#### Scenario: The signs between words

- **GIVEN** a field that holds `src/main.rs` with the cursor at its end
- **WHEN** the person presses Backspace with `opt`, and once more
- **THEN** the field holds `src/` after the first and nothing after the second

### Requirement: The cursor of a text field is drawn at the end of the selected part that moves

While a part of the text is selected, the cursor is drawn at the end of that part which the next move with `shift` moves: before the part when the person selected it towards the start of the text, and behind it when they selected it towards the end, and after `cmd+a`. Of a text that is longer than its field the part with this end is shown.

#### Scenario: A word is selected back

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses `shift` with `opt` and the left arrow
- **THEN** `login` is selected, and the cursor is drawn before its `l`

#### Scenario: The other end is passed

- **GIVEN** a field that holds `login` with the cursor behind `lo`
- **WHEN** the person presses `shift` with the right arrow twice, and then `shift` with `home`
- **THEN** the cursor is drawn behind `gi` after the second key, and before `lo` after the last

#### Scenario: Everything is selected

- **WHEN** the person presses `cmd+a` in a field that holds `login`, and then `shift` with the left arrow
- **THEN** the cursor is drawn behind the `n` after the first, and behind the `i` after the second

#### Scenario: A text that is longer than its field

- **GIVEN** a field that holds a text of three times its width, with the cursor at its end
- **WHEN** the person presses `shift` with `home`, and then `cmd+a`
- **THEN** the field shows the start of the text with the cursor before the first letter after the first, and the end of the text with the cursor behind the last letter after the second

#### Scenario: The cursor of each field

- **WHEN** the person types `12` and presses `shift` with the left arrow in the field for the name of a tab, and in other cases in the find bar, in the command palette, and in the fields of the panel for the name of an organization and for a code
- **THEN** the cursor is drawn each time between `1` and `2`

### Requirement: The cursor of a text field is one point wide

The cursor of a text field begins on the pixel in which the letter before it ends, and is one point wide. Where a point is no whole number of pixels, the cursor is as wide as the whole pixels in it.

#### Scenario: A thin letter behind the cursor

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses `shift` with `opt` and the left arrow
- **THEN** the whole stroke of the `l` is seen behind the cursor

#### Scenario: The start of the text

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses `home`
- **THEN** the cursor stands at the left edge of the field, and the whole stroke of the `l` is seen behind it

#### Scenario: Between two thin letters

- **GIVEN** a field that holds `il` with the cursor at its end
- **WHEN** the person presses the left arrow
- **THEN** the whole stroke of the `i` is seen before the cursor, and the whole stroke of the `l` behind it

#### Scenario: The scale of the screen

- **WHEN** a field is drawn on a screen of Windows at 100, 150, 200 and 250 percent
- **THEN** its cursor is 1, 1, 2 and 2 pixels wide

### Requirement: The selected part of a text field has the colour of the selection

The selected part of each text field of hanji stands on the colour that the look gives the selection in a terminal. That holds for the two fields of the panel in which a computer is chosen too, whose other colours are mixed from the text and the background.

#### Scenario: A part of the text

- **WHEN** a field holds `12`, and the person presses the left arrow with `shift` at its end
- **THEN** `2` stands on the colour of the selection, and `1` does not

#### Scenario: Each field is shown alike

- **WHEN** the person types `12` and presses `cmd+a` in the field for the name of a tab, and in other cases in the find bar, in the command palette, and in the fields of the panel for the name of an organization and for a code
- **THEN** `12` stands each time on the colour that the look gives the selection

### Requirement: A text field takes back its changes

`cmd+z` in a text field gives back the text, the cursor and the selected part that the field had before its last change, and pressed again those before the change before it, up to the last 50 changes. A paste and a cut are a change each. Letters that are typed one after another are one change, and so are characters and words that are deleted one after another. A move of the cursor and a selection are no change. What is typed or deleted after one of them, or after `cmd+z`, is a change of its own. With no change left `cmd+z` does nothing. A field that opens has none, whatever was written in it before it closed, and neither has the find bar after `cmd+f` in it, which opens it anew.

#### Scenario: A name was written over

- **GIVEN** a tab named `로그인`, whose name is being edited with the whole name selected
- **WHEN** the person types `ab` and presses `cmd+z`
- **THEN** the field holds `로그인` with the whole name selected

#### Scenario: A cut and a paste

- **GIVEN** a field that holds `login` with the whole text selected
- **WHEN** the person presses `cmd+x`, `cmd+v`, `cmd+v`, and three times `cmd+z`
- **THEN** the field holds `login`, then nothing, and then `login` with the whole text selected

#### Scenario: Letters and deletions

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses Backspace three times, types `og`, and presses `cmd+z` twice
- **THEN** the field holds `fix the lo` after the first `cmd+z` and `fix the login` after the second

#### Scenario: A move between two letters

- **GIVEN** an empty field
- **WHEN** the person types `ab`, presses the left arrow, types `c`, presses `cmd+z`, types `d`, and presses `cmd+z` twice
- **THEN** the field holds `ab` after the first `cmd+z`, `adb` after the letter, and then `ab` and nothing

#### Scenario: A selection between two changes

- **GIVEN** an empty field
- **WHEN** the person types `ab`, presses `cmd+a`, types `c`, presses `home` and Delete, and presses `cmd+z` three times
- **THEN** the field holds `c` after the first `cmd+z`, `ab` with the whole text selected after the second, and nothing after the third

#### Scenario: A deletion after a move

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `home`, Delete and `cmd+z`
- **THEN** the field holds `logi`

#### Scenario: A deletion after a selection

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `shift` with `home`, Delete and `cmd+z`
- **THEN** the field holds `logi` with the whole text selected

#### Scenario: A letter after a change that was taken back

- **GIVEN** an empty field
- **WHEN** the person types `ab`, presses Backspace and `cmd+z`, types `c`, and presses `cmd+z`
- **THEN** the field holds `ab`

#### Scenario: Two words are deleted

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses Backspace with `opt` twice, and `cmd+z`
- **THEN** the field holds `fix the login`

#### Scenario: The find bar is opened anew

- **WHEN** the find bar holds `error`, and the person presses `cmd+f` and `cmd+z`
- **THEN** the field is empty

#### Scenario: Nothing is left to take back

- **WHEN** the person opens the find bar, types `a`, presses `cmd+z` twice and `cmd+x`, and types `b`
- **THEN** the field is empty after each of the three keys, and holds `b` at the end

#### Scenario: The field was closed

- **WHEN** the person renames a tab `로그인` to `결제` with Enter, edits the name again and presses `cmd+z`
- **THEN** the field holds `결제`

#### Scenario: More than 50 changes

- **GIVEN** an empty field of the command palette, and `a` in the clipboard
- **WHEN** the person presses `cmd+v` 51 times, and `cmd+z` 51 times
- **THEN** the field holds `a`

### Requirement: A text field does again what was taken back

`cmd+shift+z` in a text field gives back the text, the cursor and the selected part that the field had when `cmd+z` last took a change back, and pressed again those of the `cmd+z` before it, until nothing is left that was taken back. `cmd+z` takes back again what it did. Once the text changes in another way, nothing is left to do again; a move of the cursor and a selection leave it. What is typed or deleted after `cmd+shift+z` is a change of its own. With nothing to do again the key does nothing. A field that opens has nothing to do again, and neither has the find bar after `cmd+f` in it.

#### Scenario: Two changes are done again

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace and `cmd+a`, types `ab`, and presses `cmd+z` twice, `cmd+shift+z` three times and `cmd+z`
- **THEN** the field holds `login` after the second `cmd+z`, then `logi` with the whole text selected, then `ab` after the second and the third `cmd+shift+z`, and then `logi` with the whole text selected

#### Scenario: The text changes in another way

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace and `cmd+z`, types `s`, and presses `cmd+shift+z`
- **THEN** the field holds `logins`

#### Scenario: The cursor moves in between

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `cmd+z`, `home` and `shift` with the right arrow, and `cmd+shift+z`
- **THEN** the field holds `logi` with the cursor at its end and nothing selected

#### Scenario: A letter after a change that was done again

- **GIVEN** an empty field
- **WHEN** the person types `a`, presses `cmd+z` and `cmd+shift+z`, types `b`, and presses `cmd+z`
- **THEN** the field holds `a`

#### Scenario: A deletion after a change that was done again

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `cmd+z`, `cmd+shift+z`, Backspace, and `cmd+z`
- **THEN** the field holds `logi`

#### Scenario: The field was closed after a change was taken back

- **WHEN** the person edits the name of a tab `로그인`, types `결제` over it, presses `cmd+z` and Enter, edits the name again and presses `cmd+shift+z`
- **THEN** the field holds `로그인`

#### Scenario: The find bar is opened anew after a change was taken back

- **WHEN** the person types `error` into the find bar, and presses `cmd+z`, `cmd+f` and `cmd+shift+z`
- **THEN** the field is empty
