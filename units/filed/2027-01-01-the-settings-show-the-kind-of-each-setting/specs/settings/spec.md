## MODIFIED Requirements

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
