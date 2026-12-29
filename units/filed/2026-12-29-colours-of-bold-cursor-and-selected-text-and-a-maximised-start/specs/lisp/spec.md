# lisp

## ADDED Requirements

### Requirement: Three colours of a terminal can be left out

The entries `:bold`, `:cursor-text` and `:selection-text` of `:light-colors` and `:dark-colors` take a colour, or `#f` for none. The default configuration gives none of the three, so a table that leaves one out has none either. What is drawn in each of them, and how it is drawn without one, is in the spec `window`.

#### Scenario: The three colours of one appearance

- **WHEN** a file sets `:dark-colors` to a table with `:bold` `"#ffaa00"`, `:cursor-text` `"#101010"` and `:selection-text` `"#fefefe"` alone
- **THEN** while macOS is dark, bold text without a colour of the program, the character under a filled block cursor and selected text have these colours, and while it is light the terminals are drawn as without the table

#### Scenario: `#f` for each of the three

- **WHEN** a file sets `:light-colors` and `:dark-colors` each to a table whose `:bold`, `:cursor-text` and `:selection-text` are `#f`
- **THEN** the configuration comes into force, and the terminals are drawn as without the two tables, while macOS is light and while it is dark

#### Scenario: One of the three alone

- **WHEN** files set `:dark-colors`, one in each file, to a table with `:bold` alone, with `:cursor-text` alone and with `:selection-text` alone, and macOS is dark
- **THEN** with each file the text that its entry is for has that colour, and the text that the two others are for is drawn as without the table

## MODIFIED Requirements

### Requirement: Options set what is not drawn by a part

`(set-options! ...)` takes these properties. A property that it does not know, and a value outside the range, is an error at that property.

| Property | Value |
| --- | --- |
| `:new-tab-folder` | a string, an absolute path or one that starts with `~/`, the home folder on the computer of the holder |
| `:new-tab-command` | the start command of a new tab, a list of strings with the program and its arguments, 1,024 arguments at most; more are an error of the kind `value` that gives the limit, for the resume command and for the commands of `open-tab` too |
| `:new-tab-resume-command` | the resume command of a new tab, such a list with `{session}` where the session goes, or `#f` for none |
| `:start-agents` | `:when-shown` or `:at-once`, when the agents of the tabs that are `off` start, as the spec `tabs` says |
| `:start-maximised` | `#t` or `#f`, whether the window fills its screen when the app starts, as the specs `window` and `windows` say |
| `:notifications` | `#t` or `#f`, whether a tab calls for the person outside the window, as the spec `attention` says |
| `:font-families` | a list of strings, the fonts of the terminals in the order in which a letter is looked for |
| `:font-size` | a number from 6 to 72, in points |
| `:bright-bold` | `#t` or `#f`, whether bold text in one of the named colours 0 to 7 is drawn in the bright one, as the spec `window` says |
| `:light-colors`, `:dark-colors` | a table with any of `:foreground`, `:bold`, `:background`, `:cursor`, `:cursor-text`, `:selection`, `:selection-text` and `:palette`, a list of 16 colours |
| `:opacity` | a number from 0.2 to 1, of the default background |
| `:cursor-shape` | `:block`, `:bar` or `:underline`, while a program sets none |
| `:cursor-blink`, `:copy-on-select` | `#t` or `#f` |
| `:option-key` | `:alt`, or `:characters` for the characters that macOS gives |

`(claude-command)` and `(claude-resume-command)` give the two commands that hanji ships for Claude Code, whose work is in the spec `tabs`. The default configuration sets `:notifications` to `#t`, and `:start-maximised` and `:bright-bold` to `#f`.

#### Scenario: The folder and the command of a new tab

- **WHEN** a file holds `(set-options! :new-tab-folder "~/work" :new-tab-command '("claude"))` and a tab is opened without properties
- **THEN** the holder is asked for a tab with the folder `~/work` and the program `claude` without arguments

#### Scenario: The commands for Claude Code by their names

- **WHEN** a file sets `:new-tab-command` to `(claude-command)` and `:new-tab-resume-command` to `(claude-resume-command)`
- **THEN** a new tab has the start command and the resume command that hanji ships for Claude Code

#### Scenario: A property that does not exist

- **WHEN** a file holds `(set-options! :font-sise 14)`
- **THEN** loading ends with an error at `:font-sise`

#### Scenario: A value that is not among those of the option

- **WHEN** a file holds `(set-options! :start-agents #t)`
- **THEN** loading ends with an error at that value that names `:when-shown` and `:at-once`

#### Scenario: A command written as one string

- **WHEN** a file holds `(set-options! :new-tab-command "claude --resume")`
- **THEN** loading ends with an error that says that a list of strings is expected and shows `'("claude" "--resume")`

#### Scenario: A command with more arguments than the holder takes

- **WHEN** a file sets `:new-tab-command` or `:new-tab-resume-command` to a program with 1,025 arguments, or a command calls `open-tab` with such a command
- **THEN** it ends with an error of the kind `value` that gives 1,024, no tab is asked for, and a program with 1,024 arguments is taken

#### Scenario: A value that each of the other options refuses

- **WHEN** a file sets `:new-tab-folder` to `"work"`, `:new-tab-resume-command` to `"claude"`, `:notifications` to `:done`, `:font-families` to `"Menlo"`, `:font-size` to 5, `:light-colors` to a table with `:text`, `:dark-colors` to one whose `:palette` holds 15 colours, `:opacity` to 0.1, `:cursor-shape` to `:box`, `:start-maximised`, `:bright-bold`, `:cursor-blink` or `:copy-on-select` to 1, or `:option-key` to `:meta`
- **THEN** loading ends with an error at that value that gives what the option takes

#### Scenario: The ends of the size and of the opacity

- **WHEN** files set `:font-size` to 6, 72 and 73, and `:opacity` to 0.2, 1 and 1.1, one in each file
- **THEN** 6, 72, 0.2 and 1 are taken, and loading ends for 73 and for 1.1 with an error at that value that gives what the option takes

#### Scenario: A table with some of the colours

- **WHEN** a file sets `:dark-colors` to a table with `:foreground` and `:cursor` alone, and macOS is dark
- **THEN** the configuration comes into force, and the text and the cursor of the terminals have these two colours

#### Scenario: The home folder of another computer

- **WHEN** a file sets `:new-tab-folder` to `"~/work"`, the window shows 회사 맥, on which the home folder of the user has another path than on this computer, and a tab is opened without properties
- **THEN** the tab opens in the folder `work` of the home folder on 회사 맥

#### Scenario: An absolute folder and a resume command of the user

- **WHEN** a file holds `(set-options! :new-tab-folder "/usr/share" :new-tab-command '("codex") :new-tab-resume-command '("codex" "resume" "{session}"))` and a tab is opened without properties, and another file sets the resume command to `#f`
- **THEN** the holder is asked for a tab with that folder and these two commands, and with the other file for one without a resume command

#### Scenario: When the agents start

- **WHEN** the app starts with three tabs that are `off`, once with `:start-agents` `:when-shown` and once with `:at-once`
- **THEN** the agent of the shown tab alone starts the first time, and all three the second time

#### Scenario: The look of the terminals

- **WHEN** a file sets `:font-families` to `'("Hack" "Menlo")`, both of which are installed, `:font-size` to 16, `:opacity` to 0.8, and in the colours for the present appearance `:foreground`, `:bold`, `:background`, `:cursor`, `:cursor-text`, `:selection`, `:selection-text` and `:palette`
- **THEN** the terminals are drawn in Hack at 16 points, a letter that Hack lacks and Menlo has is drawn in Menlo, and the default background is drawn at 0.8
- **AND** the text, bold text without a colour of the program, the background, the cursor, the character under a filled block cursor, the selection, selected text and the 16 named colours are those of the table

#### Scenario: The maximised start and the bright bold text are on

- **WHEN** a file sets `:start-maximised` and `:bright-bold` to `#t`, the app starts, and a program writes bold text in the named colour 1
- **THEN** the window fills its screen from the first moment that it is seen, and the text is drawn in the named colour 9

#### Scenario: The maximised start and the bright bold text are off

- **WHEN** the app starts on a screen with room for a window of 1200 by 800 points, once without a configuration of the user and once with a file that sets `:start-maximised` and `:bright-bold` to `#f`, and a program writes bold text in the named colour 1
- **THEN** each time the window opens at 1200 by 800 points, and the text is drawn in the named colour 1

#### Scenario: The cursor, the copy and the Option key

- **WHEN** a file sets `:cursor-shape` to `:bar`, `:cursor-blink` to `#t`, `:copy-on-select` to `#f` and `:option-key` to `:characters`
- **THEN** the cursor of a program that sets none is a bar that blinks, the end of a selection leaves the clipboard as it was, and Option with a letter types the character that macOS gives

#### Scenario: The other values of the cursor, the copy and the Option key

- **WHEN** a file sets `:cursor-shape` to `:block` or `:underline`, `:cursor-blink` to `#f`, `:copy-on-select` to `#t` and `:option-key` to `:alt`
- **THEN** the cursor of a program that sets none has that shape and does not blink, the end of a selection copies it, and Option with a letter is sent as that letter with Alt

#### Scenario: The calling of a tab

- **WHEN** a tab begins to wait while another app is in front, once without a configuration of the user and once with a file that sets `:notifications` to `#f`
- **THEN** the tab calls the first time, as the spec `attention` says, and not the second time

#### Scenario: A program sets the shape of its cursor

- **WHEN** a file sets `:cursor-shape` to `:underline`, and a program sets a bar
- **THEN** the cursor of that program is a bar

### Requirement: A colour is written as `#rrggbb` or `#rrggbbaa`

A colour of an option or of a node is a string of one of these two forms in hexadecimal digits. Another value is an error at that value, but for the `#f` of the requirement `Three colours of a terminal can be left out`. In `:light-colors` and `:dark-colors` last digits `aa` other than `ff` are an error that names `:opacity`, because the colours of a terminal are opaque and `:opacity` alone lets the desktop through.

#### Scenario: A colour that is no colour

- **WHEN** a file gives `:background` the string `"dark"`
- **THEN** loading ends with an error at that value that gives the two forms of a colour

#### Scenario: `#f` for a colour that the terminals always have

- **WHEN** a file gives `:foreground`, `:cursor` or `:selection` in `:light-colors` the value `#f`
- **THEN** loading ends with an error at that value that gives the two forms of a colour

#### Scenario: A colour of a node that is no colour

- **WHEN** a part gives a row the `:background` `"#33669"` or `"#33669g"`
- **THEN** its building ends with an error at that value that gives the two forms of a colour

#### Scenario: A colour of a terminal that is not opaque

- **WHEN** files give `:background`, one in each file, the string `"#00000080"` in `:dark-colors`, `"#ffffff80"` in `:light-colors` and `"#000000ff"` in `:dark-colors`
- **THEN** loading ends for the first two with an error at that value that names `:opacity`, and the third is taken and gives the background `#000000` while macOS is dark

#### Scenario: Both forms of a colour

- **WHEN** a part gives a row the `:background` `"#336699"` and another row `"#33669980"`
- **THEN** the first is drawn opaque in that colour, and the second lets half of what is behind it through

