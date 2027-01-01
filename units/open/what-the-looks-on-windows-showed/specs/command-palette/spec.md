## MODIFIED Requirements

### Requirement: The field of the palette takes the keys that write

The field takes each key that writes, deletes, moves its cursor to a side, selects or takes back a change in it, `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v` and `cmd+z` among them, and on Windows those of the requirement `Control edits a text field on Windows` of the spec `windows`, also where the configuration binds one of them. Of a pasted text of several lines it takes the first line alone, and it holds at most 1,000 characters.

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
