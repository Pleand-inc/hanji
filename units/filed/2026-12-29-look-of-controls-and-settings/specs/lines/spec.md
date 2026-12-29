# lines

## ADDED Requirements

### Requirement: The raised surface takes the colour that a line gives the panel

While a line of the person that is applied, in the file of lines or in its look, sets `color-background-panel`, and none sets `color-background-raised`, `color-background-raised` has the colours of `color-background-panel`, that of the light appearance and that of the dark one. A line that was saved from the output of `hanji lines` is a line of the person as each other one: where it sets `color-background-raised`, the raised surface keeps its colour when the person changes the line for the panel.

#### Scenario: A panel without a raised surface

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e` and `set color-text-primary #cdd6f4`, and the person opens the settings
- **THEN** the groups of the settings have the background `#1e1e2e` in the light and in the dark appearance

#### Scenario: A panel of a look

- **WHEN** `looks/paper` holds `set color-background-panel #fbf7ee #2a2620`, the file of lines holds `look paper`, and neither sets `color-background-raised`
- **THEN** the groups of the settings have the background `#fbf7ee` in the light appearance and `#2a2620` in the dark one

#### Scenario: A line for each of the two

- **WHEN** the file of lines holds `set color-background-raised #ffffff #333333` and `set color-background-panel #eeeeee #222222`, in this order, and in another case in the other order
- **THEN** the groups of the settings have the background `#ffffff` in the light appearance and `#333333` in the dark one, each time

#### Scenario: One of the two in the look and the other in the file

- **WHEN** `looks/paper` holds `set color-background-raised #ffffff`, and the file of lines holds `look paper` and `set color-background-panel #eeeeee`, and in another case the look holds the line for the panel and the file the one for the raised surface
- **THEN** the groups of the settings have the background `#ffffff` in both appearances, each time

#### Scenario: A line for the panel that was left out

- **WHEN** the file of lines holds `set color-background-panel red`
- **THEN** the groups of the settings have the background `#fbfbfc` in the light appearance and `#2a2a2e` in the dark one

#### Scenario: A line for the raised surface that was left out

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e` and `set color-background-raised red`
- **THEN** the groups of the settings have the background `#1e1e2e` in the light and in the dark appearance

#### Scenario: The whole output of `hanji lines` with another panel

- **WHEN** the person saves the whole output of `hanji lines` as their file of lines, and changes its lines for the panel and for the text to `set color-background-panel #1e1e2e` and `set color-text-primary #cdd6f4`
- **THEN** the settings have the background `#1e1e2e` in both appearances, and their groups the `#fbfbfc` of the printed line in the light appearance and its `#2a2a2e` in the dark one

## MODIFIED Requirements

### Requirement: `hanji lines` prints the lines of the default configuration

`hanji lines` prints one line for each thing that a line may set, with what the default configuration sets: a `set` line for each option of the table of this spec, for each token and for each colour of the terminals, with one colour where both appearances have the same and two where they differ, and a `bind` line for each default key. A colour of which the default configuration has none is printed as `off`. An option that the default configuration sets to an empty list, which the families of a font are on Windows, has no line. It reads no file of the person, opens no window, asks nothing of a holder or of a running app, and ends with 0. Its output is a file of lines that leaves no line out and changes nothing of the default configuration. Called with a word it names the word and ends with 2.

#### Scenario: The lines of the default configuration

- **WHEN** `hanji lines` is called on macOS while the app and the holder run
- **THEN** it prints 14 lines for the options, 31 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set start-maximised off`, `set font-size 14`, `set bright-bold off`, `set color-background-raised #fbfbfc #2a2a2e`, `set color-background-shown #dcdce2 #3f3f46`, `set size-drawer 40%`, `set terminal-bold off`, `set terminal-cursor-text off`, `set terminal-selection-text off`, `set terminal-color-1 #c23621`, `bind cmd+t new-tab` and `bind cmd+1 select-tab-at 1`, and ends with 0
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
- **THEN** it prints 13 lines for the options, none of them a line of `font-families`, 31 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set font-size 14` and `bind cmd+t new-tab`, and ends with 0
- **AND** no window opens, and neither the app nor the holder gets a request

#### Scenario: The output on Windows is a file of lines

- **WHEN** the output of `hanji lines` on Windows is saved as the file of lines of a folder without another file, and that folder is read as a configuration
- **THEN** `hanji check` ends with 0 and names no line, and the configuration describes no family of a font

### Requirement: `set` gives a token its value

`set <token> <value>` gives a token of the spec `design-tokens` a value for this person: each node that the default configuration builds, an example that `hanji draw` draws included, has it in the place of the value of `tokens.scm`. A node that a part of the person builds has what that part gives it, and a token that no such node reads changes nothing there and is no fault. A colour takes one colour, for both appearances, or two, for the light appearance and then for the dark one, each written as the spec `lisp` writes a colour. A size takes one value in the form that `tokens.scm` holds for it: a number where that holds a number, and a number with `%` after it where that holds a percentage. The number is one that the property of the kind takes: from 6 to 72 for `text-`, from 0 to 10,000 for `size-`, from 0 to 1,000 for `spacing-` and `radius-`, and from 0 to 100 before `%`. Another value is a fault of the kind `value` that gives what the token takes, and another count of values one of the kind `arguments`. A token that no line sets keeps its value, but for `color-background-raised`, as the requirement "The raised surface takes the colour that a line gives the panel" says.

#### Scenario: A colour for each appearance

- **WHEN** the file of lines holds `set color-background-shown #d2e3ff #24344f`
- **THEN** the row of the shown tab has the background `#d2e3ff` while macOS is light and `#24344f` while it is dark, and each other colour and size of the window is that of the default configuration

#### Scenario: One colour for both appearances

- **WHEN** the file of lines holds `set color-border-edge #7a7a7a`
- **THEN** the border of the agent list is `#7a7a7a` in the light appearance and in the dark one

#### Scenario: A colour that lets through what is behind it

- **WHEN** the file of lines holds `set color-background-hover #d2e3ff80`
- **THEN** a row under the pointer is drawn in that colour, half through

#### Scenario: A size

- **WHEN** the file of lines holds `set size-row 54` and `set text-name 15`
- **THEN** each row of the agent list is 54 points high, and its name is drawn at 15 points

#### Scenario: A gap, a radius and a colour of text

- **WHEN** the file of lines holds `set spacing-rows 6`, `set radius-control 0` and `set color-text-quiet #777777`
- **THEN** the rows of the agent list stand 6 points apart, the corners of a row are square, and the second line of a row is drawn in `#777777` in both appearances

#### Scenario: A token that several parts read

- **WHEN** the file of lines holds `set color-background-panel #fbf7ee`, and the person opens the settings
- **THEN** the agent list and the settings both have the background `#fbf7ee`

#### Scenario: A percentage

- **WHEN** the file of lines holds `set size-drawer 50%`, and the drawer is open
- **THEN** the drawer takes half of the height of the terminals

#### Scenario: A size in the other form

- **WHEN** the file of lines holds, one at a time, `set size-row 50%` and `set size-drawer 300`
- **THEN** each is left out with a fault of the kind `value` that gives the form that the token takes

#### Scenario: A value that the token does not take

- **WHEN** the file of lines holds, one at a time, `set text-name 5`, `set text-name 73`, `set size-list -1`, `set size-list 10001`, `set spacing-row -1`, `set spacing-row 1001`, `set radius-control -1`, `set radius-control 1001`, `set size-drawer -1%`, `set size-drawer 101%`, `set size-row #ffffff`, `set color-text-primary 12`, `set color-text-primary red` and `set color-text-primary #12345`
- **THEN** each is left out with a fault of the kind `value` at that value that gives what the token takes

#### Scenario: The ends of the ranges

- **WHEN** files of lines hold, one in each file, `set text-name 6`, `set text-name 72`, `set size-list 0`, `set size-list 10000`, `set spacing-row 0`, `set spacing-row 1000`, `set radius-control 0`, `set radius-control 1000`, `set size-drawer 0%` and `set size-drawer 100%`
- **THEN** no line is left out

#### Scenario: Another count of values

- **WHEN** the file of lines holds, one at a time, `set color-text-primary`, `set color-text-primary #111111 #eeeeee #777777` and `set size-row 54 60`
- **THEN** each is left out with a fault of the kind `arguments`

#### Scenario: An example is drawn with the token

- **WHEN** a folder holds a file of lines with `set size-row 54`, and `hanji draw` draws an example of a row of the agent list for that folder
- **THEN** the row of the document is 54 points high

#### Scenario: A part of the person does not read the token

- **WHEN** `init.scm` sets the part `:agent-list` with rows of 30 points, and the file of lines holds `set size-row 54`
- **THEN** the rows are 30 points high, and no line is left out

