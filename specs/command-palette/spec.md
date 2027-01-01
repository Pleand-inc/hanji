# command-palette

## Purpose

How a person finds a command by its title or its name, and runs it. What a command is, and how a configuration gives it a title, is in the spec `lisp`. How the palette looks is in the spec `components`.

- The list is the commands that the palette shows for the text in its field.
- The chosen command is the one that Return runs.
- A key that is written here as `cmd+` and a letter is pressed on Windows as the spec `windows` says, unless a requirement gives another key for Windows.

## Requirements

### Requirement: The command palette opens over the window

Without a configuration, `cmd+shift+p` runs the command `open-command-palette`, and on Windows `cmd+p`, which a person presses there as Ctrl, Shift and P. It opens the command palette with an empty field and every command of its list, over whatever the window shows, and gives the field the keyboard. What the palette lies over stays as it is: the terminals go on, and open settings stay open. The field of a name, the find bar, an open composition and a drag end, as they do when the settings open.

#### Scenario: Over a terminal

- **GIVEN** a tab whose program prints a line each second
- **WHEN** the person presses `cmd+shift+p` on macOS, or Ctrl, Shift and P on Windows, and types `a`
- **THEN** the palette stands over the window with `a` in its field, the program gets no byte, and the lines that it prints meanwhile are shown beside the palette

#### Scenario: Over the settings

- **WHEN** the person presses the key while the settings are open, and then Escape
- **THEN** the palette stands over the settings, and after Escape the settings are open as before

#### Scenario: In a window without a tab

- **WHEN** the person presses the key in a window without a tab
- **THEN** the palette opens

#### Scenario: A field of the window is open

- **WHEN** the person presses the key while the find bar is open with `error`, in another case chooses the item `명령 찾기` while the name of a tab is being edited, whose field takes the key, and in a third presses the key while a syllable is composed in the terminal
- **THEN** the palette is open with an empty field, the find bar, the field of the name or the composition is gone, the tab keeps its name, and the program of the terminal gets the syllable once

#### Scenario: Something is being dragged

- **WHEN** the person presses the key while they drag the row of the first tab under the last one, and in another case while they drag over the text of a terminal, and then moves the pointer on and lets the button of the mouse go
- **THEN** the palette is open, the tab stays in its place, and in the other case the text is selected that was selected at the key

### Requirement: The palette does not open over what waits for the person

While a question, an open menu, a folder panel, the panel of the computers or the first start stands, the palette does not open, and no notice says so.

#### Scenario: Something waits for the person

- **WHEN** the item `명령 찾기` is chosen while a question stands, in other cases while the panel of the computers and while the first start stands, and when a command calls `(open-command-palette)` right after one that opened a menu or a folder panel
- **THEN** no palette opens, what stands there stays, and no notice comes

### Requirement: The list holds the commands that run without a value

The list holds each command of the configuration in force whose function can be called without an argument, when the command has a title, or when a file of the person defines it and the default configuration has no command of its name. They stand in the order of their definitions, those of the default configuration first. A command of the person with the name of a default one stands in the place of that one, and has the title of that one when it gives none. The default configuration gives these titles:

| Command | Title |
| --- | --- |
| `new-tab` | `새 탭` |
| `open-folders` | `다른 폴더에서 새 탭…` |
| `select-tab-before` | `이전 탭` |
| `select-tab-after` | `다음 탭` |
| `select-tab-to-check` | `확인할 다음 탭` |
| `move-tab-up` | `탭을 위로` |
| `move-tab-down` | `탭을 아래로` |
| `rename-tab` | `탭 이름 바꾸기` |
| `toggle-drawer` | `서랍 열고 닫기` |
| `move-keyboard` | `에이전트와 서랍 오가기` |
| `close-tab` | `탭이나 서랍 닫기` |
| `toggle-quick-terminal` | `빠른 터미널` |
| `choose-new-tab-folder` | `새 탭의 폴더 고르기…` |
| `choose-font-family` | `글꼴 고르기…` |
| `make-font-smaller` | `글자 작게` |
| `make-font-larger` | `글자 크게` |
| `open-settings` | `설정` |
| `open-settings-file` | `설정 파일 열기` |
| `open-settings-agent` | `Claude에게 설정 맡기기` |

#### Scenario: The list without a configuration

- **WHEN** the person opens the palette without a configuration
- **THEN** it holds the 19 commands of the table, each with its title, in this order, and no command of the default configuration without a title, such as `close-settings`

#### Scenario: A command of the person

- **WHEN** `init.scm` defines `review` with the title `리뷰 탭 열기` and `tidy` without one, and the person opens the palette
- **THEN** `리뷰 탭 열기` and `tidy` stand after the commands of the default configuration, in this order

#### Scenario: A command that needs a value

- **WHEN** `init.scm` defines a command whose function takes one argument, one whose function takes any number of them, and the person opens the palette
- **THEN** the second is in the list, and the first is not, also when it has a title

#### Scenario: A default command that the person defined anew

- **WHEN** `init.scm` defines `new-tab` without a title, in another case with the title `작업 탭`, and in a third defines `move-keyboard` with a function that takes one argument and binds `cmd+shift+j` to another command
- **THEN** the first row is `새 탭` in the first case and `작업 탭` in the second, and in the third the list is that of the default configuration without `에이전트와 서랍 오가기`

#### Scenario: A default command without a title that the person defined anew

- **WHEN** `init.scm` defines `close-settings` without a title, and in another case with the title `설정 닫기`
- **THEN** the list is that of the default configuration in the first case, and in the second `설정 닫기` stands between `설정` and `설정 파일 열기`

#### Scenario: The configuration changes while the palette is open

- **WHEN** a saved file that defines one more command comes into force while the palette is open
- **THEN** the list holds that command, and the text of the field stays

### Requirement: A row shows the title of its command and its key

A row shows the title of the command, or its name when it has none, and the key that runs the command without a value, as `key-of` gives it. A command without such a key shows no key.

#### Scenario: The keys of the rows

- **WHEN** the person opens the palette on macOS without a configuration, and in another case on Windows
- **THEN** `새 탭` shows `⌘T` on macOS and `Ctrl+Shift+T` on Windows, `설정` shows `⌘,` and `Ctrl+Shift+,`, and `글자 크게` shows no key on either

#### Scenario: A command without a title, with a key that carries a value

- **WHEN** `init.scm` defines `greet` without a title with a function that takes any number of arguments, and holds `(bind-key "cmd+e" 'greet "a")`
- **THEN** the row shows `greet` and no key

### Requirement: A typed text leaves the commands that hold it

The list holds the commands whose title or name holds the text of the field, the text that is being composed included. Capital and small letters count as the same, and spaces and hyphens do not count. A syllable of Hangul is compared letter by letter, in the order in which the letters are typed, whether the text has it as one sign or as several. An empty text, and one of spaces and hyphens alone, leaves every command. A text that starts with `(`, spaces before it not counted, is an expression, and the spec `expressions` says what the palette shows for it. Nothing that the field holds is evaluated before a Return.

#### Scenario: A part of a title and a part of a name

- **WHEN** the person types `서랍`, in another case `drawer`, and in a third `DRAWER`
- **THEN** the list holds `서랍 열고 닫기`, `에이전트와 서랍 오가기` and `탭이나 서랍 닫기` for the first, and `서랍 열고 닫기` alone for the others

#### Scenario: A capital in the title

- **WHEN** the person types `claude`
- **THEN** the list holds `Claude에게 설정 맡기기`

#### Scenario: Spaces and hyphens

- **WHEN** the person types `새탭`, `new tab` or `newtab`
- **THEN** the list holds `새 탭` each time

#### Scenario: Spaces and hyphens alone

- **WHEN** the person types a space and a hyphen
- **THEN** the list holds every command

#### Scenario: A syllable that is not finished

- **WHEN** the person writes `이름` with the Korean input method, whose composition is `ㅇ`, `이`, `일` and then `르` after `이`
- **THEN** the list holds `탭 이름 바꾸기` after each of these letters

#### Scenario: A double vowel and a double final consonant

- **WHEN** `init.scm` defines commands with the titles `화면 나누기` and `읽기`, and the person types `호`, and in another case `일`
- **THEN** the list holds `화면 나누기` in the first case and `읽기` in the second

#### Scenario: Hangul in several signs

- **WHEN** a paste gives the field `설정` as its six single letters, as macOS writes names of files
- **THEN** the list holds the same commands as for `설정` in two signs

#### Scenario: Nothing is found

- **WHEN** the person types `zzz`
- **THEN** the list is empty, and the palette says `맞는 명령이 없어요`

#### Scenario: A form in the field

- **WHEN** the person types `(close-tab 1)`, and in another case two spaces and the same
- **THEN** no command is shown, no tab is closed, and the palette stays open

### Requirement: One command of the list is chosen

The first command is chosen when the palette opens and after each change of the text. The arrow down chooses the next one and the arrow up the one before it, and each stays at the end that it reached. A move of the pointer onto a row chooses the command of that row, and a pointer that rests chooses nothing. The list scrolls so far that the whole row of the chosen command is seen after an arrow, and to its start when the text changed. When a new configuration changes the list, the command at the same place is chosen, the last one when there are fewer, or the first one when the list was empty.

#### Scenario: The arrows

- **WHEN** the person opens the palette without a configuration and presses the arrow up, then the arrow down twice and the arrow up once, and then holds the arrow down until it stays
- **THEN** the chosen commands are `새 탭` at the opening and after the first key, then `이전 탭` and `다른 폴더에서 새 탭…`, and at the end `Claude에게 설정 맡기기`, whose row is seen whole

#### Scenario: The text changes

- **WHEN** the person holds the arrow down until the last command is chosen, and then types `탭`
- **THEN** the first command of the list is chosen, and its row is seen whole

#### Scenario: The pointer

- **WHEN** the person moves the pointer onto the third row, and then presses the arrow down twice without moving the pointer
- **THEN** the third command is chosen, and then the fifth

#### Scenario: The list changes by a saved file

- **WHEN** the last command of the list is chosen, and a saved file that defines one command fewer comes into force, and in another case the third is chosen, and a saved file that defines one more does
- **THEN** the command that is now the last one is chosen, and in the other case the third

#### Scenario: A command comes into an empty list

- **WHEN** the person types `리뷰`, which finds nothing, and a saved file that defines a command with the title `리뷰 탭 열기` comes into force
- **THEN** that command is chosen, and Return runs it

### Requirement: VoiceOver says which command is chosen

When another command becomes the chosen one, VoiceOver gets its title, or its name when it has none. A move of the pointer tells it nothing.

#### Scenario: The title is said

- **WHEN** the person opens the palette without a configuration, presses the arrow down, types `서랍`, then `zzz` after it, and in another case moves the pointer onto the third row
- **THEN** VoiceOver gets `새 탭`, `다른 폴더에서 새 탭…` and `서랍 열고 닫기`, each once, and nothing for `zzz` and for the pointer

### Requirement: Return and a click run a command

Return, also that of the keypad, runs the chosen command, or the expression that the field holds, as the spec `expressions` says. This requirement speaks of a command: a click on a row runs the command of that row. The palette closes first, and the command then does what it does when a key that is bound to it is pressed. A menu that a click opens in this way stands at the pointer. A Return that ends a composition runs the command too, with the text that it ended. Return with an empty list does nothing. No program gets the Return, also not while the person holds it.

#### Scenario: Return

- **WHEN** the person types `새 탭` and presses Return, and in another case the Return of the keypad
- **THEN** the palette is gone, and one new tab is shown

#### Scenario: Return while a syllable is composed

- **WHEN** the person types `새 탭` with the Korean input method and presses Return once while `탭` is still composed
- **THEN** the palette is gone, and one new tab is shown

#### Scenario: A click

- **WHEN** the person clicks the row `서랍 열고 닫기` while another command is chosen
- **THEN** the palette is gone, and the drawer of the shown tab opens

#### Scenario: A command that opens something

- **WHEN** the person runs `다른 폴더에서 새 탭…` by Return, in another case by a click, and in a third runs `설정`
- **THEN** the menu of the folders stands at the upper left corner of the terminals, in the second case at the pointer, and in the third the settings are open

#### Scenario: A command that looks at what has the keyboard

- **WHEN** the drawer had the keyboard before the palette was opened, and the person runs `탭이나 서랍 닫기`, and in another case the settings were open
- **THEN** the drawer is closed and the tab stays, and in the other case the settings are closed

#### Scenario: Return is held

- **GIVEN** a shown tab whose program writes what it gets
- **WHEN** the person runs `다음 탭` in a window with one tab by a Return that they hold for 2 s
- **THEN** the command runs once, and the program gets no byte

#### Scenario: The list is empty

- **WHEN** the person types `zzz` and presses Return
- **THEN** no command runs, and the palette stays open with `zzz`

### Requirement: A press of the mouse acts on the palette alone

A press of a button of the mouse beside the palette closes it and does nothing else. A press on a place of the palette without a command does nothing: the palette stays open, and the cursor of the field stays where it is. The second click of a double click whose first one closed the palette does nothing.

#### Scenario: A press beside it

- **WHEN** the person clicks the row of another tab, and in another case the terminal, while the palette is open
- **THEN** the palette is gone, and the same tab is shown, nothing is selected, and the program gets no report of the mouse

#### Scenario: A place without a command

- **WHEN** the person types `zzz` and clicks the field, and then `맞는 명령이 없어요`
- **THEN** the palette stays open with `zzz` and the cursor behind it

#### Scenario: A double click

- **WHEN** the person double-clicks the row `다음 탭`, which lies over a terminal whose program asked for the mouse, in a window with one tab, and in another case double-clicks a word of a terminal beside the palette
- **THEN** the command runs once, the program gets no report of the mouse, and in the other case nothing is selected

### Requirement: The palette closes without running a command

Escape and the key that runs `open-command-palette` close the palette. Each other key that the field does not use and that a binding of the configuration or an item of the menu has closes the palette and then does what it does without it, and so does the choice of an item of a menu, but for `복사`, `붙여넣기` and `이모지 및 기호`, which act on the field and leave the palette open. Where what closed the palette then calls `(open-command-palette)`, as the item `명령 찾기` does, the palette stays closed. A question, a menu, a folder panel, the panel of the computers, the find bar, the settings or the field of a name that opens meanwhile closes it too, and so does a click on a notification, which shows its tab as the spec `attention` says. Every other key does nothing. After the closing the keyboard is where it was before the opening, and the next opening begins with an empty field.

#### Scenario: Escape and the same key

- **WHEN** the person types `탭` into the palette and presses Escape, or `cmd+shift+p`, and then opens it again
- **THEN** it is gone after the first key, no command ran, no program got a byte, and the field is empty after the opening

#### Scenario: The key of another command

- **WHEN** the person presses `cmd+t`, which the configuration binds, or `cmd+f`, which an item of the menu has, while the palette is open
- **THEN** the palette is gone, and a new tab is shown, or the find bar is open

#### Scenario: Something else opens

- **WHEN** the app asks about input that did not reach another computer while the palette is open, and in other cases a command that opened the palette goes on and raises a question, or opens a menu, a folder panel, the find bar, the settings or the field of a name, and in another the person chooses `컴퓨터 선택` in the menu
- **THEN** the palette is gone, and what opened takes the keys

#### Scenario: Items of the menu

- **GIVEN** a clipboard that holds `탭`
- **WHEN** the person chooses `붙여넣기` in the menu while the palette is open, types `a`, chooses `복사` with the text selected, then `이모지 및 기호`, and then `새 탭` in the menu `탭`
- **THEN** the field holds `탭` after the first item, the clipboard holds `탭a` after the second, the list of characters of the system opens after the third, the palette stays open until then, and after the last it is gone and a new tab is shown

#### Scenario: The item that opens it, and a command of the person

- **WHEN** the person chooses `명령 찾기` in the menu while the palette is open, and in another case presses the key of a command of their own that calls `(open-command-palette)`
- **THEN** the palette is gone

#### Scenario: A notification is clicked

- **GIVEN** a window that shows the first tab with the palette over it, and a notification of the second
- **WHEN** the person clicks the notification and types `y`
- **THEN** the palette is gone, the window shows the second tab, and its agent terminal gets `y`

#### Scenario: The drawer had the keyboard

- **WHEN** the drawer has the keyboard, and the person opens the palette, presses Escape and types `a`
- **THEN** the program of the drawer gets `a`

#### Scenario: A key that nothing takes

- **WHEN** the person presses Control-C or Tab while the palette is open
- **THEN** the palette stays as it is, and no program gets a byte

### Requirement: The field of the palette takes the keys that write

The field takes each key that writes, deletes, moves its cursor to a side, selects, takes back a change in it or does one again, `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z` and `cmd+shift+z` among them, and on Windows those of the requirement `Control edits a text field on Windows` of the spec `windows`, also where the configuration binds one of them. What each does in the text of the field is in the requirements `Every text field of hanji takes the same keys`, `A text field takes back its changes` and `A text field does again what was taken back` of the spec `window`. Of a pasted text of several lines it takes the first line alone, and it holds at most 1,000 characters.

#### Scenario: The text is changed

- **GIVEN** a clipboard with `서랍`, a line end and `탭`
- **WHEN** the person types `zz`, presses `cmd+a` and then `cmd+v`
- **THEN** the field holds `서랍`, and the list is that of `서랍`

#### Scenario: The cursor moves, and a letter is deleted

- **WHEN** the person types `탭a`, presses the arrow to the left, deletes the letter before the cursor, and presses `cmd+a` and `cmd+c`
- **THEN** the field holds `a`, and the clipboard holds `a`

#### Scenario: The configuration binds a key of the field

- **WHEN** `init.scm` binds `cmd+a` to `new-tab`, and the person types `탭` into the palette and presses `cmd+a`
- **THEN** the text is selected, the palette stays open, and no tab is opened

#### Scenario: The text is cut

- **WHEN** the person types `탭`, presses `cmd+a` and then `cmd+x`
- **THEN** the clipboard holds `탭`, the field is empty, and the list holds every command

#### Scenario: A longer text

- **WHEN** the person pastes a line of 1,200 letters, and in another case one of 1,200 syllables of Hangul
- **THEN** the field holds the first 1,000

#### Scenario: A letter is typed into a full field

- **GIVEN** a field with 1,000 letters
- **WHEN** the person types one more
- **THEN** the field holds the same 1,000

#### Scenario: The configuration binds the other keys of the field

- **WHEN** `init.scm` binds `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z`, `cmd+shift+z`, and the arrows to a side, Backspace and Delete with `opt` and with `cmd` to `new-tab`, and the person presses each of them in a field with `12 34`
- **THEN** each does in the field what it does without the binding, and no tab is opened

#### Scenario: Nothing is selected in the field

- **GIVEN** `error` selected in the terminal behind, a clipboard with `ls`, and a field with `1234` and nothing selected
- **WHEN** the person presses `cmd+c`, and then `cmd+x`
- **THEN** the field holds `1234`, and the clipboard holds `ls`

#### Scenario: Two changes are taken back

- **GIVEN** a field with `1234`
- **WHEN** the person presses `cmd+a`, pastes `56`, presses `cmd+a` and `cmd+x`, then `cmd+z` twice, and then `cmd+shift+z`
- **THEN** the field holds `56` after the first `cmd+z`, `1234` after the second, and `56` after the last

#### Scenario: A change is taken back

- **WHEN** the person types `탭`, presses `cmd+a` and `cmd+x`, then `cmd+z`, and then `cmd+shift+z`
- **THEN** the field holds `탭` and the list is that of `탭` after the third key, and the field is empty and the list holds every command after the last

#### Scenario: The keys of Windows in the palette

- **WHEN** the person types on Windows `1234` into the palette, and presses with Control A, C, X, Z and Y
- **THEN** the clipboard holds `1234`, and the field is empty after X, holds `1234` after Z and is empty after Y

### Requirement: The wheel scrolls what the pointer is over

A turn of the wheel closes nothing and chooses nothing. Over the palette it scrolls the list, and beside it what it scrolls without the palette. No program gets a byte for a turn of the wheel while the palette is open.

#### Scenario: The wheel over the palette and beside it

- **WHEN** the person turns the wheel down over the list, and then over a terminal with a history beside the palette
- **THEN** the list scrolls, then the history scrolls, the palette stays open, and the chosen command is the same as before

#### Scenario: A program that takes the mouse

- **WHEN** the person turns the wheel beside the palette over a terminal whose program asked for the mouse, and in another case over one whose program shows its alternate screen and did not ask for it
- **THEN** the program gets nothing

### Requirement: The palette has its place in the upper half of the window

The palette stands in the middle of the width of the window, 72 points under its upper edge. It is as wide as its node asks for, or as the window when the node asks for nothing, and at least 24 points from each side. It is as high as its node, at most 344 points, and ends at least 24 points above the lower edge of the window. It moves nothing that lies under it, and it lies over every text and button in the place of the terminals.

#### Scenario: A wide window

- **WHEN** the palette opens without a configuration in a window of 1,200 by 800 points, and then `zzz` is typed
- **THEN** it is 560 wide, starts 320 points from the left edge and 72 under the upper edge, and is 344 high, and after `zzz` 92 high at the same place
- **AND** each tab, the list and the terminal stand where they stood before the opening

#### Scenario: A narrow and low window

- **WHEN** the palette opens in a window of 500 by 320 points
- **THEN** it is 452 wide, starts 24 points from the left edge, and is 224 high, and the rows of its list scroll

#### Scenario: A palette that asks for no width

- **WHEN** the part `:command-palette` of the user gives its node no width, in a window of 1,200 points
- **THEN** it is 1,152 wide and starts 24 points from the left edge

#### Scenario: A text and a button under it

- **WHEN** the palette opens in a window of 500 by 320 points without a tab, over the sentence `열린 탭이 없어요` and the button `새 탭` below it, and the pointer moves onto the place of the button
- **THEN** the palette is drawn over both, and the command of the row that is seen at that place is chosen
