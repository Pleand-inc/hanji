## MODIFIED Requirements

### Requirement: No other program evaluates a form in the app

The running app takes Lisp from two places alone: the files of the configuration, and the field of the command palette, whose text it evaluates when a person presses Return there, as the spec `expressions` says. A text comes into that field by keys and by pasting alone. A message of the holder, output of a terminal and the name of a tab are text to the Lisp and are never read as code.

#### Scenario: A name that looks like code

- **WHEN** a program sets its title to `(close-tab 1)`
- **THEN** the view holds the name of that tab as a string, and no tab is closed

#### Scenario: Code in the other texts

- **WHEN** a program prints `(close-tab 1)`, an agent reports a status with that message, and the holder names a program `(close-tab 1)` in the refusal `command-missing`
- **THEN** no tab is closed, and `:message` holds the text as a string

#### Scenario: Another program hands a form to the app

- **WHEN** another program starts `hanji` with `(close-tab 1)` as its argument, or writes that text to the socket of the holder
- **THEN** no form is evaluated, and no tab is closed

#### Scenario: A form in the clipboard

- **GIVEN** a clipboard that a program filled with `(close-tab 1)` and a line end
- **WHEN** the user pastes it into a terminal, and in another case into the field of the command palette
- **THEN** no form is evaluated, and no tab is closed

#### Scenario: A form that is dragged onto the field

- **WHEN** the user drags the text `(close-tab 1)` from another program onto the field of the command palette
- **THEN** the field holds what it held

### Requirement: The part `:command-palette` gets a table of the commands

The function of the part `:command-palette` takes the view and a table with `:text`, the text of the field with what is being composed in it, a string, `:commands`, a list with one table for each command of the list of the spec `command-palette`, in its order, `:expression`, which is `#t` while the field holds an expression of the spec `expressions` and else `#f`, and `:answer`, which is `#f` while no answer stands under the field. `:commands` is empty while the field holds an expression.

| Name in the table of a command | Value |
| --- | --- |
| `:name` | the name of the command, a symbol |
| `:title` | its title, or its name when it has none, a string |
| `:chosen` | `#t` for the chosen one, `#f` for each other |

| Name in the table of an answer | Value |
| --- | --- |
| `:sentence` | the sentence of an error or of a refusal, a string, or `#f` for a value |
| `:lines` | a list of strings, the lines of the value, or those that stand under the sentence of an error, and an empty list where nothing stands under it |

#### Scenario: The table of an open palette

- **WHEN** the user opens the palette without a configuration, and then types `글자`, whose second syllable is still composed, and presses the arrow down
- **THEN** the function gets a table with `:text` `""` and 19 commands, the first with `:name` `new-tab`, `:title` `"새 탭"` and `:chosen` `#t`, and at the end one with `:text` `"글자"` and two commands, `make-font-smaller` with `:chosen` `#f` and `make-font-larger` with `#t`

#### Scenario: A command without a title, and no command

- **WHEN** a file of the user defines `tidy` without a title, and the user types `tidy`, and then `zzz`
- **THEN** the function gets a list of one table with `:name` `tidy` and `:title` `"tidy"`, and then an empty list, each with `:expression` `#f` and `:answer` `#f`

#### Scenario: An expression and its answers

- **WHEN** the user types `(iota 40)`, presses Return, and then runs `(length 3)`, `(slect-tab 2)` and `(close-tab 99)`
- **THEN** the function gets an empty `:commands` and `:expression` `#t` each time, with `:answer` `#f` before the first Return, then a table with `:sentence` `#f` and `:lines` with two strings, then one with the sentence of the error and three strings, then one with a sentence and one string, and then one with a sentence and an empty `:lines`

### Requirement: An empty field shows the string of its text

While the field of the command palette or of the find bar holds nothing, not even a letter that is being composed, the app draws the string of the text with `:find-field #t` in its place, with the cursor before it.

#### Scenario: The words of an empty field

- **WHEN** the part `:command-palette` of the user, and in another case the part `:find-bar`, gives that text the string `무엇을 할까요?`, and the user opens it, types `a` and deletes it
- **THEN** the place shows those words with the cursor before them, then `a` alone, and then those words again

#### Scenario: A letter that is being composed

- **WHEN** the user opens the palette without a configuration and types `ㅇ` with the Korean input method
- **THEN** the place shows `ㅇ` alone, without `명령 이름이나 (식)`

### Requirement: The command palette holds the place of its field once

The tree of the part `:command-palette` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size, the colour and the font of that text. Another count is an error of the kind `value`.

#### Scenario: A palette without the place

- **WHEN** the part `:command-palette` of the user returns a column without such a text, and in another case one with two
- **THEN** its building ends with an error of the kind `value` that names `:find-field`

#### Scenario: The look of the field of a palette

- **WHEN** the part `:command-palette` of the user holds `(text :find-field #t :size 20 :color "#ff0000" :font :terminal "")`, and the user opens the palette and types `a`
- **THEN** the field shows `a` at 20 points in red in the font of the terminals

### Requirement: The find bar holds the place of its field once

The tree of the part `:find-bar` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size, the colour and the font of that text. Another count is an error of the kind `value`. The requirement `The command palette holds the place of its field once` says the same of the part `:command-palette`. In another part and in the function of an example such a text shows its string.

#### Scenario: A find bar without the place

- **WHEN** the part `:find-bar` of the user returns a row without such a text, one whose only text has `:find-field #f`, or one with two such texts
- **THEN** its building ends with an error of the kind `value` that names `:find-field`

#### Scenario: The field takes the place of the text

- **WHEN** the find bar is open with `error` in its field
- **THEN** the field with `error` and its cursor stands in the rectangle of that text, and moves no other node

#### Scenario: The look of the field

- **WHEN** the part `:find-bar` of the user holds `(text :find-field #t :size 20 :color "#ff0000" :font :terminal "")`, and the user opens the find bar and types `error`
- **THEN** the field shows `error` at 20 points in red in the font of the terminals

#### Scenario: The place in another part and in an example

- **WHEN** the part `:agent-list` of the user returns `(text :find-field #t "error")`, and the function of an example, which `hanji draw` writes, returns it too
- **THEN** the agent list and the document show `error`

### Requirement: `hanji check` builds the parts over the window with what they may get

`hanji check` builds the part `:find-bar` with each view and an empty field, and with one tab and the text `error` with a count that is not known yet, with no match, with the second of three matches, and with more matches than are counted. It builds the part `:settings` with each view and with every option free, and with one tab and every option set in `init.scm`, every option under `:default-configuration`, and the notifications refused. It builds the part `:first-start` with each view and the home folder alone, and with one tab and three folders used before with the home folder after them. It builds the part `:command-palette` with each view and an empty field with every command of its list, and with one tab and the text `zzz` with an empty list, with one command that is chosen, with 64 commands with titles of 80 characters of which the last is chosen, and with the expression `(+ 1 2)` without an answer, with a value of one line, with a value of 130 lines, with an error and three lines, and with a refusal. The error names the first of these with which the part fails.

#### Scenario: A find bar that fails without a match

- **WHEN** the part `:find-bar` of the user adds 1 to the `:place` without a test, and `hanji check` runs
- **THEN** the check ends with 1, and the error names the empty field

#### Scenario: Settings that fail when a file sets the options

- **WHEN** the part `:settings` of the user fails only when `:set-in` is a string, and `hanji check` runs
- **THEN** the check ends with 1, and the error says that every option is set in `init.scm`

#### Scenario: A part that fails with one of the other arguments

- **WHEN** a part `:find-bar` fails only with the text `error` and a count that is not known yet, only without a match, only with the second of three matches or only with more matches than are counted, or a part `:settings` fails only with every option free, only with every option under `:default-configuration` or only with the notifications refused, or a part `:first-start` fails only with one folder or only with four, or a part `:command-palette` fails only with an empty field, only with the text `zzz`, only with one command that is chosen, only when the last of 64 commands is chosen, only with an expression without an answer, only with a value of one line, only with a value of 130 lines, only with an error or only with a refusal, and `hanji check` runs
- **THEN** the check ends with 1, and the error names that argument

#### Scenario: A find bar or settings that fail with one view

- **WHEN** a part `:find-bar`, and in three other configurations a part `:settings`, a part `:first-start` and a part `:command-palette`, fails with one alone of the views that the requirement `The check draws views that the user may not have yet` names, each of them in turn, and `hanji check` runs
- **THEN** the check ends with 1 each time, and the error names that view
