# settings

## Purpose

A person fits hanji to themselves in one of three ways: they choose values in the window, they write the files of the configuration in an editor, or they ask an agent to write them. This spec says what the settings in the window offer, where a chosen value is kept, how it lives beside the files that the person writes, and how the two other ways are opened.

The words of this spec:

- The settings are the part of the window in which values are chosen. How they look is in the spec `components`, and the part that draws them in the spec `lisp`.
- The folder of the configuration is `~/.config/hanji/`. What its files hold and how they are applied is in the spec `lisp`.
- `settings.scm` is the file of that folder that holds what was chosen in the settings. The other files are those of the person.
- An option is a property of `set-options!` of the spec `lisp`.

## Requirements

### Requirement: The settings stand in the place of the terminals

`cmd+,` and the item `설정…` of the menu `hanji` show the settings in the place of the terminals of the shown tab. The agent list stays beside them. The programs run on, and none is told of another room.

#### Scenario: The settings are opened

- **GIVEN** a tab whose agent prints, with an open drawer
- **WHEN** the person presses `cmd+,`
- **THEN** the settings take the regions of the agent terminal and of the drawer, and the agent list is where it was
- **AND** the agent goes on printing, and no program is told of another room

#### Scenario: There is no tab

- **WHEN** the person chooses `설정…` in a window without a tab
- **THEN** the settings are shown

### Requirement: The settings close for the terminals

Escape, a second `cmd+,`, `cmd+w`, the button `닫기` of the settings, and anything that shows a tab close the settings. The keyboard is then in the terminals that are shown. `cmd+w` closes no tab and no drawer while the settings are open. How the find bar takes the place of the settings is in the spec `finding`.

#### Scenario: Each way that leaves the shown tab

- **GIVEN** open settings beside the shown tab `결제`
- **WHEN** the person presses Escape, presses `cmd+,`, or clicks `닫기`
- **THEN** the terminals of `결제` are shown, and the next key goes to the one that had the keyboard

#### Scenario: A row of the list is clicked

- **GIVEN** open settings beside the shown tab `결제`
- **WHEN** the person clicks the row `결제`, or the row `정산`
- **THEN** the settings are closed, and the terminals of the clicked tab are shown

#### Scenario: The key to close is pressed

- **GIVEN** open settings beside the shown tab `결제`, whose drawer is open and had the keyboard
- **WHEN** the person presses `cmd+w`
- **THEN** the settings are closed, and the window shows `결제` with its open drawer, which has the keyboard

### Requirement: The settings offer the options that can be chosen

The settings hold one row for each option whose value is one of a few, a size, a folder or a font, in the groups and in the order of the table, each group under its title. The commands of a new tab, the relay, the colours, and the key and the options of the quick terminal are written in a file.

The row `글자 크기` shows the size that the window draws, and a choice steps from that size. The size that `cmd+=` or `cmd+-` gave the window for now ends with the choice. While the window shows another computer, a click on the row `시작 폴더` opens no panel, and the notice of the spec `tabs` for the folders of another computer is shown.

| Group | Row | Second line | Option | What is offered |
| --- | --- | --- | --- | --- |
| `시작` | `시작 폴더` | `새 탭이 여기에서 열려요` | `:new-tab-folder` | a click on the row opens the folder panel of macOS |
| `시작` | `꺼진 탭` | `hanji를 다시 켰을 때` | `:start-agents` | `볼 때 시작` for `:when-shown`, `바로 시작` for `:at-once` |
| `시작` | `최대화해서 열기` | | `:start-maximised` | a switch |
| `시작` | `알림` | | `:notifications` | a switch |
| `모양` | `글꼴` | | `:font-families` | a click on the row opens a menu of the fonts of one width that are installed |
| `모양` | `글자 크기` | | `:font-size` | `−` and `+`, one point each, from 6 to 72 |
| `모양` | `배경의 진하기` | | `:opacity` | `100%`, `90%`, `80%` |
| `모양` | `커서 모양` | | `:cursor-shape` | `네모` for `:block`, `막대` for `:bar`, `밑줄` for `:underline` |
| `모양` | `커서 깜빡임` | | `:cursor-blink` | a switch |
| `모양` | `굵은 글자 밝게` | | `:bright-bold` | a switch |
| `입력` | `선택하면 복사` | | `:copy-on-select` | a switch |
| `입력` | `Option 키` | | `:option-key` | `Alt` for `:alt`, `글자` for `:characters` |

A fourth group, `직접 만들기`, holds the rows `Claude에게 맡기기` and `설정 파일`, which belong to no option.

#### Scenario: The rows without a configuration of the user

- **WHEN** a person without a configuration opens the settings
- **THEN** they hold the twelve rows of the table in its order, with the folder `~/`, `볼 때 시작`, off, on, `Menlo`, 14, `100%`, `네모`, off, off, on and `Alt` as the values in force
- **AND** under them stand the rows `Claude에게 맡기기` and `설정 파일`, and the settings hold no other row
- **AND** `시작 폴더` and `꺼진 탭` show the second lines of the table, and no other row of the table has one

#### Scenario: The groups without a configuration of the user

- **WHEN** a person without a configuration opens the settings on macOS
- **THEN** they hold four groups with the titles `시작`, `모양`, `입력` and `직접 만들기`, of 4, 6, 2 and 2 rows, whose first rows are `시작 폴더`, `글꼴`, `선택하면 복사` and `Claude에게 맡기기`
- **AND** the settings show no word but `설정` and the four titles outside the rows

#### Scenario: Each value of each row is chosen

- **WHEN** the person chooses each value of each row that offers a few, and turns each switch on and off, one after the other
- **THEN** the option of the row has that value after each choice, and the row shows it as the chosen one, or the switch as it stands

#### Scenario: Agents are off while `바로 시작` is chosen

- **GIVEN** two tabs, of which the second is `off` and was not shown since the app started
- **WHEN** the person chooses `바로 시작` in the row `꺼진 탭`
- **THEN** the second tab stays `off`, and its agent starts at the next start of the app

#### Scenario: A folder is chosen

- **WHEN** the person clicks the row `시작 폴더` and chooses `/Users/person/work` in the panel
- **THEN** the row shows `~/work`, and the next `cmd+t` opens a tab there

#### Scenario: The folder panel is cancelled

- **WHEN** the person clicks the row `시작 폴더` and cancels the panel
- **THEN** the row shows the folder from before

#### Scenario: A folder is asked for while another computer is shown

- **WHEN** the window shows the holder of 회사 맥, and the person clicks the row `시작 폴더`
- **THEN** no panel opens, the folder in force stays, and the notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`

#### Scenario: The fonts that are offered

- **GIVEN** a Mac on which `Menlo` and `Monaco`, whose letters have one width, and `Helvetica`, whose letters have not, are installed
- **WHEN** the person clicks the row `글꼴`
- **THEN** a menu opens that holds `Menlo` and `Monaco`, and not `Helvetica`

#### Scenario: The size is changed

- **GIVEN** the size 14
- **WHEN** the person clicks `+` twice and `−` once
- **THEN** the row shows 15, 16 and 15, and the terminals are drawn at that size each time

#### Scenario: The size is changed after a key changed it

- **GIVEN** the size 14, and a window that draws the text at 20 after `cmd+=`, or at 12 after `cmd+-`
- **WHEN** the person opens the settings, clicks `+`, and then presses `cmd+0`
- **THEN** the row shows 20 before the click and 21 after it, or 12 and 13, `settings.scm` holds the size 21, or 13, and the terminals are drawn at that size after the click and after the key

#### Scenario: The size is at an end

- **GIVEN** the size 72, or the size 6
- **WHEN** the person clicks `+`, or `−`
- **THEN** the size stays

### Requirement: A chosen font has Apple SD Gothic Neo after it

A choice in the row `글꼴` sets the chosen font with `Apple SD Gothic Neo` after it, in which the Hangul is drawn that the chosen font lacks.

#### Scenario: A font is chosen

- **WHEN** the person clicks the row `글꼴` and chooses `Monaco`
- **THEN** the terminals are drawn in Monaco, and Hangul in Apple SD Gothic Neo

### Requirement: A chosen value is kept in `settings.scm`

A choice writes the value into `~/.config/hanji/settings.scm`, and is in force within 2 seconds and after each later start. The folder and the file are made when they are missing. While a file of the person fails to load, the choice is kept in the same way, the configuration in force stays, as the spec `lisp` says, and the choice comes into force when the files load again. Until then each further click on a switch or on a step starts from the value in force too, so that a second click on a switch keeps what the first one kept.

#### Scenario: The first choice of a person without a configuration

- **GIVEN** a person without the folder `~/.config/hanji/`
- **WHEN** they turn the switch of the row `선택하면 복사` off
- **THEN** the folder holds `settings.scm` and no other file, and the end of a selection leaves the clipboard as it was within 2 seconds
- **AND** the same holds after the app was quit and started again

#### Scenario: A second value is chosen

- **GIVEN** a `settings.scm` that holds the size 16
- **WHEN** the person turns the switch of the row `알림` off
- **THEN** the size is still 16, and the notifications are off

#### Scenario: A file of the person fails to load

- **GIVEN** the size 14 in force, and an `init.scm` that was saved with a `)` missing after that
- **WHEN** the person clicks `+` in the row `글자 크기`, and saves `init.scm` with the `)` in its place a minute later
- **THEN** `settings.scm` holds the size 15 after the click, the terminals are drawn at 14 until `init.scm` is saved, and at 15 within 2 seconds after that

#### Scenario: A switch is clicked twice while a file fails to load

- **GIVEN** the notifications on, and an `init.scm` that was saved with a `)` missing after that
- **WHEN** the person clicks the switch of the row `알림` twice, and saves `init.scm` with the `)` in its place a minute later
- **THEN** `settings.scm` holds `:notifications #f` after each click, the switch stays on until `init.scm` is saved, and is off within 2 seconds after that

### Requirement: A choice changes no file of the person

The app writes to no file of the person for a choice.

#### Scenario: A person with files of their own

- **GIVEN** an `init.scm` that binds a key and loads `keys.scm`
- **WHEN** the person chooses a value in the settings
- **THEN** both files have the bytes that they had, the value is in force, and so is the key

### Requirement: `settings.scm` holds one form with the chosen options

`settings.scm` holds one `set-options!` form with the options that were chosen, each on a line of its own in the order in which the spec `lisp` lists the options of `set-options!`. Another option that the form holds stays at a choice.

#### Scenario: Two choices

- **WHEN** the person chooses the size 15 and then turns the switch of the row `알림` off
- **THEN** the file holds one form with `:notifications #f` on a line above `:font-size 15`, and `hanji check` ends with 0

#### Scenario: Two options whose rows stand in another order

- **WHEN** the person turns the switch of the row `커서 깜빡임` on and then that of the row `굵은 글자 밝게`, which stands under it
- **THEN** the file holds one form with `:bright-bold #t` on a line above `:cursor-blink #t`

#### Scenario: An option that the settings do not offer

- **GIVEN** a `settings.scm` whose form also holds `:new-tab-command '("codex")`
- **WHEN** the person chooses a value
- **THEN** the form still holds `:new-tab-command '("codex")`

### Requirement: A reader finds `settings.scm` whole

At each choice the app writes the file anew, so that a reader finds the file from before or the whole new one. When `settings.scm` is a symbolic link, the file that it points to is written in this way, and the link stays.

#### Scenario: The file is read while a choice is written

- **GIVEN** a `settings.scm` that holds the size 15
- **WHEN** a program reads the file again and again while the person chooses the size 16
- **THEN** each reading gives the whole file with the size 15 or the whole file with the size 16

#### Scenario: The file is a symbolic link

- **GIVEN** a `settings.scm` that is a symbolic link to `/Users/person/dotfiles/settings.scm`, which holds the size 15
- **WHEN** a program reads that file again and again while the person chooses the size 16
- **THEN** each reading gives the whole file with the size 15 or the whole file with the size 16, the last one with 16, and `settings.scm` is still a symbolic link to that file

### Requirement: A `settings.scm` that holds something else is not written over

When the file may not be read, or holds something other than one `set-options!` form with written values, such as a call in the place of a value, a choice changes nothing. It is refused with `not-read`, and a notice shows `settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요`.

#### Scenario: The file holds something else

- **GIVEN** a `settings.scm` into which someone wrote a `bind-key` form
- **WHEN** the person chooses a value
- **THEN** the file has the bytes that it had, the value from before is in force, and the notice shows `settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요`

#### Scenario: A value is a call

- **GIVEN** a `settings.scm` whose form holds `:new-tab-command (claude-command)`
- **WHEN** the person chooses a value
- **THEN** the choice is refused with `not-read`, the file has the bytes that it had, and the notice shows `settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요`

#### Scenario: The file may not be read

- **GIVEN** a `settings.scm` that the person may not read, in a folder that they may write to
- **WHEN** the person chooses a value
- **THEN** the choice is refused with `not-read`, the file has the bytes that it had, and the notice shows `settings.scm을 읽지 못해서 저장하지 못했어요. 파일을 지우고 다시 시도해 주세요`

### Requirement: A value that a file of the person sets is not chosen in the settings

The row of an option that a file of the person sets shows the value that the file sets and the name of that file, as `init.scm에서 정한 값이에요`, and offers nothing. In the row `알림` a sentence of the spec `attention` on what macOS allows comes before the name of the file. So a choice never sets an option that is set already, which the spec `lisp` refuses as `duplicate`.

#### Scenario: `init.scm` sets the size

- **GIVEN** an `init.scm` with `(set-options! :font-size 15)`
- **WHEN** the person opens the settings
- **THEN** the row `글자 크기` shows 15 and `init.scm에서 정한 값이에요`, and offers neither `−` nor `+`

#### Scenario: `init.scm` sets the size, and a key changed it for now

- **GIVEN** an `init.scm` with `(set-options! :font-size 15)`, and a window that draws the text at 18 after `cmd+=`
- **WHEN** the person opens the settings
- **THEN** the row `글자 크기` shows 15 and `init.scm에서 정한 값이에요`

#### Scenario: A loaded file sets the font

- **GIVEN** an `init.scm` that loads `look/fonts.scm`, which sets `:font-families`
- **WHEN** the person opens the settings
- **THEN** the row `글꼴` shows `look/fonts.scm에서 정한 값이에요`

#### Scenario: The person takes the option out of their file

- **GIVEN** open settings whose row `글자 크기` names `init.scm`
- **WHEN** the person saves `init.scm` without that option
- **THEN** the row offers `−` and `+` within 2 seconds

### Requirement: An option that a file sets after it was chosen is told with both places

When a file of the person sets an option that `settings.scm` holds, the configuration does not come into force, as the spec `lisp` says of an option that is set twice, and the notice gives the place in each of the two files.

#### Scenario: The person sets an option that was chosen before

- **GIVEN** a `settings.scm` that holds the size 16
- **WHEN** the person saves an `init.scm` that sets the size 15
- **THEN** the configuration does not come into force, and the notice gives the error of the kind `duplicate` with a place in each of the two files

### Requirement: The settings offer nothing while the default configuration is chosen

While the item `기본 설정 사용` has its check mark, each row shows the value of the default configuration and `기본 설정을 쓰고 있어요`, and offers nothing. In the row `알림` a sentence of the spec `attention` on what macOS allows comes before these words.

#### Scenario: The default configuration is chosen

- **GIVEN** a `settings.scm` that holds the size 16
- **WHEN** the person chooses `기본 설정 사용` and opens the settings
- **THEN** the row `글자 크기` shows 14 and `기본 설정을 쓰고 있어요`, and no row offers a value

### Requirement: A value that cannot be kept is told

When the file or its folder cannot be written, the value in force stays, the choice is refused with `not-saved`, and a notice shows `설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요`.

#### Scenario: The folder cannot be written to

- **GIVEN** a folder of the configuration that the person may not write to
- **WHEN** they choose the size 15 in place of 14
- **THEN** the choice is refused with `not-saved`, the row still shows 14, and the notice shows `설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요`

#### Scenario: The disk is full

- **GIVEN** a `settings.scm` that holds the size 14, on a disk without free space
- **WHEN** the person chooses the size 15
- **THEN** the choice is refused with `not-saved`, the file has the bytes that it had, the row still shows 14, and the notice shows `설정을 저장하지 못했어요. 디스크의 빈 공간과 폴더의 권한을 확인해 주세요`

### Requirement: The file of the person opens in an editor

A click on the row `설정 파일` of the settings, and the item `설정 파일 열기` of the menu `hanji`, open `~/.config/hanji/init.scm` in the app that macOS opens plain text with. Without that file the app makes it first, empty.

#### Scenario: The file is there

- **GIVEN** an `init.scm`
- **WHEN** the person clicks the row `설정 파일`, or chooses the item of the menu
- **THEN** the app for plain text is asked to open that file, and the file has the bytes that it had

#### Scenario: There is no file yet

- **GIVEN** a person without the folder of the configuration
- **WHEN** they choose the item
- **THEN** the folder holds an empty `init.scm`, which the app for plain text is asked to open, and no notice is shown

### Requirement: An agent opens in the folder of the configuration

A click on the row `Claude에게 맡기기` of the settings, and the item `Claude에게 설정 맡기기` of the menu `hanji`, open a tab in `~/.config/hanji/` with the start command and the resume command of the options, as a tab in a chosen folder gets them, and show it. The row and the item name Claude, whatever the start command is. Without the folder, or without an `init.scm`, the app makes them first.

#### Scenario: A person asks an agent

- **GIVEN** a person without a configuration
- **WHEN** they click the row `Claude에게 맡기기`, or choose the item of the menu
- **THEN** the settings are closed, and the window shows a new tab whose agent runs in `~/.config/hanji/`, which holds an `init.scm`

#### Scenario: The options set the commands

- **GIVEN** an `init.scm` that sets the start command `codex` and the resume command `codex resume {session}`
- **WHEN** the person opens an agent for the settings, and a viewer shows the tab again after it became `off` with the session `s1`
- **THEN** `codex` runs in `~/.config/hanji/` at first, and `codex resume s1` in the same folder after that
- **AND** the row still says `Claude에게 맡기기`, and the item `Claude에게 설정 맡기기`

### Requirement: No agent for the settings opens on another computer

While the window shows another computer, the row and the item open no tab, and a notice shows `설정은 이 컴퓨터에 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`.

#### Scenario: The window shows another computer

- **WHEN** the window shows the holder of 회사 맥, and the person clicks the row `Claude에게 맡기기`, or chooses the item of the menu
- **THEN** no tab opens on either computer, and the notice shows `설정은 이 컴퓨터에 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`

### Requirement: A guide for the agent lies in the folder

Before it opens the file or the agent, the app writes `AGENTS.md` and `CLAUDE.md` into the folder of the configuration, each only when it is missing. An `AGENTS.md` that holds exactly what hanji wrote, for another path of the program or in an earlier version, is written anew with the text of this version and the path of the program that runs. A guide that a person changed is left as it is.

#### Scenario: The folder has no guide

- **GIVEN** a folder of the configuration without the two files
- **WHEN** the person opens the file, or an agent
- **THEN** the folder holds `AGENTS.md` and `CLAUDE.md`

#### Scenario: The person changed the guide

- **GIVEN** an `AGENTS.md` that the person wrote, and no `CLAUDE.md`
- **WHEN** they open an agent in the folder
- **THEN** `AGENTS.md` has the bytes that it had, and the folder holds a `CLAUDE.md`

#### Scenario: The guide is there before anything opens

- **GIVEN** a folder of the configuration without the two files, and a start command that prints the names of the files of its folder when it starts
- **WHEN** the person opens an agent, or opens the file
- **THEN** the first output of the agent names `AGENTS.md` and `CLAUDE.md`, or both are in the folder when the app for plain text is asked to open `init.scm`

#### Scenario: The app was moved after it wrote the guide

- **GIVEN** an `AGENTS.md` that hanji wrote while `Hanji.app` was in another folder, and that nobody changed
- **WHEN** the person opens the file, or an agent
- **THEN** `AGENTS.md` names the commands `names` and `check` with the path of the program that runs, and the old path no more

#### Scenario: An earlier version wrote the guide

- **GIVEN** an `AGENTS.md` that an earlier version of hanji wrote, which names `init.scm` and the files that it loads as the place of each change, and that nobody changed
- **WHEN** the person opens the file, or an agent
- **THEN** `AGENTS.md` names `hanjirc` and the command `lines`

#### Scenario: The app was moved after the person added to the guide

- **GIVEN** an `AGENTS.md` that hanji wrote while `Hanji.app` was in another folder, and to which the person added a line
- **WHEN** the person opens the file, or an agent
- **THEN** `AGENTS.md` has the bytes that it had

### Requirement: The guide says how the configuration is changed

`AGENTS.md` says in Korean what the folder is for, that a value, a colour, a size and a key go into `hanjirc` as a line of the spec `lines`, that a function, a part and a command go into `init.scm` and the files that it loads, that `settings.scm` belongs to the settings, how `hanji lines` lists the lines, `hanji names` the names of the Lisp and `hanji check` tests a change, each with the path of the program that runs, and that a saved file is applied at once. `CLAUDE.md` points to `AGENTS.md`.

#### Scenario: The guide is written

- **GIVEN** a folder of the configuration without the two files
- **WHEN** the person opens an agent in it
- **THEN** `AGENTS.md` names in Korean what the folder is for, `hanjirc` as the place of a value, a colour, a size and a key, `init.scm` and the files that it loads as the place of a function, a part and a command, `settings.scm` as the file of the settings, that the command `lines` lists the lines that can be written, `names` the names of the Lisp and `check` tests a change, each with the path of the running program, and that a saved file is applied at once
- **AND** `CLAUDE.md` holds the line `@AGENTS.md`

### Requirement: A sample shows the look of the terminal over the rows of `모양`

Between the title `모양` and its rows stands a sample of a terminal. The app draws it with what is in force: the fonts, the size of the text that the window draws, the colours of the appearance, the opacity, the shape of the cursor, its blinking and the bright bold letters. It holds these three rows, of which `통과` is bold and green, and the cursor after the last `$ `:

```text
$ pnpm run test
통과 84개, 한글과 English 123
$
```

#### Scenario: The sample of a person without a configuration

- **WHEN** a person without a configuration opens the settings
- **THEN** between the title `모양` and the row `글꼴` the sample shows the three rows at the size of the terminals, 14 points, in the colours of the appearance, `통과` bold in its green, and a filled block cursor after the last `$ ` that does not blink

#### Scenario: A choice shows in the sample

- **GIVEN** the open settings
- **WHEN** the person clicks `+`, chooses `막대`, and turns on `커서 깜빡임` and `굵은 글자 밝게`, one after the other
- **THEN** after each choice the sample shows it: its letters at 15 points, a bar as the cursor, a cursor that comes and goes, and `통과` in the bright green
- **AND** the sample is as large as before and stands where it stood

#### Scenario: Another font

- **WHEN** the person chooses another font in the row `글꼴`
- **THEN** the sample shows its letters in the fonts in which the terminals show theirs, the Korean ones too

#### Scenario: A size and a colour that no row of the settings gave

- **GIVEN** a file of the person that gives the terminals the `:background` `#123456`
- **WHEN** the person presses `cmd+=` twice, and then opens the settings
- **THEN** the letters of the sample are as large as those of the terminals, 16 points, on `#123456`

#### Scenario: A background that lets through

- **WHEN** the person chooses `80%` in the row `배경의 진하기`
- **THEN** the background of the sample has an opacity of 0.8 over the colour behind it, and its letters are whole

### Requirement: The sample keeps the row with the cursor in view

Where the three rows are higher than the room in the sample, the upper ones are left out, and the row with the cursor stays. A single row that is higher than that room is shown whole, and reaches into the space under it. A row that is wider than that room is cut at its end. The room between the edge of the sample and its letters is its own, and does not follow `:window-padding-x`.

#### Scenario: A large size

- **WHEN** the size makes a row 24, then 25, then 72 and then 84 points high
- **THEN** the sample is as high as before in each case, and shows the three rows, then the two lower ones, and then twice the row with the cursor alone, whole, and draws nothing outside itself

#### Scenario: A narrow window

- **WHEN** the sample is 192 points wide
- **THEN** it shows the beginning of each row, as far as its room goes, and the whole of the last one with the cursor

#### Scenario: A margin of the terminals

- **WHEN** the description gives a `:window-padding-x` of 40
- **THEN** the letters of the sample stand where they stand with one of 0

### Requirement: The cursor of the sample is that of a terminal which has the keys

While the window is active, the cursor of the sample has the shape of the option and blinks when the option says so, also while the settings or a question take the keys. In a window that is not active it is an outline that stands still. It blinks as long as the cursor of a terminal does, and what a program asked of its own cursor changes nothing of it.

#### Scenario: The window is not active

- **WHEN** another app is in front while the settings are open and `커서 깜빡임` is on
- **THEN** the cursor of the sample is an outline that stands still

#### Scenario: The blinking rests

- **GIVEN** open settings in which no key was pressed for 11 s
- **WHEN** the person turns on `커서 깜빡임`, and then does nothing for 11 s
- **THEN** the cursor of the sample comes and goes for 10 s from the choice, and then stays drawn

#### Scenario: A question takes the keys

- **WHEN** a question of the app opens over the settings, and the options give a block
- **THEN** the cursor of the sample is still a filled block

#### Scenario: A program asked for another cursor

- **WHEN** the settings open over a terminal whose program asked for a bar that blinks, and in another case hid its cursor, and the options give a block that does not blink
- **THEN** the cursor of the sample is a filled block that does not blink in both
- **AND** it blinks over a program that asked for a steady cursor while `커서 깜빡임` is on

### Requirement: The sample takes no input

The sample takes no click, no key and no selection, and the wheel over it scrolls the settings. It scrolls with the rows, is cut at the edge of their place, and is covered by what covers the settings.

#### Scenario: A press on the sample

- **WHEN** the person clicks the sample, drags over it and types a letter
- **THEN** nothing is selected, no program gets a byte, the sample shows what it showed, and the arrow is the shape of the mouse over it

#### Scenario: The sample scrolls with the rows

- **WHEN** the wheel is turned over the sample until a part of it is over the upper edge of the place of the settings, and then until all of it is
- **THEN** the lower part of the sample is drawn at its place in the first case, and nothing of it over that edge; and in the second no row and no cursor of it is drawn

#### Scenario: A window that ends in the sample

- **WHEN** the window is so low that its lower edge lies in the middle of the sample
- **THEN** the upper part of the sample is drawn at its place, and nothing of it under the edge of the place of the settings

#### Scenario: Something over the settings

- **WHEN** a question of the app, a notice or the panel for other computers stands over the settings
- **THEN** it covers the sample where the two meet
