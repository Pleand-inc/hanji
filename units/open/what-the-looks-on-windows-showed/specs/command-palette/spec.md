## MODIFIED Requirements

### Requirement: The field of the palette takes the keys that write

The field takes each key that writes, deletes, moves its cursor to a side, selects, takes back a change in it or does one again, `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z` and `cmd+shift+z` among them, and on Windows those of the requirement `Control edits a text field on Windows` of the spec `windows`, also where the configuration binds one of them. What each does in the text of the field is in the requirements `Every text field of hanji takes the same keys`, `A text field takes back its changes` and `A text field does again what was taken back` of the spec `window`. Of a pasted text of several lines it takes the first line alone, and it holds at most 1,000 characters.

#### Scenario: The text is changed

- **GIVEN** a clipboard with `서랍`, a line end and `탭`
- **WHEN** the person types `zz`, presses `cmd+a` and then `cmd+v`
- **THEN** the field holds `서랍`, and the list is that of `서랍`

#### Scenario: The cursor moves, and a letter is deleted

- **WHEN** the person types `탭a`, presses the arrow to the left, deletes the letter before the cursor, and presses `cmd+a` and `cmd+c`
- **THEN** the field holds `a`, and the clipboard holds `a`

#### Scenario: The configuration binds a key of the field

- **WHEN** `init.scm` binds `cmd+a` to `new-tab`, and the person types `탭` into the palette and presses `cmd+a`
- **THEN** the text is selected, the palette stays open, and no tab is opened

#### Scenario: The text is cut

- **WHEN** the person types `탭`, presses `cmd+a` and then `cmd+x`
- **THEN** the clipboard holds `탭`, the field is empty, and the list holds every command

#### Scenario: A longer text

- **WHEN** the person pastes a line of 1,200 letters, and in another case one of 1,200 syllables of Hangul
- **THEN** the field holds the first 1,000

#### Scenario: A letter is typed into a full field

- **GIVEN** a field with 1,000 letters
- **WHEN** the person types one more
- **THEN** the field holds the same 1,000

#### Scenario: The configuration binds the other keys of the field

- **WHEN** `init.scm` binds `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z`, `cmd+shift+z`, and the arrows to a side, Backspace and Delete with `opt` and with `cmd` to `new-tab`, and the person presses each of them in a field with `12 34`
- **THEN** each does in the field what it does without the binding, and no tab is opened

#### Scenario: Nothing is selected in the field

- **GIVEN** `error` selected in the terminal behind, a clipboard with `ls`, and a field with `1234` and nothing selected
- **WHEN** the person presses `cmd+c`, and then `cmd+x`
- **THEN** the field holds `1234`, and the clipboard holds `ls`

#### Scenario: Two changes are taken back

- **GIVEN** a field with `1234`
- **WHEN** the person presses `cmd+a`, pastes `56`, presses `cmd+a` and `cmd+x`, then `cmd+z` twice, and then `cmd+shift+z`
- **THEN** the field holds `56` after the first `cmd+z`, `1234` after the second, and `56` after the last

#### Scenario: A change is taken back

- **WHEN** the person types `탭`, presses `cmd+a` and `cmd+x`, then `cmd+z`, and then `cmd+shift+z`
- **THEN** the field holds `탭` and the list is that of `탭` after the third key, and the field is empty and the list holds every command after the last

#### Scenario: The keys of Windows in the palette

- **WHEN** the person types on Windows `1234` into the palette, and presses with Control A, C, X, Z and Y
- **THEN** the clipboard holds `1234`, and the field is empty after X, holds `1234` after Z and is empty after Y
