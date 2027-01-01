## MODIFIED Requirements

### Requirement: The field takes the keys that it uses and no other

The field takes each key that writes, deletes, moves its cursor, selects, takes back a change in it or does one again, `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z` and `cmd+shift+z` among them, and on Windows those of the requirement `Control edits a text field on Windows` of the spec `windows`, and Enter, Shift with Enter, Escape and `cmd+f`. Of a pasted text of several lines it takes the first line alone. Another key that a binding of the configuration or an item of the menu has goes there, in the order of the requirement `A key goes to one place` of the spec `window`. Each other key does nothing. What a key does in the text of the field is in the requirements `Every text field of hanji takes the same keys`, `A text field takes back its changes` and `A text field does again what was taken back` of the spec `window`.

#### Scenario: A text is pasted into the field

- **GIVEN** a clipboard with `ls -la` and a line end
- **WHEN** the person presses `cmd+v` in the field
- **THEN** the field holds `ls -la`, and no program gets a byte

#### Scenario: Several lines are pasted into the field

- **GIVEN** a clipboard with `foo`, a line end and `bar`
- **WHEN** the person presses `cmd+v` in the empty field
- **THEN** the field holds `foo`

#### Scenario: The person changes the text of the field

- **GIVEN** a field with `error` and its cursor at the end
- **WHEN** the person presses the left arrow and Backspace, and then `cmd+a` and `cmd+x`
- **THEN** the field holds `errr` after the first two and nothing after the others, the clipboard holds `errr`, and no program gets a byte

#### Scenario: The text of the field is copied

- **GIVEN** a field with `error`, and a clipboard with `ls`
- **WHEN** the person presses `cmd+a` and `cmd+c`
- **THEN** the clipboard holds `error`, the field still holds it, and no program gets a byte

#### Scenario: The keys of the find bar itself

- **GIVEN** an output that holds `error` twice, a field with `error`, and a configuration that binds `cmd+f` to a command of its own
- **WHEN** the person presses Enter, Shift with Enter, `cmd+f` and Escape, one after the other
- **THEN** the count shows `2/2` and then `1/2`, the field is then empty, and the find bar is gone after the last
- **AND** the command of the configuration does not run, and no program gets a byte

#### Scenario: A key of a command

- **WHEN** the person presses `cmd+t`, which the configuration binds, or `cmd+=`, which an item of the menu has, while the find bar is open
- **THEN** a new tab opens, or the text of the terminals gets larger

#### Scenario: A key without Command that the configuration binds

- **GIVEN** a configuration that binds Control-G to a command that opens a tab
- **WHEN** the person presses Control-G while the find bar is open
- **THEN** a new tab opens, and no program gets a byte for the key

#### Scenario: A key that nothing takes

- **WHEN** the person types `a` while the find bar is open, and presses Control-K
- **THEN** the field holds `a` and nothing is selected in it, the clipboard stays as it was, no program gets a byte, and the find bar stays open

#### Scenario: The configuration binds the keys of the field

- **GIVEN** a configuration that binds `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z` and `cmd+shift+z` to a command that opens a tab, and `12 34` in the field
- **WHEN** the person presses `cmd+a`, `cmd+c`, `cmd+x`, `cmd+z`, `cmd+shift+z`, `cmd+z` and, with `5` in the clipboard, `cmd+v`
- **THEN** the clipboard holds `12 34` after the second, the field is empty after the third and the fifth, holds `12 34` after the fourth and the sixth and `5` after the last, and no tab is opened

#### Scenario: A binding and an item of the menu have one key

- **GIVEN** a configuration that binds `cmd+=` to a command that opens a tab
- **WHEN** the person presses `cmd+=` while the find bar is open
- **THEN** a new tab opens, and the text of the terminals keeps its size

#### Scenario: Nothing is selected in the field

- **GIVEN** `error` selected in the terminal behind, a clipboard with `ls`, and a field with `1234` and nothing selected
- **WHEN** the person presses `cmd+c`, and then `cmd+x`
- **THEN** the field holds `1234`, and the clipboard holds `ls`

#### Scenario: Two changes are taken back

- **GIVEN** a field with `1234`
- **WHEN** the person presses `cmd+a`, pastes `56`, presses `cmd+a` and `cmd+x`, then `cmd+z` twice, and then `cmd+shift+z`
- **THEN** the field holds `56` after the first `cmd+z`, `1234` after the second, and `56` after the last

#### Scenario: A change is taken back

- **GIVEN** an output that holds `error` once, and a field with `error` and its cursor at the end
- **WHEN** the person presses Backspace with `opt`, and `cmd+z`, and then `cmd+shift+z`
- **THEN** the field holds `error` again and the count shows `1/1` after the second, the field is empty and no count is shown after the last, and no program gets a byte

#### Scenario: The keys of Windows in the find bar

- **GIVEN** a find bar on Windows with `error` in its field
- **WHEN** the person presses with Control A, C, X, Z and Y
- **THEN** the clipboard holds `error`, the field is empty after X, holds `error` after Z and is empty after Y, and no program gets a byte
