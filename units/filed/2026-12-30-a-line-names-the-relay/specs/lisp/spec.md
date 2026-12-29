# lisp

## ADDED Requirements

### Requirement: The option `:relay` takes the name of a host

A string for `:relay` is the name of a host, alone or with `wss://` before it. The name has at most 253 characters and is made of parts with a `.` between two of them. A part has 1 to 63 of the letters `a` to `z` in either case, the digits and `-`, and neither starts nor ends with `-`. The last part is no number, also none of base 16 that starts with `0x`, so an address made of numbers is no name. Two strings that differ in the case of the letters or in `wss://` name the same relay. Any other string is an error of the kind `value` at that string that gives what the option takes: another scheme, a path, a port, an address made of numbers and an empty string among them.

#### Scenario: A host

- **WHEN** files set `:relay` to `"relay.example.org"`, `"relay-2.example.org"` and `"relay"`, one in each file
- **THEN** each configuration works, and the relay is the host of that name

#### Scenario: A host with the scheme that hanji uses

- **WHEN** a file sets `:relay` to `"wss://relay.example.org"`, and another one to `"WSS://Relay.Example.org"`
- **THEN** both configurations work, and in both the relay is the host `relay.example.org`

#### Scenario: Another scheme, a path or a port

- **WHEN** files set `:relay` to `"ws://relay.example.org"`, `"http://relay.example.org"`, `"https://relay.example.org"`, `"relay.example.org/"`, `"relay.example.org/group"`, `"wss://relay.example.org/other"`, `"relay.example.org:443"` and `"relay.example.org:8443"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string that gives what the option takes

#### Scenario: An address made of numbers

- **WHEN** files set `:relay` to `"192.0.2.1"`, `"[2001:db8::1]"` and `"relay.0x7f"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string

#### Scenario: A name whose last part is a number

- **WHEN** files set `:relay` to `"relay.7"`, `"relay.example.42"` and `"7"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string

#### Scenario: A text that is no name

- **WHEN** files set `:relay` to `""`, `"wss://"`, `"relay example"`, `"relay..example.org"`, `"relay.example.org."`, `"-relay.example.org"`, `"relay-.example.org"`, `"my_relay.example.org"` and `"중계.example.org"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string

#### Scenario: The ends of the lengths

- **WHEN** files set `:relay` to a name whose first part has 63 letters, to one whose first part has 64, to a name of 253 characters and to one of 254, one in each file
- **THEN** the first and the third are taken, and loading ends for the other two with an error of the kind `value`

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
| `:relay` | a string, the host of the relay of the spec `remote`, as the requirement "The option `:relay` takes the name of a host" says, or `#f` for none |

`(claude-command)` and `(claude-resume-command)` give the two commands that hanji ships for Claude Code, whose work is in the spec `tabs`. The default configuration sets `:notifications` to `#t`, and `:start-maximised`, `:bright-bold` and `:relay` to `#f`.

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

- **WHEN** a file sets `:new-tab-folder` to `"work"`, `:new-tab-resume-command` to `"claude"`, `:notifications` to `:done`, `:font-families` to `"Menlo"`, `:font-size` to 5, `:light-colors` to a table with `:text`, `:dark-colors` to one whose `:palette` holds 15 colours, `:opacity` to 0.1, `:cursor-shape` to `:box`, `:start-maximised`, `:bright-bold`, `:cursor-blink` or `:copy-on-select` to 1, `:option-key` to `:meta`, or `:relay` to `:off` or to `#t`
- **THEN** loading ends with an error at that value that gives what the option takes

#### Scenario: No relay in a Scheme file

- **WHEN** a file sets `:relay` to `#f`
- **THEN** the configuration works, and names no relay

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

### Requirement: The Lisp reaches nothing but the operations

No name of the language or of the app reads or writes a file, opens a connection, starts a program, reads a variable of the environment, reads a clock or gives a random number. The exceptions are:

- `load`, which reads the files of the configuration;
- `open-tab`, `open-drawer` and `open-tab-in-configuration`, which ask the holder to start a program in a terminal;
- `select-tab` and `close-tab`, after which the app asks the holder to start the agent of the tab that the window then shows when that tab is `off`, as the spec `tabs` says;
- `send-text` and `paste`, which give input to the program of a terminal, so that a shell runs the commands in it;
- `log-message`, which writes to the log;
- `save-option`, `edit-configuration` and `open-tab-in-configuration`, which write the files that the spec `settings` names, into the folder of the configuration;
- `edit-configuration`, which has macOS open `init.scm` in an app;
- `used-folders`, which gives folders that the app read from a file of its own, and `choose-folder` and `choose-font`, which give what the user chose among the folders and the fonts of the computer.

When an operation shows another tab of this computer, the app keeps the number of that tab in a file of its own, because it shows again the tab it showed last, as the spec `tabs` says. When one opens a tab of this computer, the app keeps the folder in another such file, as that spec says too. When a configuration of the person comes into force, the app keeps the relay that it names, or that it names none, in a file of its own beside the copy of that configuration, because what the person named last goes on while the default configuration is in force, as the spec `remote` says.

#### Scenario: The names are listed

- **WHEN** the list of all names of `hanji names` is compared with the names in this spec
- **THEN** the two hold the same names

#### Scenario: What the names reach

- **WHEN** each name of the language and of the app is called with accepted arguments, with a holder of the tests
- **THEN** the app opens no file but those of the configuration, their copy, the file with the relay beside that copy, the files that the spec `settings` has it write, the log, the one in which it keeps the tab that it showed last and the one with the folders used before, opens no connection to another computer and none to a program of this computer but the holder, and starts no program
- **AND** the holder gets input for a terminal from `send-text` and `paste` alone, and macOS is asked to open `init.scm` and no other file, by `edit-configuration` alone

#### Scenario: The environment, the time and chance change no result

- **WHEN** each name of the language and of the app is called with the same arguments in two runs of the app, which have different variables in their environment and start at different times, with the same holder of the tests and the same files of the app
- **THEN** each call gives the same in both runs

#### Scenario: The names after which the holder starts a program

- **WHEN** a command calls `(select-tab 3)` for a tab that is `off`, another closes the shown tab, after which the window shows the tab 4, which is `off` too, and each other name of the app is called while the agent of the shown tab runs
- **THEN** the holder is asked to start the agent of the tab 3 and that of the tab 4, and apart from these a program for `open-tab`, `open-drawer` and `open-tab-in-configuration` alone

#### Scenario: The number of the shown tab is kept

- **WHEN** a command calls `(select-tab 2)` while the window shows this computer, and another calls `(select-tab 3)` while it shows `회사 맥`
- **THEN** the file in which the app keeps the tab that it showed last holds 2 after the first command and after the second

#### Scenario: The folder of an opened tab is kept

- **WHEN** a command calls `(open-tab :folder "~/shop")` while the window shows this computer, and another calls `(open-tab :folder "~/blog")` while it shows `회사 맥`
- **THEN** the file in which the app keeps the folders used before holds `~/shop` and not `~/blog`

#### Scenario: The relay of the person is kept

- **WHEN** a configuration of the person that names `relay.example.org` came into force, and the app is started with the default configuration
- **THEN** that app uses `relay.example.org`

#### Scenario: That the person names no relay is kept

- **WHEN** a configuration of the person that names `relay.example.org` came into force, after it one whose file of lines holds `set relay off`, and the app is then started with the default configuration
- **THEN** that app uses no relay

#### Scenario: What is given of the folders and the fonts of the computer

- **WHEN** commands call `(choose-folder "폴더를 골라 주세요" 'open-in)` and `(choose-font 'use-font)`, and the user chooses `/Users/person/work` in the panel and `Monaco` in the menu
- **THEN** `open-in` gets `"~/work"` and `use-font` gets `"Monaco"`, and neither the calls nor the two commands get another folder or font of the computer
