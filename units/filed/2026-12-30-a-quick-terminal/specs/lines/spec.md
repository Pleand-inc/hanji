# lines

## ADDED Requirements

### Requirement: A line binds a key of the quick terminal

`bind global:<key> toggle-quick-terminal` makes the key show and hide the quick terminal in every app, as `bind-key` of the spec `lisp` does with such a key. For what that spec refuses of such a key the line is left out with a fault of the same kind.

#### Scenario: The key is bound

- **WHEN** the file of lines holds `bind global:ctrl+opt+enter toggle-quick-terminal`
- **THEN** no line is left out, `ctrl+opt+enter` is a key of the quick terminal, and each default key does what it did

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
- **THEN** `cmd+j` is a key of the quick terminal and opens no drawer, and no line is left out

### Requirement: `set` gives an option of the quick terminal its value

`set <option> <value>` gives each option of the quick terminal the value that this table names, by the rules of the requirement "`set` gives an option its value".

| Option | Values of the line | Value of the option |
| --- | --- | --- |
| `quick-terminal-position` | `top`, `bottom`, `left` or `right` | `:top`, `:bottom`, `:left` or `:right` |
| `quick-terminal-size` | a number from 10 to 100 with `%` after it | that number |
| `quick-terminal-autohide` | `on` or `off` | `#t` or `#f` |

#### Scenario: Each option of the quick terminal by a line

- **WHEN** the file of lines holds `set quick-terminal-position left`, `set quick-terminal-size 25%` and `set quick-terminal-autohide off`
- **THEN** the options have the values that `(set-options! :quick-terminal-position :left :quick-terminal-size 25 :quick-terminal-autohide #f)` gives them

#### Scenario: The other values

- **WHEN** files of lines hold, one in each file, `set quick-terminal-position top`, `set quick-terminal-position bottom`, `set quick-terminal-position right`, `set quick-terminal-size 10%`, `set quick-terminal-size 33.5%`, `set quick-terminal-size 100%` and `set quick-terminal-autohide on`
- **THEN** no line is left out, and each option has the value of its line

#### Scenario: A value that the option does not take

- **WHEN** the file of lines holds, one at a time, `set quick-terminal-position center`, `set quick-terminal-size 9%`, `set quick-terminal-size 101%`, `set quick-terminal-size 40` and `set quick-terminal-autohide yes`
- **THEN** each is left out with a fault of the kind `value` at that value that gives what the option takes

#### Scenario: No value or two values

- **WHEN** the file of lines holds, one at a time, `set quick-terminal-size` and `set quick-terminal-size 40% 50%`
- **THEN** each is left out with a fault of the kind `arguments`

## MODIFIED Requirements

### Requirement: `hanji lines` prints the lines of the default configuration

`hanji lines` prints one line for each thing that a line may set, with what the default configuration sets: a `set` line for each option of the tables of this spec, for each token and for each colour of the terminals, with one colour where both appearances have the same and two where they differ, and a `bind` line for each default key. A colour of which the default configuration has none is printed as `off`, and so is the relay. An option that the default configuration sets to an empty list, which the families of a font are on Windows, has no line. It reads no file of the person, opens no window, asks nothing of a holder or of a running app, and ends with 0. Its output is a file of lines that leaves no line out and changes nothing of the default configuration. Called with a word it names the word and ends with 2.

#### Scenario: The lines of the default configuration

- **WHEN** `hanji lines` is called on macOS while the app and the holder run
- **THEN** it prints 18 lines for the options, 31 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set start-maximised off`, `set font-size 14`, `set bright-bold off`, `set quick-terminal-position top`, `set quick-terminal-size 40%`, `set quick-terminal-autohide on`, `set relay off`, `set color-background-raised #fbfbfc #2a2a2e`, `set color-background-shown #dcdce2 #3f3f46`, `set size-drawer 40%`, `set terminal-bold off`, `set terminal-cursor-text off`, `set terminal-selection-text off`, `set terminal-color-1 #c23621`, `bind cmd+t new-tab` and `bind cmd+1 select-tab-at 1`, none of them a line with `global:`, and ends with 0
- **AND** no window opens, and neither the app nor the holder gets a request

#### Scenario: The output is a file of lines

- **WHEN** the output of `hanji lines` is saved as the file of lines of a folder without another file, and that folder is read as a configuration
- **THEN** `hanji check` ends with 0 and names no line, each option and each key is that of the default configuration, and each example is drawn as without the file

#### Scenario: A person has files of their own

- **WHEN** `hanji lines` is called while `~/.config/hanji/` holds a file of lines with `set font-size 20`, a `settings.scm` with the cursor `:bar`, and an `init.scm` that binds `cmd+t` to another command and has a `)` missing
- **THEN** it prints what it prints without these files, with `set font-size 14`, `set cursor-shape block` and `bind cmd+t new-tab`, and ends with 0

#### Scenario: The command is called with a word

- **WHEN** `hanji lines --all` is called
- **THEN** it names `--all` as what it does not know, prints no line and ends with 2

#### Scenario: The lines on Windows

- **WHEN** `hanji lines` is called on Windows while the app and the holder run, and `%APPDATA%\hanji` holds a file of lines with `set font-size 20`
- **THEN** it prints 17 lines for the options, none of them a line of `font-families`, 31 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set font-size 14`, `set relay off` and `bind cmd+t new-tab`, and ends with 0
- **AND** no window opens, and neither the app nor the holder gets a request

#### Scenario: The output on Windows is a file of lines

- **WHEN** the output of `hanji lines` on Windows is saved as the file of lines of a folder without another file, and that folder is read as a configuration
- **THEN** `hanji check` ends with 0 and names no line, and the configuration describes no family of a font
