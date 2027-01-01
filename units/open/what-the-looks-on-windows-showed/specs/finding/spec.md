## MODIFIED Requirements

### Requirement: The field takes the keys that it uses and no other

The field takes each key that writes, deletes, moves its cursor, selects or takes back a change in it, `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v` and `cmd+z` among them, and on Windows those of the requirement `Control edits a text field on Windows` of the spec `windows`, and Enter, Shift with Enter, Escape and `cmd+f`. Of a pasted text of several lines it takes the first line alone. Another key that a binding of the configuration or an item of the menu has goes there, in the order of the requirement `A key goes to one place` of the spec `window`. Each other key does nothing.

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

- **WHEN** the person presses Control-C while the find bar is open
- **THEN** no program gets a byte, and the find bar stays open
