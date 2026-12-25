# tabs

## ADDED Requirements

### Requirement: The button `열기` opens a menu of folders

The button `열기` beside `새 탭`, and `cmd+o`, open a menu with the folders used before, the last one first, and under a line the item `폴더 고르기…`. When no folder was used before, the menu holds that item alone.

#### Scenario: Two folders were used before

- **GIVEN** tabs that were opened in `~/shop` and then in `~/blog`
- **WHEN** the person clicks `열기`
- **THEN** the menu holds `~/blog`, `~/shop`, a line and `폴더 고르기…` in this order

#### Scenario: No folder was used before

- **GIVEN** an app that has opened no tab yet
- **WHEN** the person clicks `열기`
- **THEN** the menu holds `폴더 고르기…` alone

### Requirement: A person opens a tab in another folder

The choice of a folder in the menu of `열기` opens a tab there with the start command and the resume command that the configuration sets. The folder of the configuration stays as it is.

#### Scenario: A folder that was used before

- **GIVEN** a configuration with the folder `~/` and the start command `claude`, and the folder `~/shop` in the menu
- **WHEN** the person clicks `열기` and chooses `~/shop`
- **THEN** a tab opens whose agent terminal runs `claude` in `~/shop`
- **AND** the next `cmd+t` opens a tab in `~/`

#### Scenario: The session of such a tab is continued

- **GIVEN** a configuration with the resume command `claude --resume {session}`, and a tab that was opened by the choice of `~/shop`, has the session `s1` and is `off`
- **WHEN** a viewer shows the tab
- **THEN** `claude --resume s1` runs in `~/shop`

#### Scenario: The menu is left

- **WHEN** the person opens the menu and presses Escape
- **THEN** no tab opens

### Requirement: The folder panel opens a tab in the chosen folder

The item `폴더 고르기…` opens the folder panel of macOS, in which one folder is chosen. It begins at the folder of the shown tab, and at the home folder of the person while no tab is shown. It says `새 탭을 열 폴더를 골라 주세요` and has the button `열기`. The chosen folder gets a tab as a folder of the menu does. When an open panel closes without a choice is in the requirement `An open menu gives way to another holder and to a question` of the spec `window`.

#### Scenario: What the panel shows

- **WHEN** the person chooses `폴더 고르기…`, and clicks two folders and a file in the panel, one after the other
- **THEN** the panel shows `새 탭을 열 폴더를 골라 주세요` and the button `열기`, at most one folder is selected at a time, and the file is never selected

#### Scenario: A folder is chosen

- **GIVEN** a shown tab in the folder `~/shop`, and a configuration with the start command `claude` and the resume command `claude --resume {session}`
- **WHEN** the person chooses `폴더 고르기…`, and in the panel, which begins at `~/shop`, the folder `/Users/person/shop/api`
- **THEN** a tab opens whose agent terminal runs `claude` in `~/shop/api`, and the menu has `~/shop/api` as its first folder from then on
- **AND** when that tab has the session `s1` and is `off`, and a viewer shows it, `claude --resume s1` runs in `~/shop/api`

#### Scenario: No tab is shown

- **GIVEN** a window without a tab
- **WHEN** the person chooses `폴더 고르기…`
- **THEN** the panel begins at the home folder of the person

#### Scenario: The panel is cancelled

- **WHEN** the person chooses `폴더 고르기…` and cancels the panel
- **THEN** no tab opens, and the menu holds the same folders as before

#### Scenario: The window changes to another computer while the panel is open

- **WHEN** the person chooses `폴더 고르기…` and selects a folder in the panel, and the window changes to the holder of 회사 맥 before `열기` is clicked
- **THEN** the panel is closed, and no tab opens on either computer

#### Scenario: A folder outside the home folder

- **WHEN** the person chooses the folder `/usr/share` in the panel
- **THEN** a tab opens in `/usr/share`, and the menu shows it by that path

### Requirement: The app keeps the last 10 folders in which it opened a tab

Each folder in which this app opened a tab of this computer is kept in a file of the app, each folder once, the last 10 of them. A folder leaves them when a tab could not be opened in it with `folder-missing`.

#### Scenario: An eleventh folder

- **GIVEN** tabs that were opened in the folders `~/a1` to `~/a10`, one after the other
- **WHEN** a tab is opened in `~/a11`
- **THEN** the menu holds `~/a11` to `~/a2`, and `~/a1` no more

#### Scenario: A folder is used again

- **GIVEN** the folders `~/blog`, `~/shop` and `~/docs` in the menu, in this order
- **WHEN** a tab is opened in `~/docs`
- **THEN** the menu holds `~/docs`, `~/blog` and `~/shop` in this order

#### Scenario: The app starts again

- **GIVEN** the folders `~/blog` and `~/shop` in the menu
- **WHEN** the app is quit and started again, and the tabs of both folders were closed
- **THEN** the menu holds both in the same order

#### Scenario: A folder is gone

- **GIVEN** a folder `~/old` in the menu that was deleted
- **WHEN** the person chooses it
- **THEN** the next menu does not hold `~/old`

#### Scenario: A tab cannot be opened for another reason

- **GIVEN** the folder `~/shop` in the menu, and a configuration whose start command is `claud`, a program that does not exist
- **WHEN** the person chooses `~/shop`
- **THEN** no tab opens, and the next menu still holds `~/shop`

#### Scenario: Another viewer opens a tab

- **GIVEN** the folder `~/shop` alone in the menu
- **WHEN** another viewer opens a tab in `~/docs` of this computer
- **THEN** the menu holds `~/shop` and not `~/docs`

#### Scenario: A tab is opened on another computer

- **WHEN** the person opens a tab in `~/work` of 회사 맥, and the window then shows this computer again
- **THEN** the menu does not hold `~/work` for it

### Requirement: No menu of folders opens for another computer

While the window shows another computer, the button `열기` and `cmd+o` open no menu, and a notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`.

#### Scenario: The window shows another computer

- **WHEN** the window shows the holder of 회사 맥, and the person clicks `열기`, or presses `cmd+o`
- **THEN** no menu opens, no tab opens on either computer, and the notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`

### Requirement: A secondary click on a row offers renaming and closing

A secondary click on a row of the agent list opens a menu with the items `이름 바꾸기` and `탭 닫기`, for the tab of that row. The window goes on showing the tab that it showed.

#### Scenario: The menu of a row that is not shown

- **GIVEN** a window that shows the first tab
- **WHEN** the person makes a secondary click on the third row
- **THEN** a menu opens with `이름 바꾸기` and `탭 닫기` in this order, and the window still shows the first tab

#### Scenario: Renaming is chosen

- **GIVEN** a window that shows the first tab
- **WHEN** the person chooses `이름 바꾸기` in the menu of the third row
- **THEN** the name in the third row is editable, as after a double click, and the window still shows the first tab

#### Scenario: Closing is chosen

- **GIVEN** a window that shows the first tab, and a third tab whose agent is `idle`
- **WHEN** the person chooses `탭 닫기` in the menu of the third row
- **THEN** the third tab is closed, and the first is still shown

#### Scenario: Closing asks first when the agent of the tab works

- **GIVEN** a third tab whose agent works
- **WHEN** the person chooses `탭 닫기` in the menu of its row
- **THEN** the window asks before the tab is closed, as it does for `cmd+w`

#### Scenario: The tab closes while its menu is open

- **GIVEN** an open menu of the third row
- **WHEN** another viewer closes that tab, and the person then chooses `탭 닫기`
- **THEN** no other tab is closed

### Requirement: A row that is dragged takes its tab to another place

When a person drags a row of the agent list to a place among the other rows and lets go, its tab takes that place in every viewer. The window goes on showing the tab that it showed.

#### Scenario: A row goes up

- **GIVEN** the tabs A, B, C and D in this order, and a window that shows B
- **WHEN** the person drags the row D between the rows A and B and lets go
- **THEN** the order is A, D, B, C in every viewer, and the window still shows B

#### Scenario: A row goes down to the end

- **GIVEN** the tabs A, B and C in this order
- **WHEN** the person drags the row A under the row C and lets go
- **THEN** the order is B, C, A

## MODIFIED Requirements

### Requirement: A new tab runs the start command in the set folder

A new tab opens in the folder and with the start command that the configuration of the asking viewer sets, and runs that command at once. A person may choose another folder for one tab, as the requirement `A person opens a tab in another folder` says.

#### Scenario: A person opens a tab

- **GIVEN** a configuration with the folder `~/work` and the start command `claude`
- **WHEN** the person presses `cmd+t`
- **THEN** a tab opens whose agent terminal runs `claude` in the folder `work` of the home folder

#### Scenario: A viewer on another device opens a tab

- **GIVEN** a viewer on another device whose configuration sets the folder `~/work` and the start command `codex`, and a viewer on the computer of the holder whose configuration sets `claude`
- **WHEN** the viewer on the other device opens a tab
- **THEN** `codex` runs on the computer of the holder, in the folder `work` of the home folder of that computer's user

### Requirement: An opening that fails leaves no tab

When a new tab cannot start its command, the tabs stay as they were, no program runs for the request, the result names the reason, and the window of the asking viewer shows the text for it. The result is `too-many-tabs` when 64 tabs exist, those that are being opened among them. The spec `holder` says when a start ends with each of the others.

| Result | Text |
| --- | --- |
| `folder-missing`, for the folder of the configuration | `폴더를 열 수 없어요: <folder>. 설정에서 새 탭의 폴더를 바꿔 주세요` |
| `folder-missing`, for a folder that was chosen for this tab | `폴더를 열 수 없어요: <folder>. 다른 폴더를 골라 주세요` |
| `command-missing` | `명령을 찾지 못했어요: <program>. 설치하거나 설정에서 새 탭의 명령을 바꿔 주세요` |
| `no-terminal` | `새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 다시 시도해 주세요` |
| `no-memory` | `메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 다시 시도해 주세요` |
| `shell-not-started` | `셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인해 주세요` |
| `start-timed-out` | `10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인해 주세요` |
| `too-many-tabs` | `탭은 64개까지 열 수 있어요. 탭을 닫고 다시 시도해 주세요` |

#### Scenario: The folder is gone

- **GIVEN** the tabs `로그인` and `결제` in this order, and a configuration whose folder `~/work` was deleted
- **WHEN** the person opens a tab
- **THEN** the result is `folder-missing`, the tabs are `로그인` and `결제` in this order, no program runs for the request, and the window shows `폴더를 열 수 없어요: ~/work. 설정에서 새 탭의 폴더를 바꿔 주세요`

#### Scenario: The folder that was chosen for the tab is gone

- **GIVEN** the tabs `로그인` and `결제` in this order, and a folder `~/old` in the menu of the button `열기` that was deleted
- **WHEN** the person chooses `~/old`
- **THEN** the tabs are `로그인` and `결제` in this order, and the window shows `폴더를 열 수 없어요: ~/old. 다른 폴더를 골라 주세요`

#### Scenario: The command is not found

- **GIVEN** a configuration whose start command is `claud`, a program that does not exist
- **WHEN** the person opens a tab
- **THEN** the result is `command-missing`, the number of tabs is unchanged, and the window shows `명령을 찾지 못했어요: claud. 설치하거나 설정에서 새 탭의 명령을 바꿔 주세요`

#### Scenario: The system gives no terminal

- **WHEN** the system refuses a further pseudo-terminal while a tab is opened
- **THEN** the result is `no-terminal`, the number of tabs is unchanged, and the window shows the text for `no-terminal`

#### Scenario: The system gives no memory

- **WHEN** the system gives no memory for the terminal of a tab that is opened
- **THEN** the result is `no-memory`, the number of tabs is unchanged, and the window shows the text for `no-memory`

#### Scenario: The shell that looks for the program does not start

- **GIVEN** a user whose login shell is a path without a file
- **WHEN** the person opens a tab
- **THEN** the result is `shell-not-started`, the number of tabs is unchanged, and the window shows the text for `shell-not-started`

#### Scenario: The program does not run in time

- **GIVEN** a startup file of the shell that waits for an answer
- **WHEN** the person opens a tab
- **THEN** the result is `start-timed-out` 10 seconds later, the number of tabs is unchanged, and the window shows the text for `start-timed-out`

#### Scenario: The shell is ready after the time is over

- **GIVEN** a startup file of the shell that takes 12 seconds
- **WHEN** the person opens a tab and 15 seconds pass
- **THEN** the number of tabs is unchanged, and no program runs for the request

#### Scenario: The sixty-fifth tab

- **GIVEN** 64 tabs
- **WHEN** the person opens a tab
- **THEN** the result is `too-many-tabs`, there are 64 tabs, no program is started, and the window shows the text for `too-many-tabs`

#### Scenario: A tab is asked for while the sixty-fourth is being opened

- **GIVEN** 63 tabs, and a further one whose command does not run yet
- **WHEN** the person opens a tab
- **THEN** the result is `too-many-tabs`, and no program is started for the request

### Requirement: The default keys act on tabs

Without a configuration, these keys act as the table says in a viewer. A key of the table reaches no program, also when it has nothing to act on.

| Key | Act |
| --- | --- |
| `cmd+t` | Open a new tab |
| `cmd+o` | Open the menu of the folders for a new tab |
| `cmd+1` to `cmd+9` | Show the tab at that place |
| `cmd+shift+[` | Show the tab before |
| `cmd+shift+]` | Show the tab after |
| `cmd+shift+up` | Move the shown tab one place up |
| `cmd+shift+down` | Move the shown tab one place down |
| `cmd+shift+r` | Rename the shown tab |
| `cmd+j` | Open or close the drawer of the shown tab |
| `cmd+shift+j` | Move the keyboard between the agent and the open drawer |
| `cmd+w` | Close what has the keyboard, which is the settings while they are open |

#### Scenario: A new tab is asked for

- **GIVEN** the tabs A and B, and a viewer that shows A
- **WHEN** the person presses `cmd+t`
- **THEN** a third tab opens, and the viewer shows it

#### Scenario: The menu of the folders is asked for

- **GIVEN** a viewer that shows a tab, and the folder `~/shop` among those used before
- **WHEN** the person presses `cmd+o`
- **THEN** the menu with `~/shop` and `폴더 고르기…` opens, as after a click on the button `열기`

#### Scenario: A place is pressed

- **GIVEN** 11 tabs, and a viewer that shows the tenth
- **WHEN** the person presses one of the keys `cmd+1` to `cmd+9`
- **THEN** the viewer shows the tab at the place that the key names, from the first for `cmd+1` to the ninth for `cmd+9`

#### Scenario: A place without a tab is pressed

- **GIVEN** 3 tabs, and a viewer that shows the first
- **WHEN** the person presses `cmd+5`
- **THEN** the viewer still shows the first, and no program receives a byte

#### Scenario: The tab before is asked for

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+[`
- **THEN** the viewer shows A

#### Scenario: The tab after is asked for

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+]`
- **THEN** the viewer shows C

#### Scenario: The shown tab is moved up

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+up`
- **THEN** the order is B, A, C, and the viewer still shows B

#### Scenario: The shown tab is moved down

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+down`
- **THEN** the order is A, C, B, and the viewer still shows B

#### Scenario: The first tab is moved up

- **GIVEN** the tabs A, B and C, and a viewer that shows A
- **WHEN** the person presses `cmd+shift+up`
- **THEN** the order is A, B, C

#### Scenario: A new name is asked for

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+r`
- **THEN** the name of B is editable in its row

#### Scenario: The drawer is asked for twice

- **GIVEN** a viewer that shows a tab with a closed drawer
- **WHEN** the person presses `cmd+j`, and presses it again after the drawer has opened
- **THEN** the drawer is open after the first press and closed after the second

#### Scenario: The other terminal is asked for

- **GIVEN** a viewer that shows a tab with an open drawer, with the keyboard in the agent terminal
- **WHEN** the person presses `cmd+shift+j`
- **THEN** the keyboard is in the drawer

#### Scenario: The key to close is pressed twice

- **GIVEN** the tabs A and B, and a viewer that shows B, whose agent is `idle` and whose open drawer has the keyboard and a shell that waits at its prompt
- **WHEN** the person presses `cmd+w`, and presses it again after the drawer has closed
- **THEN** the drawer of B is closed after the first press, and B is closed after the second

#### Scenario: The programs ask for every key

- **GIVEN** a tab whose agent and whose drawer program use the kitty keyboard protocol
- **WHEN** the person presses each key of the table, among them `cmd+shift+j` with the drawer closed and `cmd+shift+up` on the first tab
- **THEN** neither program receives a byte for it, apart from those that the spec `window` gives for Command and Shift by themselves

### Requirement: The key to close acts on what has the keyboard

`cmd+w` closes the drawer when the keyboard is in the drawer, and its shell lives on. It closes the tab when the keyboard is in the agent terminal, and the window when there is no tab. While the settings are open it closes them, and no tab, no drawer and no window.

#### Scenario: The keyboard is in the drawer

- **GIVEN** an open drawer with the keyboard in it
- **WHEN** the person presses `cmd+w`
- **THEN** the drawer closes, its shell runs on, and the tab stays

#### Scenario: The keyboard is in the agent terminal

- **GIVEN** a tab whose agent is `idle` and that has no drawer shell
- **WHEN** the person presses `cmd+w` in the agent terminal
- **THEN** the tab closes

#### Scenario: There is no tab

- **GIVEN** a window without a tab
- **WHEN** the person presses `cmd+w`
- **THEN** the window closes

#### Scenario: The settings are open

- **GIVEN** settings that were opened beside a tab whose agent is `idle` and whose open drawer had the keyboard, or in a window without a tab
- **WHEN** the person presses `cmd+w`
- **THEN** the settings close, the tab and its open drawer stay, and so does the window
