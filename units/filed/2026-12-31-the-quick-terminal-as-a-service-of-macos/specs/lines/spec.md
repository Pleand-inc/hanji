## MODIFIED Requirements

### Requirement: A line binds a key of the quick terminal

`bind global:<key> toggle-quick-terminal` makes the key show and hide the quick terminal where `bind-key` of the spec `lisp` does so with such a key. For what that spec refuses of such a key the line is left out with a fault of the same kind.

#### Scenario: The key is bound

- **WHEN** the file of lines holds `bind global:ctrl+opt+enter toggle-quick-terminal`
- **THEN** no line is left out, a press of `ctrl+opt+enter` in the main window shows the quick terminal, and each default key does what it did

#### Scenario: Another command

- **WHEN** the file of lines holds `bind global:ctrl+opt+t new-tab`
- **THEN** the line is left out with a fault of the kind `value` at `new-tab` that names `toggle-quick-terminal`

#### Scenario: A key that is refused

- **WHEN** the file of lines holds, one at a time, `bind global:a toggle-quick-terminal`, `bind everywhere:cmd+t toggle-quick-terminal` and `bind global:cmd+q toggle-quick-terminal`
- **THEN** each is left out with a fault of the kind `value` at its key

#### Scenario: The key without `global:` is bound too

- **WHEN** the file of lines holds `bind global:ctrl+opt+t toggle-quick-terminal` on line 1 and `bind ctrl+opt+t new-tab` on line 2
- **THEN** the first is applied, and line 2 is left out with a fault of the kind `duplicate` that gives both lines

#### Scenario: A default key becomes a key of the quick terminal

- **WHEN** the file of lines holds `bind global:cmd+j toggle-quick-terminal`
- **THEN** a press of `cmd+j` in the main window shows the quick terminal and opens no drawer, and no line is left out
