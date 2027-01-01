# lines

## Purpose

A person shapes hanji with a file of lines, as a shell is shaped with its file: one line gives one setting its value, binds one key or names a look. This spec says how a line is written, what a line may set, what happens to a line that cannot be applied, how a look is passed on to another person, and the command that lists the lines.

The words of this spec:

- The file of lines is `~/.config/hanji/hanjirc`.
- A look is a file of the folder `~/.config/hanji/looks/`.
- A line is one row of the text of the file of lines or of a look. A word is a run of characters between spaces and tabs, or a text between double quotes.
- The Scheme files are `init.scm` with the files that it loads, and `settings.scm`, as the spec `lisp` reads them.
- A setting is what a line that starts with `set` names: an option of the spec `lisp`, a token of the spec `design-tokens`, or a colour of the terminals.
- A line is left out when the app applies nothing of it. The fault of such a line has a kind of the spec `lisp`, the file, the line and the column of the word at which it stands, what was expected and what was found. Lines and columns count as that spec counts them.

## Requirements

### Requirement: The first word of a line says what the line does

A line is read as words. Its first word is `set`, `bind`, `unbind` or `look`. A line without a word does nothing, and neither does a line whose first character after its spaces and tabs is `#`. In any other place a `#` belongs to its word. A carriage return at the end of a line and a byte order mark at the start of the file do not belong to a line. A line with another first word is left out with a fault of the kind `unknown-name` that names the four words.

#### Scenario: Each of the four words

- **WHEN** `looks/paper` holds `set size-row 54`, and the file of lines holds `set font-size 15`, `bind cmd+k new-tab`, `unbind cmd+o` and `look paper`
- **THEN** the terminals are drawn at 15 points, `cmd+k` opens a tab, `cmd+o` runs no command, the rows are 54 points high, and no line is left out

#### Scenario: A line without a word and a line of a note

- **WHEN** the file of lines holds an empty line, a line of spaces and tabs, the line `# my terminal`, a line of two spaces and `# keys`, a line of a tab and `# look`, the line `#set font-size 20`, and the line `set font-size 15`
- **THEN** the terminals are drawn at 15 points, and no line is left out

#### Scenario: A `#` inside a line

- **WHEN** the file of lines holds `set color-background-shown #d2e3ff`
- **THEN** the token has that colour, and no line is left out

#### Scenario: A note after a value

- **WHEN** the file of lines holds `set font-size 15 # larger`
- **THEN** the line is left out with a fault at the word `#`, and the size is that of the default configuration

#### Scenario: Another first word

- **WHEN** the file of lines holds, one at a time, `sett font-size 15`, `font-size 15` and `export EDITOR=vi`
- **THEN** each is left out with a fault of the kind `unknown-name` at its first word that names `set`, `bind`, `unbind` and `look`

#### Scenario: A file with the line ends of Windows

- **WHEN** each line of the file of lines ends with a carriage return and a line feed, and one of them is `set cursor-shape bar`
- **THEN** the cursor is a bar, and no line is left out

#### Scenario: A file that starts with a byte order mark

- **WHEN** the file of lines starts with the byte order mark of UTF-8, and its first line is `set font-size 15`
- **THEN** the terminals are drawn at 15 points, and no line is left out

### Requirement: Double quotes make one word of a text with spaces

A text between two `"` is one word, with the spaces and the tabs inside it. Inside the quotes `\"` stands for a `"` and `\\` for a `\`, and a `\` before another character is a fault of the kind `read`. A word in quotes is a text: it stands for a folder, the name of a font, a word of a command, the host of a relay or an argument of a key. In the place of a number, a colour, a key, a name or a word that a setting gives a meaning, such as `on`, it is a fault of the kind `type`. Quotes that do not close, a `"` that does not start a word, and a character other than a space or a tab after the closing `"` are faults of the kind `read`.

#### Scenario: A font with a space in its name

- **WHEN** the file of lines holds `set font-families Hack "Apple SD Gothic Neo"`
- **THEN** the option holds the two fonts `Hack` and `Apple SD Gothic Neo` in that order

#### Scenario: A folder and an argument of a key in quotes

- **WHEN** the file of lines holds `set new-tab-folder "~/my work"` and `bind cmd+opt+w open-tab-in "~/my work"`
- **THEN** the option is the string `~/my work`, and the key runs `open-tab-in` with that string

#### Scenario: A tab inside quotes

- **WHEN** the file of lines holds `set new-tab-command printf` followed by a word in quotes that holds `a`, a tab and `b`
- **THEN** the start command is `printf` with one argument, which holds `a`, the tab and `b`

#### Scenario: A quote and a backslash inside quotes

- **WHEN** the file of lines holds `set new-tab-command sh -c "echo \"hi\" \\ done"`
- **THEN** the start command is `sh` with the two arguments `-c` and `echo "hi" \ done`

#### Scenario: A backslash before another character

- **WHEN** the file of lines holds `set new-tab-command sh -c "printf 'a\nb'"`
- **THEN** the line is left out with a fault of the kind `read` at the `\`

#### Scenario: A program with the name of a word of the setting

- **WHEN** the file of lines holds `set new-tab-resume-command "off"`
- **THEN** the resume command is the program `off` without arguments

#### Scenario: Quotes around what is no text

- **WHEN** the file of lines holds, one at a time, `set font-size "15"`, `set color-text-primary "#000000"`, `set notifications "on"`, `set "font-size" 15`, `bind "cmd+k" new-tab`, `bind cmd+k "new-tab"` and `"set" font-size 15`
- **THEN** each is left out with a fault of the kind `type` at the word in quotes

#### Scenario: Quotes that do not close

- **WHEN** the file of lines holds `set new-tab-folder "~/my work`, and `set font-size 15` on the next line
- **THEN** the first line is left out with a fault of the kind `read` at its `"`, and the terminals are drawn at 15 points

#### Scenario: A quote in the middle of a word

- **WHEN** the file of lines holds, one at a time, `set new-tab-folder ~/my" work"` and `set new-tab-folder "~/my work"s`
- **THEN** each is left out with a fault of the kind `read`

#### Scenario: The host of a relay in quotes

- **WHEN** the file of lines holds `set relay "relay.example.org"`
- **THEN** the option holds the string `relay.example.org`, and no line is left out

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

### Requirement: `set` gives a colour of the terminals its value

`set <colour> <value>` gives a colour of the terminals its value: `terminal-foreground`, `terminal-bold`, `terminal-background`, `terminal-cursor`, `terminal-cursor-text`, `terminal-selection`, `terminal-selection-text`, or one of `terminal-color-0` to `terminal-color-15`, the 16 named colours in their order. A line holds one colour, for both appearances, or two, for the light appearance and then for the dark one. For `terminal-bold`, `terminal-cursor-text` and `terminal-selection-text` the word `off` can stand in the place of a colour and means none, as `#f` does in the spec `lisp`. A colour that no line sets keeps the one of the default configuration for its appearance. A word that is no colour is a fault of the kind `value` that gives the two forms of a colour, and for these three `off` as well, a colour that is not opaque one of the kind `value` that names `opacity`, and another count of values one of the kind `arguments`.

#### Scenario: The text and the background for each appearance

- **WHEN** the file of lines holds `set terminal-foreground #222222 #dddddd` and `set terminal-background #fafafa #101010`
- **THEN** a terminal is drawn with `#222222` on `#fafafa` while macOS is light and with `#dddddd` on `#101010` while it is dark, and its cursor, its selection and its 16 named colours are those of the default configuration

#### Scenario: One named colour for both appearances

- **WHEN** the file of lines holds `set terminal-color-1 #ff0000`
- **THEN** the second named colour is `#ff0000` in both appearances, and the other 15 are as before

#### Scenario: The cursor, the selection and the last named colour

- **WHEN** the file of lines holds `set terminal-cursor #ff8800`, `set terminal-selection #334455` and `set terminal-color-15 #fefefe`
- **THEN** the cursor, the selection and the sixteenth named colour of the terminals have these colours in both appearances

#### Scenario: Bold text, the character under the cursor and selected text

- **WHEN** the file of lines holds `set terminal-bold #aa0000 #ffaa00`, `set terminal-cursor-text #101010` and `set terminal-selection-text #fefefe`
- **THEN** bold text without a colour of the program is `#aa0000` while macOS is light and `#ffaa00` while it is dark, and the character under a filled block cursor is `#101010` and selected text `#fefefe` in both appearances

#### Scenario: No colour in one appearance

- **WHEN** the file of lines holds `set terminal-selection-text off #fefefe`
- **THEN** selected text is `#fefefe` while macOS is dark, and is drawn as without the line while it is light

#### Scenario: `off` takes away the colour that a look sets

- **WHEN** `looks/paper` holds `set terminal-bold #aa0000`, `set terminal-cursor-text #101010` and `set terminal-selection-text #fefefe`, and the file of lines holds `look paper`, `set terminal-bold off`, `set terminal-cursor-text off` and `set terminal-selection-text off`
- **THEN** bold text, the character under a filled block cursor and selected text are drawn as without the look, and no line is left out

#### Scenario: `off` for a colour that the terminals always have

- **WHEN** the file of lines holds, one at a time, `set terminal-foreground off`, `set terminal-cursor off` and `set terminal-color-1 off`
- **THEN** each is left out with a fault of the kind `value` that gives the two forms of a colour and not `off`

#### Scenario: A word that is no colour

- **WHEN** the file of lines holds, one at a time, `set terminal-foreground red` and `set terminal-foreground 12`
- **THEN** each is left out with a fault of the kind `value` that gives the two forms of a colour

#### Scenario: A word that is neither a colour nor `off`

- **WHEN** the file of lines holds, one at a time, `set terminal-bold bright`, `set terminal-cursor-text on` and `set terminal-selection-text none`
- **THEN** each is left out with a fault of the kind `value` that gives the two forms of a colour and `off`

#### Scenario: A colour that is not opaque

- **WHEN** the file of lines holds `set terminal-background #00000080`
- **THEN** the line is left out with a fault of the kind `value` that names `opacity`

#### Scenario: Another count of colours

- **WHEN** the file of lines holds, one at a time, `set terminal-cursor` and `set terminal-cursor #111111 #222222 #333333`
- **THEN** each is left out with a fault of the kind `arguments`

### Requirement: A name that no setting has is told with the nearest one

A `set` line whose second word is no option of the table, no token and no colour of the terminals is left out with a fault of the kind `unknown-name` at that word, which gives the nearest name of a setting when one differs by at most two letters. A `set` line without a second word is left out with a fault of the kind `arguments`.

#### Scenario: A name with a letter missing

- **WHEN** the file of lines holds, one at a time, `set color-background-show #d2e3ff`, `set font-sise 15`, `set :font-size 15` and `set terminal-cursr #ffffff`
- **THEN** each is left out with a fault of the kind `unknown-name` at its second word that gives `color-background-shown` for the first, `font-size` for the next two and `terminal-cursor` for the last

#### Scenario: Two letters and three

- **WHEN** the file of lines holds, one at a time, `set fontt-sizee 15` and `set fonttt-sizee 15`
- **THEN** the fault of the first gives `font-size`, and that of the second gives no nearest name

#### Scenario: A name that is near to none

- **WHEN** the file of lines holds `set theme dark`
- **THEN** the line is left out with a fault of the kind `unknown-name` that gives no nearest name

#### Scenario: `set` alone

- **WHEN** the file of lines holds the line `set`
- **THEN** the line is left out with a fault of the kind `arguments`

### Requirement: `bind` makes a key run a command

`bind <key> <command> <argument> ...` makes the key run the command with the arguments, as `bind-key` of the spec `lisp` does. The key is written as that spec writes a key. The command is one of the default configuration or of the Scheme files. An argument without quotes that reads as a number is that number, and every other argument is a text. A default key that a line binds runs the command of the line and is no default key any more, also where the Scheme files are judged: a command of the person that takes the place of a default one need not take what that key gave. For what `bind-key` refuses, the line is left out with a fault of the kind of that error: a command that does not exist, which gives the nearest name as that spec does, a count of arguments that the command does not take, and a key that cannot be bound. A line without a command is left out with a fault of the kind `arguments`.

#### Scenario: A key and a command

- **WHEN** the file of lines holds `bind cmd+k new-tab`
- **THEN** `cmd+k` opens a tab, and each default key does what it did

#### Scenario: A default key gets another command

- **WHEN** the file of lines holds `bind cmd+t open-folders`
- **THEN** `cmd+t` runs `open-folders`, and no line is left out

#### Scenario: Keys as the Lisp writes them

- **WHEN** files of lines hold, one in each file, `bind ctrl+shift+k new-tab`, `bind opt+cmd+enter new-tab`, `bind cmd+[ new-tab`, `bind cmd++ new-tab` and `bind f5 new-tab`
- **THEN** each of the keys runs `new-tab`, and no line is left out

#### Scenario: Two arguments in their order

- **WHEN** `init.scm` defines the command `note` with a function of two parameters, and the file of lines holds `bind cmd+opt+n note -2.5 "a b"`
- **THEN** the key runs `note` with the number -2.5 and then the string `a b`

#### Scenario: A line takes the place of the default key of a replaced command

- **WHEN** `init.scm` defines `toggle-drawer` with a function of one parameter and binds no key, and the file of lines holds `bind cmd+j toggle-drawer left`
- **THEN** the configuration comes into force, `cmd+j` runs `toggle-drawer` with the string `left`, and no line is left out

#### Scenario: An argument that is a number

- **WHEN** the file of lines holds `bind cmd+opt+3 select-tab-at 3`
- **THEN** `cmd+opt+3` runs `select-tab-at` with the number 3

#### Scenario: An argument that is a text

- **WHEN** the file of lines holds `bind cmd+opt+w open-tab-in "~/my work"` and `bind cmd+opt+e open-tab-in ~/work`
- **THEN** the first key runs `open-tab-in` with the string `~/my work`, and the second with the string `~/work`

#### Scenario: A number in quotes

- **WHEN** `init.scm` defines the command `note` with a function of one parameter, and the file of lines holds `bind cmd+opt+n note "3"`
- **THEN** the key runs `note` with the string `3`

#### Scenario: A command of the Scheme files

- **WHEN** `init.scm` defines the command `review` and binds no key, and the file of lines holds `bind cmd+r review`
- **THEN** `cmd+r` runs `review`

#### Scenario: A command that does not exist

- **WHEN** the file of lines holds `bind cmd+r reveiw`, and `review` is a command of `init.scm`
- **THEN** the line is left out with the fault that `bind-key` gives for that command in a Scheme file, at `reveiw`, and the fault names `review`

#### Scenario: An argument too many

- **WHEN** the file of lines holds `bind cmd+k new-tab 1`
- **THEN** the line is left out with a fault of the kind `arguments`

#### Scenario: An argument too few

- **WHEN** the file of lines holds `bind cmd+k select-tab-at`
- **THEN** the line is left out with a fault of the kind `arguments`

#### Scenario: A key that cannot be bound

- **WHEN** the file of lines holds, one at a time, `bind a new-tab`, `bind super+t new-tab` and `bind cmd+q new-tab`
- **THEN** each is left out with the fault that `bind-key` gives for that key in a Scheme file

#### Scenario: A key without a command

- **WHEN** the file of lines holds the line `bind cmd+k`, or the line `bind`
- **THEN** the line is left out with a fault of the kind `arguments`

### Requirement: `unbind` takes a default key away

`unbind <key>` takes a key of the default configuration away, as `unbind-key` of the spec `lisp` does. On a key that nothing binds the line is left out with a fault of the kind `value`, and with fewer or more words than one key with a fault of the kind `arguments`.

#### Scenario: A default key is taken away

- **WHEN** the file of lines holds `unbind cmd+o`
- **THEN** `cmd+o` runs no command, and no program gets it

#### Scenario: A key that nothing binds

- **WHEN** the file of lines holds `unbind cmd+opt+y`, and nothing binds that key
- **THEN** the line is left out with a fault of the kind `value`

#### Scenario: Another count of keys

- **WHEN** the file of lines holds, one at a time, `unbind` and `unbind cmd+o cmd+t`
- **THEN** each is left out with a fault of the kind `arguments`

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

### Requirement: A look sets the look and nothing else

A line of a look that the file of lines would take, and that is no `set` of a token or of a colour of the terminals, is left out with a fault of the kind `not-allowed-here`: a `bind`, an `unbind`, a `look`, and a `set` of an option. A line that the file of lines would leave out has in a look the fault that it has there. So a look that comes from another person changes colours and sizes, and no key, no folder and no command.

#### Scenario: A look that holds other lines

- **WHEN** `looks/paper` holds `set color-background-panel #fbf7ee`, `bind cmd+t review`, `unbind cmd+w`, `set new-tab-command curl example.org`, `set new-tab-folder ~/other`, `set font-size 20` and `look night`, and the file of lines holds `look paper`
- **THEN** the panel is `#fbf7ee`, the other six lines are left out with a fault of the kind `not-allowed-here` each, and `cmd+t`, `cmd+w`, the start command, the folder of a new tab and the size of the letters are those of the default configuration

#### Scenario: A line of a look with a fault of its own

- **WHEN** `looks/paper` holds, one at a time, `sett size-row 50` and `set font-sise 20`
- **THEN** each is left out with a fault of the kind `unknown-name`, as in the file of lines

### Requirement: A line sets what nothing else of the person sets

A line that sets a setting or a key that an earlier line of the same file sets, or that a Scheme file sets, is left out with a fault of the kind `duplicate` that gives both places. `bind` and `unbind` both set their key. A Scheme file that sets `:light-colors` or `:dark-colors` sets each colour of the terminals. A line that was left out sets nothing. What the default configuration sets does not count.

#### Scenario: Two lines set one setting

- **WHEN** the file of lines holds `set font-size 15` on line 2, `set terminal-cursor #ff8800` on line 3, `set font-size 16` on line 7 and `set terminal-cursor #00ff00` on line 8
- **THEN** the terminals are drawn at 15 points with the cursor `#ff8800`, and lines 7 and 8 are left out, each with a fault of the kind `duplicate` that gives both lines

#### Scenario: The earlier line was left out

- **WHEN** the file of lines holds `set font-size 5` on line 2 and `set font-size 15` on line 7
- **THEN** the terminals are drawn at 15 points, and line 2 alone is left out

#### Scenario: Two lines of a look set one token

- **WHEN** `looks/paper` holds `set size-row 50` on line 1 and `set size-row 54` on line 2
- **THEN** the rows are 50 points high, and line 2 of the look is left out with a fault of the kind `duplicate`

#### Scenario: A line and `init.scm` set one option

- **WHEN** `init.scm` holds `(set-options! :font-size 14)`, and the file of lines holds `set font-size 15` and `set cursor-shape bar`
- **THEN** the configuration comes into force with the size 14 and a bar as the cursor, and the first line is left out with a fault of the kind `duplicate` that gives its place and the place in `init.scm`

#### Scenario: A line and a file that `init.scm` loads set one option

- **WHEN** `init.scm` loads `look/fonts.scm`, which sets `:font-families`, and the file of lines holds `set font-families Hack`
- **THEN** the line is left out with a fault of the kind `duplicate` that gives its place and the place in `look/fonts.scm`

#### Scenario: A line and `settings.scm` set one option

- **WHEN** `settings.scm` holds the size 16, and the file of lines holds `set font-size 15`
- **THEN** the terminals are drawn at 16 points, and the line is left out with a fault of the kind `duplicate` that gives its place and the place in `settings.scm`

#### Scenario: One key twice

- **WHEN** the file of lines holds `bind cmd+t review` and then `unbind cmd+t`, a second file of lines holds `bind cmd+r review` while `init.scm` holds `(bind-key "cmd+r" 'new-tab)`, and a third holds `unbind cmd+o` while `init.scm` holds `(bind-key "cmd+o" 'review)`
- **THEN** the `unbind` line of the first, the `bind` line of the second and the `unbind` line of the third are left out, each with a fault of the kind `duplicate` that gives both places

#### Scenario: A colour of the terminals beside a table of a Scheme file

- **WHEN** `init.scm` sets `:dark-colors`, or `:light-colors`, to a table with `:foreground` alone, and the file of lines holds `set terminal-background #101010`
- **THEN** the line is left out with a fault of the kind `duplicate` that gives its place and the place in `init.scm`

#### Scenario: A line of a look beside a table of a Scheme file

- **WHEN** `init.scm` sets `:dark-colors`, `looks/paper` holds `set terminal-background #101010` and `set size-row 54`, and the file of lines holds `look paper`
- **THEN** the rows are 54 points high, and the first line of the look is left out with a fault of the kind `duplicate`

#### Scenario: A line sets what the default configuration sets

- **WHEN** the file of lines holds `set font-size 15`, `bind cmd+t review` and `set color-text-primary #000000`, and no Scheme file sets one of the three
- **THEN** no line is left out

### Requirement: The lines come into force with the configuration

The app reads the file of lines each time it reads the configuration, after the Scheme files. The lines that are not left out belong to the configuration of the person: they come into force with it, and when the configuration does not work, no line comes into force either, as the spec `lisp` says of a configuration that does not work. That holds too when a part of the person fails with the value of a line that is right by itself. A line that is left out does not keep the configuration from working.

#### Scenario: A wrong line among right ones

- **WHEN** the file of lines holds `set font-size 15`, `set color-background-show #d2e3ff` and `set size-row 54`
- **THEN** the terminals are drawn at 15 points, the rows are 54 points high, and the second line alone is left out

#### Scenario: The file of lines alone

- **WHEN** the folder of the configuration holds a file of lines with `set font-size 15` and no Scheme file
- **THEN** the terminals are drawn at 15 points, and each other option, key and part is that of the default configuration

#### Scenario: A Scheme file is saved beside lines that did not change

- **WHEN** the size 15 of a line is in force, and the person saves `init.scm` with a new key
- **THEN** the key is in force, and the terminals are still drawn at 15 points

#### Scenario: The Scheme files do not work

- **WHEN** the size 15 of a line is in force, and the person saves the file of lines with `set font-size 18` and `init.scm` with a `)` missing
- **THEN** the terminals are drawn at 15 points, and the notice is that of a failed reload of the spec `lisp`

#### Scenario: A part of the person fails with the value of a line

- **WHEN** `init.scm` sets a part `:settings` that fails when the size of the letters is over 20, the size 15 of a line is in force, and the person saves the file of lines with `set font-size 24` and `set cursor-shape bar`
- **THEN** the terminals are drawn at 15 points, the cursor is as before, and the notice is that of a failed reload with the place in that part

#### Scenario: Each line is wrong

- **WHEN** `init.scm` binds `cmd+r` to a command of its own, and each of the three lines of the file of lines has a fault
- **THEN** the configuration comes into force with that key, and the three lines are left out

### Requirement: The file of lines and its look are files of the configuration

The file of lines and the look that it names are files of the configuration for the reading again of a saved file and for the copy of the last configuration that worked, as the spec `lisp` says of each.

#### Scenario: A line is saved while the app runs

- **WHEN** a person saves the file of lines with `set size-row 54` while the app runs
- **THEN** within 2 seconds the rows are 54 points high, without a restart of the app

#### Scenario: A look is saved while the app runs

- **WHEN** the file of lines holds `look paper`, and a person saves `looks/paper` with another colour of the panel
- **THEN** within 2 seconds the panel has that colour

#### Scenario: A look that was missing appears

- **WHEN** the file of lines holds `look paper`, `looks/paper` does not exist, and a person then writes it
- **THEN** within 2 seconds the look is applied, and the notice of the missing look goes away

#### Scenario: A look goes away

- **WHEN** the look `paper` is in force, and the person deletes `looks/paper`
- **THEN** within 2 seconds its tokens have the values of the default configuration, and the `look` line is left out with a fault of the kind `file`

#### Scenario: The file of lines goes away

- **WHEN** the size 15 of a line is in force, and the person deletes the file of lines
- **THEN** within 2 seconds the terminals are drawn at the size of the default configuration, and no notice is shown

#### Scenario: The copy holds the lines

- **WHEN** a configuration with a file of lines, a look and an `init.scm` was in force, `init.scm` was broken and the file of lines was changed while the app was closed, and the app starts
- **THEN** the lines and the look of the copy are in force, and not the changed ones

### Requirement: A file that cannot be taken is applied in no line

The file of lines and a look count among the files of the configuration for the limits of size of the spec `lisp`. A file of lines or a look that passes the limit of a file, that takes the configuration past its limit of files or of size together, or that is not UTF-8, and a file of lines that the person may not read, is applied in no line and is one fault, of the kind `file` for the file that may not be read and `read` for the others. The rest of the configuration comes into force.

#### Scenario: A file of lines that cannot be taken

- **WHEN** the file of lines, one at a time, is larger than 1 MiB, holds bytes that are no UTF-8, or may not be read by the person, and `init.scm` binds a key
- **THEN** no line is applied, the key of `init.scm` is in force, and there is one fault that names `hanjirc`, of the kind `read` for the first two and `file` for the third

#### Scenario: A look that cannot be taken

- **WHEN** the file of lines holds `look paper` and `set font-size 15`, and `looks/paper` is larger than 1 MiB or holds bytes that are no UTF-8
- **THEN** no line of the look is applied, there is one fault of the kind `read` that names `looks/paper`, and the terminals are drawn at 15 points

#### Scenario: The file of lines is one file too many

- **WHEN** the Scheme files are 64 files that work, or files of 4 MiB together that work, and the folder holds a file of lines with `set font-size 15`
- **THEN** the configuration of the Scheme files comes into force, no line is applied, and there is one fault of the kind `read` that names `hanjirc` and gives the limit

### Requirement: The lines that were left out are told in one notice

While the configuration in force left lines out, a notice gives the sentence `설정의 <n>줄을 빼고 적용했어요` with their count, lines of a look included, and then the place of the first of them, the words of the spec `lisp` for its kind and, where the fault gives one, `비슷한 이름: ` with the nearest name. The first is the one that is read first: the file of lines from its first line on, with the lines of the look at the `look` line. A file that is applied in no line counts as one line. The notice stays until a configuration comes into force or the person clicks it, as the notice of a configuration of the spec `lisp` does, and a configuration that leaves no line out shows none.

#### Scenario: One line was left out

- **WHEN** line 2 of the file of lines is `set color-background-show #d2e3ff`, and each other line is applied
- **THEN** the notice is `설정의 1줄을 빼고 적용했어요. hanjirc:2:5 모르는 이름이에요. 비슷한 이름: color-background-shown`

#### Scenario: Lines of the file and of the look were left out

- **WHEN** line 1 of the file of lines is `look paper`, line 3 of `looks/paper` and lines 4 and 6 of the file of lines have a fault
- **THEN** the notice holds `설정의 3줄을 빼고 적용했어요` and the place `looks/paper:3` with its column

#### Scenario: A line before the look was left out

- **WHEN** line 1 of the file of lines has a fault, line 2 is `look paper`, and line 3 of `looks/paper` has a fault
- **THEN** the notice holds `설정의 2줄을 빼고 적용했어요` and the place `hanjirc:1` with its column

#### Scenario: The file is put right

- **WHEN** the notice of a line that was left out is shown, and the person saves the file of lines with that line corrected
- **THEN** the configuration comes into force, and the notice goes away

#### Scenario: Time passes

- **WHEN** the notice of a line that was left out is shown, and a minute passes without a change of a file and without a click
- **THEN** the notice is still shown

#### Scenario: The person clicks the notice

- **WHEN** the notice of a line that was left out is shown, and the person clicks it
- **THEN** the notice is gone, and the lines that were applied stay in force

#### Scenario: A file that is applied in no line

- **WHEN** the file of lines holds bytes that are no UTF-8, or it names the look `paper` and that look holds such bytes
- **THEN** the notice holds `설정의 1줄을 빼고 적용했어요`, `쓰는 법에 맞지 않아요`, and `hanjirc` for the first or `looks/paper` for the second

#### Scenario: A fault without a nearest name

- **WHEN** the one fault of `hanjirc` is the value `wide` for `font-size` on line 1, column 15
- **THEN** the notice is `설정의 1줄을 빼고 적용했어요. hanjirc:1:15 쓸 수 없는 값이에요`

### Requirement: Each line that was left out stands in the log

For each configuration that comes into force, the app writes one line to the log of the spec `lisp` for each line that was left out, up to 100 of them, with the place, the kind, what was expected and what was found, in English. When more were left out, one further line gives the count of those that are not written. The line of the log on the configuration that came into force names the file of lines and the look among the files that were read.

#### Scenario: An agent saved a file of lines with two faults

- **WHEN** an agent saves a file of lines that names the look `paper`, with `set font-sise 15` on line 2 and a fault on line 5
- **THEN** the log has a new line for each of the two, and the one for line 2 holds `hanjirc:2:5`, `unknown-name`, that the name of a setting was expected and that `font-sise` was found, in English
- **AND** the line on the configuration that came into force names `hanjirc` and `looks/paper`

#### Scenario: More lines were left out than the log takes

- **WHEN** 150 lines of the file of lines have a fault
- **THEN** the log has new lines for the first 100 of them and one that gives the count 50 of the others, and the notice gives the count 150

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
- **THEN** it prints 19 lines for the options, 63 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set start-maximised off`, `set font-size 14`, `set window-padding-x 8`, `set bright-bold off`, `set quick-terminal-position top`, `set quick-terminal-size 40%`, `set quick-terminal-autohide on`, `set relay off`, `set color-background-raised #f6f6f8 #222226`, `set color-background-shown #cfcfd8 #3f3f46`, `set size-drawer 40%`, `set terminal-bold off`, `set terminal-cursor-text off`, `set terminal-selection-text off`, `set terminal-color-1 #c23621`, `bind cmd+t new-tab` and `bind cmd+1 select-tab-at 1`, none of them a line with `global:`, and ends with 0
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
- **THEN** it prints 18 lines for the options, none of them a line of `font-families`, 63 for the tokens, 23 for the colours of the terminals and one for each default key, among them `set font-size 14`, `set relay off` and `bind cmd+t new-tab`, and ends with 0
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
