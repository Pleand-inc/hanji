## MODIFIED Requirements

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
- **THEN** the rows of the agent list stand 6 points apart, the corners of a row are square, and the second line of a row that does not ask for the person is drawn in `#777777` in both appearances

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
