## RENAMED Requirements

- FROM: `### Requirement: The raised surface takes the colour that a line gives the panel`
- TO: `### Requirement: The settings take the colours that a line gives the panel`

## MODIFIED Requirements

### Requirement: `look` applies the lines of a look under those of the file

`look <name>` in the file of lines reads the look `~/.config/hanji/looks/<name>`. The name is lowercase letters, digits and hyphens. Each line of the look is applied as a line of the file of lines is, unless a line of the file of lines that is applied sets that token or colour, before or after the `look` line: then the line of the look does nothing and is no fault. The fault of a line of a look names the look as its file, as in `looks/paper:3:5`. A name of another form is a fault of the kind `value`, and the look is not read. A look that is missing or that the person may not read is a fault of the kind `file` at the name that gives the path. A second `look` line is left out with a fault of the kind `duplicate` that gives both lines, and a `look` line with fewer or more words than one name with a fault of the kind `arguments`.

#### Scenario: A look is applied

- **WHEN** `looks/paper` holds `set color-background-panel #fbf7ee #2a2620` and `set terminal-background #fffdf7 #1f1c17`, and the file of lines holds `look paper`
- **THEN** the agent list and the terminals have these backgrounds in each appearance

#### Scenario: A name with a digit and a hyphen

- **WHEN** `looks/paper-2` sets `size-row` to 54, and the file of lines holds `look paper-2`
- **THEN** the rows are 54 points high, and no line is left out

#### Scenario: A line of the file stands over the look

- **WHEN** `looks/paper` sets `color-background-panel`, `size-row` and `terminal-background`, and the file of lines holds `set size-row 54` before `look paper`, and `set color-background-panel #ffffff` and `set terminal-background #000000` after it
- **THEN** the rows are 54 points high, the panel is `#ffffff`, the background of the terminals is `#000000`, and no line is left out

#### Scenario: A line of the file that was left out does not stand over the look

- **WHEN** `looks/paper` sets `size-row` to 54, and the file of lines holds `look paper` and `set size-row 50%`
- **THEN** the rows are 54 points high, and the second line of the file alone is left out

#### Scenario: A name that is no name of a look

- **WHEN** the file of lines holds, one at a time, `look ../other`, `look themes/paper`, `look Paper` and `look "paper"`
- **THEN** each is left out with a fault at the name, of the kind `type` for the name in quotes and of the kind `value` for the others, and no file is read for it, neither in `looks/` nor outside

#### Scenario: A look that is not there

- **WHEN** the file of lines holds `look paper` and `set font-size 15`, and `looks/paper` does not exist, or the person may not read it
- **THEN** the first line is left out with a fault of the kind `file` at `paper` that gives `looks/paper`, and the terminals are drawn at 15 points

#### Scenario: Two looks

- **WHEN** the file of lines holds `look paper` on line 1 and `look night` on line 4, and both looks exist
- **THEN** the look `paper` is applied, and line 4 is left out with a fault of the kind `duplicate` that gives both lines

#### Scenario: A fault inside a look

- **WHEN** `looks/paper` holds `set color-background-panel #fbf7ee` on line 1 and `set color-background-pannel #ffffff` on line 3
- **THEN** the panel is `#fbf7ee`, and the line 3 is left out with a fault of the kind `unknown-name` that gives the place `looks/paper:3:5` and `color-background-panel`

#### Scenario: A look without a name, and with two

- **WHEN** the file of lines holds, one at a time, `look` and `look paper night`
- **THEN** each is left out with a fault of the kind `arguments`

### Requirement: The settings name the file of lines for an option that a line sets

For the settings of the spec `settings` the file of lines is a file of the person: the row of an option that a line sets shows the value and `hanjirc에서 정한 값이에요`, and offers nothing. A line that was left out sets nothing.

#### Scenario: A line sets the size

- **WHEN** the file of lines holds `set font-size 15`, and the person opens the settings
- **THEN** the row `글자 크기` shows 15 and `hanjirc에서 정한 값이에요`, and offers neither `−` nor `+`

#### Scenario: The line was left out

- **WHEN** the file of lines holds `set font-size 5`, and the person opens the settings
- **THEN** the row `글자 크기` shows the size of the default configuration and offers `−` and `+`

### Requirement: `hanji lines` prints the lines of the default configuration

`hanji lines` prints one line for each thing that a line may set, with what the default configuration sets: a `set` line for each option of the tables of this spec, for each token and for each colour of the terminals, with one colour where both appearances have the same and two where they differ, and a `bind` line for each default key. A colour of which the default configuration has none is printed as `off`, and so is the relay. An option that the default configuration sets to an empty list, which the families of a font are on Windows, has no line. It reads no file of the person, opens no window, asks nothing of a holder or of a running app, and ends with 0. Its output is a file of lines that leaves no line out and changes nothing of the default configuration. Called with a word it names the word and ends with 2.

#### Scenario: The lines of the default configuration

- **WHEN** `hanji lines` is called on macOS while the app and the holder run
- **THEN** it prints 19 lines for the options, 61 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set start-maximised off`, `set font-size 14`, `set window-padding-x 8`, `set bright-bold off`, `set quick-terminal-position top`, `set quick-terminal-size 40%`, `set quick-terminal-autohide on`, `set relay off`, `set color-background-raised #f6f6f8 #222226`, `set color-background-shown #cfcfd8 #3f3f46`, `set size-drawer 40%`, `set terminal-bold off`, `set terminal-cursor-text off`, `set terminal-selection-text off`, `set terminal-color-1 #c23621`, `bind cmd+t new-tab` and `bind cmd+1 select-tab-at 1`, none of them a line with `global:`, and ends with 0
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
- **THEN** it prints 18 lines for the options, none of them a line of `font-families`, 61 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set font-size 14`, `set relay off` and `bind cmd+t new-tab`, and ends with 0
- **AND** no window opens, and neither the app nor the holder gets a request

#### Scenario: The output on Windows is a file of lines

- **WHEN** the output of `hanji lines` on Windows is saved as the file of lines of a folder without another file, and that folder is read as a configuration
- **THEN** `hanji check` ends with 0 and names no line, and the configuration describes no family of a font

### Requirement: The settings take the colours that a line gives the panel

While a line of the person that is applied, in the file of lines or in its look, sets `color-background-panel`, each of `color-background-page`, `color-background-raised` and `color-background-track` that none sets has the colours of `color-background-panel`, and `color-background-thumb`, when none sets it, those of `color-background-shown`, that of the light appearance and that of the dark one. A line that was saved from the output of `hanji lines` is a line of the person as each other one: where it sets one of the four, that one keeps its colour when the person changes the line for the panel.

#### Scenario: A panel without a raised surface

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e` and `set color-text-primary #cdd6f4`, and the person opens the settings
- **THEN** the settings and their groups have the background `#1e1e2e` in the light and in the dark appearance
- **AND** the tracks have it too, and the chosen choices `#cfcfd8` in the light appearance and `#3f3f46` in the dark one

#### Scenario: A panel, and a colour for the shown tab

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e` and `set color-background-shown #45475a`, and in another case a line `set color-background-thumb #585b70` and a line `set color-background-track #313244` too
- **THEN** the chosen choices have the background `#45475a` in both appearances and the tracks `#1e1e2e`, and in the other case `#585b70` and `#313244`

#### Scenario: A panel of a look

- **WHEN** `looks/paper` holds `set color-background-panel #fbf7ee #2a2620`, the file of lines holds `look paper`, and neither sets `color-background-page` or `color-background-raised`
- **THEN** the settings and their groups have the background `#fbf7ee` in the light appearance and `#2a2620` in the dark one

#### Scenario: A line for each of the two

- **WHEN** the file of lines holds `set color-background-raised #ffffff #333333` and `set color-background-panel #eeeeee #222222`, in this order, and in another case in the other order
- **THEN** the groups of the settings have the background `#ffffff` in the light appearance and `#333333` in the dark one, and the settings themselves and the tracks `#eeeeee` and `#222222`, each time

#### Scenario: One of the two in the look and the other in the file

- **WHEN** `looks/paper` holds `set color-background-raised #ffffff`, and the file of lines holds `look paper` and `set color-background-panel #eeeeee`, and in another case the look holds the line for the panel and the file the one for the raised surface
- **THEN** the groups of the settings have the background `#ffffff` in both appearances, each time
- **AND** with a line for `color-background-page` in the place of the one for the raised surface the settings themselves have `#ffffff`, and their groups `#eeeeee`, each time

#### Scenario: A line for the panel that was left out

- **WHEN** the file of lines holds `set color-background-panel red`
- **THEN** the groups of the settings have the background `#f6f6f8` in the light appearance and `#222226` in the dark one, and the settings themselves `#ffffff` and `#18181a`

#### Scenario: A line for the raised surface that was left out

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e`, `set color-background-raised red` and `set color-background-page red`
- **THEN** the settings and their groups have the background `#1e1e2e` in the light and in the dark appearance

#### Scenario: The whole output of `hanji lines` with another panel

- **WHEN** the person saves the whole output of `hanji lines` as their file of lines, and changes its lines for the panel and for the text to `set color-background-panel #1e1e2e` and `set color-text-primary #cdd6f4`
- **THEN** the agent list has the background `#1e1e2e` in both appearances, the settings the `#ffffff` of the printed line in the light appearance and its `#18181a` in the dark one, and their groups the `#f6f6f8` and the `#222226` of theirs

#### Scenario: A line for the page

- **WHEN** the file of lines holds `set color-background-page #ffffff #111111` and `set color-background-panel #eeeeee #222222`, in this order, and in another case in the other order
- **THEN** the settings have the background `#ffffff` in the light appearance and `#111111` in the dark one, and their groups `#eeeeee` and `#222222`, each time
