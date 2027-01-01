## RENAMED Requirements

- FROM: `### Requirement: The button `폴더…` opens a menu of folders`
- TO: `### Requirement: The button `▾` opens a menu of folders`

## MODIFIED Requirements

### Requirement: The app opens a tab when it starts and there is none

When the app starts and the holder has no tab, one new tab opens. Viewers that ask for this first tab at the same time show the same one, and one that asks while another new tab is being opened shows that one. While the window asks in which folder Claude starts, as the spec `first-start` says, no first tab opens. It opens when that folder is chosen.

#### Scenario: The first start

- **GIVEN** a holder without a tab, and a configuration of the person that sets the folder `~/`
- **WHEN** the app starts
- **THEN** there is one tab, and it runs the start command

#### Scenario: Two viewers start together

- **GIVEN** a holder without a tab
- **WHEN** two viewers ask for the first tab at the same time
- **THEN** there is one tab, and both viewers show it

#### Scenario: A viewer starts while another opens a new tab

- **GIVEN** a holder without a tab, and a viewer that asked for a new tab with `cmd+t`, whose command does not run yet
- **WHEN** a second viewer asks for the first tab, and then the command runs
- **THEN** there is one tab, and both viewers show it

#### Scenario: A tab exists

- **GIVEN** a holder with one tab
- **WHEN** the app starts
- **THEN** there is still one tab

#### Scenario: The folder is not chosen yet

- **GIVEN** a holder without a tab, and no file that sets the folder of new tabs
- **WHEN** the app starts, and the person presses `시작` a minute later
- **THEN** there is no tab before the press and one after it

### Requirement: The row of the shown tab is marked

Each viewer marks in its agent list the row of the tab that it shows, and no other row, as the shown one. While the settings stand in the place of the terminals, no row of a tab is marked.

#### Scenario: Two viewers show different tabs

- **GIVEN** the tabs A, B and C
- **WHEN** one viewer shows B, and another shows C
- **THEN** the row of B alone is marked as the shown one in the first viewer, and the row of C alone in the second

#### Scenario: The settings are open

- **GIVEN** the tabs A and B, and a viewer that shows B
- **WHEN** the person opens the settings and closes them
- **THEN** neither row is marked while the settings are open, and the row of B is marked after that

### Requirement: The button `▾` opens a menu of folders

The button `▾` at the right of the line `새 탭`, which is read as `다른 폴더에서 새 탭 열기`, and `cmd+o` open a menu. It has the title `다른 폴더에서 새 탭`, which cannot be chosen, then the folders used before, the last one first, and under a line the item `폴더 고르기…`. The item of a folder shows its name, two spaces and its path. The name is the last part of the path, the whole path when it has no part, and `홈 폴더` for the home folder. When no folder was used before, the menu holds the title and `폴더 고르기…` alone.

#### Scenario: Two folders were used before

- **GIVEN** tabs that were opened in `~/shop` and then in `~/work/blog`
- **WHEN** the person clicks `▾`, or presses `cmd+o`
- **THEN** the menu holds the title `다른 폴더에서 새 탭`, `blog  ~/work/blog`, `shop  ~/shop`, a line and `폴더 고르기…` in this order

#### Scenario: The home folder and a folder outside it

- **GIVEN** tabs that were opened in `/usr/share` and then in `~/`
- **WHEN** the person clicks `▾`
- **THEN** the menu holds `홈 폴더  ~/` and `share  /usr/share` under its title

#### Scenario: The folder that holds all others

- **GIVEN** a tab that was opened in `/`
- **WHEN** the person presses `▾`
- **THEN** the menu shows `/  /` for that folder

#### Scenario: No folder was used before

- **GIVEN** an app that has opened no tab yet
- **WHEN** the person clicks `▾`
- **THEN** the menu holds the title and `폴더 고르기…` alone

#### Scenario: The title is clicked

- **WHEN** the person opens the menu and clicks its title
- **THEN** no tab opens, and no panel does

### Requirement: A person opens a tab in another folder

The choice of a folder in the menu of `▾` opens a tab there with the start command and the resume command that the configuration sets. The folder of the configuration stays as it is.

#### Scenario: A folder that was used before

- **GIVEN** a configuration with the folder `~/` and the start command `claude`, and the folder `~/shop` in the menu
- **WHEN** the person clicks `▾` and chooses `shop  ~/shop`
- **THEN** a tab opens whose agent terminal runs `claude` in `~/shop`
- **AND** the next `cmd+t` opens a tab in `~/`

#### Scenario: The session of such a tab is continued

- **GIVEN** a configuration with the resume command `claude --resume {session}`, and a tab that was opened by the choice of `~/shop`, has the session `s1` and is `off`
- **WHEN** a viewer shows the tab
- **THEN** `claude --resume s1` runs in `~/shop`

#### Scenario: The menu is left

- **WHEN** the person opens the menu and presses Escape
- **THEN** no tab opens

### Requirement: No menu of folders opens for another computer

While the window shows another computer, the button `▾` and `cmd+o` open no menu, and a notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`.

#### Scenario: The window shows another computer

- **WHEN** the window shows the holder of 회사 맥, and the person clicks `▾`, or presses `cmd+o`
- **THEN** no menu opens, no tab opens on either computer, and the notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`

### Requirement: An opening that fails leaves no tab

When a new tab cannot start its command, the tabs stay as they were, no program runs for the request, the result names the reason, and the window of the asking viewer shows the text for it. The result is `too-many-tabs` when 64 tabs exist, those that are being opened among them. The spec `holder` says when a start ends with each of the others.

| Result | Text |
| --- | --- |
| `folder-missing`, for the folder of the configuration | `폴더를 열 수 없어요: <folder>. 설정에서 새 탭의 폴더를 바꿔 주세요` |
| `folder-missing`, for a folder that was chosen for this tab | `폴더를 열 수 없어요: <folder>. 다른 폴더를 골라 주세요` |
| `command-missing` | `명령을 찾지 못했어요: <program>. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` |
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

- **GIVEN** the tabs `로그인` and `결제` in this order, and a folder `~/old` in the menu of the button `▾` that was deleted
- **WHEN** the person chooses `~/old`
- **THEN** the tabs are `로그인` and `결제` in this order, and the window shows `폴더를 열 수 없어요: ~/old. 다른 폴더를 골라 주세요`

#### Scenario: The command is not found

- **GIVEN** a configuration whose start command is `claud`, a program that does not exist
- **WHEN** the person opens a tab
- **THEN** the result is `command-missing`, the number of tabs is unchanged, and the window shows `명령을 찾지 못했어요: claud. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요`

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
| `cmd+shift+u` | Show the next tab that asks for the person |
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
- **THEN** the menu with `~/shop` and `폴더 고르기…` opens, as after a click on the button `▾`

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
