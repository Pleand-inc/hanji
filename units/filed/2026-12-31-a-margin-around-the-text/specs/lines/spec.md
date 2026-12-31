## MODIFIED Requirements

### Requirement: `set` gives an option its value

`set <option> <value> ...` gives an option of the spec `lisp` the value that this table names, with the ranges and the rules that that spec gives the option. A text is a word with or without quotes. A line with fewer or more values than its option takes is left out with a fault of the kind `arguments`, and a value that the option does not take with a fault of the kind `value` that gives what the option takes. No line names the options `:light-colors` and `:dark-colors`: the colours of the terminals of this spec set them.

| Option | Values of the line | Value of the option |
| --- | --- | --- |
| `new-tab-folder` | one text | that string |
| `new-tab-command` | one text or more, the program and its arguments | the list of them |
| `new-tab-resume-command` | one text or more, or the word `off` without quotes | the list of them, or `#f` |
| `start-agents` | `when-shown` or `at-once` | `:when-shown` or `:at-once` |
| `start-maximised`, `notifications`, `bright-bold`, `cursor-blink`, `copy-on-select` | `on` or `off` | `#t` or `#f` |
| `font-families` | one text or more | the list of them |
| `font-size`, `window-padding-x`, `opacity` | one number | that number |
| `cursor-shape` | `block`, `bar` or `underline` | `:block`, `:bar` or `:underline` |
| `option-key` | `alt` or `characters` | `:alt` or `:characters` |
| `relay` | one text, or the word `off` without quotes | that string, or `#f` |

#### Scenario: Each option by a line

- **WHEN** the file of lines holds `set new-tab-folder ~/work`, `set new-tab-command codex`, `set new-tab-resume-command codex resume {session}`, `set start-agents at-once`, `set start-maximised on`, `set notifications off`, `set font-families Hack Menlo`, `set font-size 15`, `set window-padding-x 12`, `set bright-bold on`, `set opacity 0.9`, `set cursor-shape bar`, `set cursor-blink on`, `set copy-on-select off`, `set option-key characters` and `set relay relay.example.org`
- **THEN** each of the sixteen options has the value that `(set-options! :new-tab-folder "~/work" :new-tab-command '("codex") :new-tab-resume-command '("codex" "resume" "{session}") :start-agents :at-once :start-maximised #t :notifications #f :font-families '("Hack" "Menlo") :font-size 15 :window-padding-x 12 :bright-bold #t :opacity 0.9 :cursor-shape :bar :cursor-blink #t :copy-on-select #f :option-key :characters :relay "relay.example.org")` gives it

#### Scenario: The other value of each option with two or three

- **WHEN** the file of lines holds `set start-agents when-shown`, `set start-maximised off`, `set notifications on`, `set bright-bold off`, `set cursor-shape underline`, `set cursor-blink off`, `set copy-on-select on` and `set option-key alt`, and another file of lines holds `set cursor-shape block`
- **THEN** the options have `:when-shown`, `#f`, `#t`, `#f`, `:underline`, `#f`, `#t` and `:alt`, and with the other file `:block`

#### Scenario: A text in quotes beside one without

- **WHEN** the file of lines holds `set font-families "Hack" Menlo`
- **THEN** the option holds the two fonts `Hack` and `Menlo`

#### Scenario: No resume command

- **WHEN** the file of lines holds `set new-tab-command codex` and `set new-tab-resume-command off`
- **THEN** a new tab has the start command `codex` and no resume command

#### Scenario: `off` in quotes as the resume command

- **WHEN** the file of lines holds `set new-tab-command codex` and `set new-tab-resume-command "off"`
- **THEN** a new tab has the start command `codex` and the resume command with the program `off` and no arguments

#### Scenario: The rules of the option hold for a line

- **WHEN** the file of lines holds `set new-tab-command codex` and no line for the resume command, and `set font-families NoSuchFont Menlo`, a font that the computer lacks
- **THEN** a new tab has no resume command, and no line is left out

#### Scenario: A value that the option does not take

- **WHEN** the file of lines holds, one at a time, `set new-tab-folder work`, `set start-agents now`, `set start-maximised full`, `set notifications yes`, `set bright-bold 1`, `set font-size 5`, `set font-size 73`, `set font-size large`, `set window-padding-x -1`, `set window-padding-x 101`, `set window-padding-x wide`, `set opacity 0.1`, `set opacity 1.1`, `set cursor-shape box`, `set cursor-blink 1`, `set option-key meta` and `set relay https://relay.example.org`
- **THEN** each is left out with a fault of the kind `value` at that value that gives what the option takes

#### Scenario: The ends of the ranges of the options

- **WHEN** files of lines hold, one in each file, `set font-size 6`, `set font-size 72`, `set window-padding-x 0`, `set window-padding-x 100`, `set opacity 0.2`, `set opacity 1`, a `set new-tab-command` with a program and 1,024 arguments, and one with a program and 1,025 arguments
- **THEN** the first seven are applied, and the last is left out with a fault of the kind `value` that gives 1,024

#### Scenario: Fewer or more values than the option takes

- **WHEN** the file of lines holds, one at a time, `set font-size`, `set font-size 15 16`, `set window-padding-x`, `set window-padding-x 8 12`, `set new-tab-command`, `set notifications on off`, `set new-tab-folder ~/a ~/b`, `set relay` and `set relay relay.example.org other.example.org`
- **THEN** each is left out with a fault of the kind `arguments`

#### Scenario: A table of the colours of the terminals is named

- **WHEN** the file of lines holds, one at a time, `set light-colors #ffffff` and `set dark-colors #000000`
- **THEN** each is left out with a fault of the kind `unknown-name`

#### Scenario: No relay

- **WHEN** the file of lines holds `set relay off`
- **THEN** the option is `#f`, and no line is left out

#### Scenario: `off` in quotes as the relay

- **WHEN** the file of lines holds `set relay "off"`
- **THEN** the option holds the string `off`, the host with that name

### Requirement: `hanji lines` prints the lines of the default configuration

`hanji lines` prints one line for each thing that a line may set, with what the default configuration sets: a `set` line for each option of the tables of this spec, for each token and for each colour of the terminals, with one colour where both appearances have the same and two where they differ, and a `bind` line for each default key. A colour of which the default configuration has none is printed as `off`, and so is the relay. An option that the default configuration sets to an empty list, which the families of a font are on Windows, has no line. It reads no file of the person, opens no window, asks nothing of a holder or of a running app, and ends with 0. Its output is a file of lines that leaves no line out and changes nothing of the default configuration. Called with a word it names the word and ends with 2.

#### Scenario: The lines of the default configuration

- **WHEN** `hanji lines` is called on macOS while the app and the holder run
- **THEN** it prints 19 lines for the options, 31 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set start-maximised off`, `set font-size 14`, `set window-padding-x 8`, `set bright-bold off`, `set quick-terminal-position top`, `set quick-terminal-size 40%`, `set quick-terminal-autohide on`, `set relay off`, `set color-background-raised #fbfbfc #2a2a2e`, `set color-background-shown #dcdce2 #3f3f46`, `set size-drawer 40%`, `set terminal-bold off`, `set terminal-cursor-text off`, `set terminal-selection-text off`, `set terminal-color-1 #c23621`, `bind cmd+t new-tab` and `bind cmd+1 select-tab-at 1`, none of them a line with `global:`, and ends with 0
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
- **THEN** it prints 18 lines for the options, none of them a line of `font-families`, 31 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set font-size 14`, `set relay off` and `bind cmd+t new-tab`, and ends with 0
- **AND** no window opens, and neither the app nor the holder gets a request

#### Scenario: The output on Windows is a file of lines

- **WHEN** the output of `hanji lines` on Windows is saved as the file of lines of a folder without another file, and that folder is read as a configuration
- **THEN** `hanji check` ends with 0 and names no line, and the configuration describes no family of a font
