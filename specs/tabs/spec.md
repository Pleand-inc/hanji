# tabs

## Purpose

A person runs several coding agents side by side, one in each tab, sees in one list which of them wait for the person, and types shell commands beside an agent without leaving its tab. This spec says what a tab is, how it opens, closes and comes back, what the agent list shows, and what the default keys do.

The holder keeps the tabs, and each viewer shows them. The spec `holder` owns how a folder and a program are found, how a program is started and ended, how the tabs are saved, and the messages and results between a viewer and the holder. The spec `engine` owns how a status report is read. The spec `window` owns how a tab and the list are drawn, and the spec `lisp` how a person changes a key, a look, the folder and the commands. Where this spec names a default, the configuration can set another value.

A tab is in one of three conditions, made of the state that the spec `holder` gives its agent terminal: `running` for `running`, `ended` for `ended`, and `off` for `not-started`, the state after the holder ended and before the agent is started again. While a program is `starting`, the tab keeps the condition it had.

The start command of a tab is the command that begins a new agent, and its resume command is the one that continues a session of that agent. Both are lists of a program and its arguments. A new tab gets its folder and these two from the options `:new-tab-folder`, `:new-tab-command` and `:new-tab-resume-command` of the spec `lisp`, and the two that hanji ships for Claude Code are `claude-command` and `claude-resume-command` there.

## Requirements

### Requirement: A tab has one agent terminal and at most one drawer

Every tab has exactly one agent terminal and either no drawer shell or one, and every terminal belongs to exactly one tab, except that of the quick shell of the spec `quick-terminal`, which belongs to none.

#### Scenario: A tab was opened

- **WHEN** a tab was opened and its drawer was not
- **THEN** the tab has one agent terminal and no drawer shell

#### Scenario: The drawer is opened twice

- **GIVEN** a tab whose drawer shell runs
- **WHEN** the drawer is closed and opened again
- **THEN** the tab has one agent terminal and the same one drawer shell

#### Scenario: Two tabs have a drawer shell

- **GIVEN** two tabs whose drawers were opened
- **WHEN** the terminals of both tabs are read
- **THEN** there are four, and each is the agent terminal or the drawer shell of one tab alone

#### Scenario: The quick shell runs beside a tab

- **GIVEN** a tab without a drawer shell, and a quick shell that runs
- **WHEN** the terminals of the tab are read
- **THEN** there is one, its agent terminal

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

### Requirement: A tab keeps the folder and the commands it was opened with

A change of the configuration changes the folder and the commands of the tabs that are opened after it, and of no tab that exists.

#### Scenario: The configuration changes

- **GIVEN** a tab that was opened with the folder `~/work`, the start command `claude` and the resume command `claude --resume {session}`
- **WHEN** the configuration sets the folder `~/other`, the start command `codex` and the resume command `codex resume {session}`, and the person opens a second tab
- **THEN** the first tab has the folder and the two commands it was opened with, and the second has those that the configuration sets now

### Requirement: A new tab goes to the end

A new tab takes the place after the last tab.

#### Scenario: The first of three tabs is shown

- **GIVEN** three tabs, and a viewer that shows the first
- **WHEN** it opens a tab
- **THEN** the new tab is the fourth, and the other three keep their places

### Requirement: A new tab is in the list once its command runs

Until the start command of a new tab runs, no viewer has the tab in its list, and the viewer that asked for it shows what it showed before.

#### Scenario: The command takes long to start

- **GIVEN** three tabs, a viewer that shows the first, and a startup file of the shell that takes 8 seconds
- **WHEN** the viewer opens a tab
- **THEN** for 8 seconds every viewer has three tabs and this one shows the first, and then there are four and it shows the new one

### Requirement: A new tab is shown where it was asked for

The viewer that asked for a new tab shows it with the keyboard in its agent terminal, and every other viewer goes on showing the tab it showed. A viewer that showed no tab, because there was none, shows the new one too.

#### Scenario: Another tab was shown

- **GIVEN** three tabs, and two viewers that both show the first
- **WHEN** one viewer opens a tab
- **THEN** that viewer shows the new tab with the keyboard in its agent terminal, and the other viewer shows the first

#### Scenario: No tab was shown

- **GIVEN** a holder without a tab, and two viewers that show `열린 탭이 없어요`
- **WHEN** one viewer opens a tab
- **THEN** both viewers show the new tab

### Requirement: An opening that fails leaves no tab

When a new tab cannot start its command, the tabs stay as they were, no program runs for the request, the result names the reason, and the window of the asking viewer shows the text for it. The result is `too-many-tabs` when 64 tabs exist, those that are being opened among them. The spec `holder` says when a start ends with each of the others.

| Result | Text |
| --- | --- |
| `folder-missing`, for the folder of the configuration | `폴더를 열 수 없어요: <folder>. 설정에서 시작 폴더를 바꿔 주세요` |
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
- **THEN** the result is `folder-missing`, the tabs are `로그인` and `결제` in this order, no program runs for the request, and the window shows `폴더를 열 수 없어요: ~/work. 설정에서 시작 폴더를 바꿔 주세요`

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

### Requirement: A tab without a given name is named after its agent

A tab to which no person gave a name and that has no asked text has the title that the program of its agent terminal set last, without the symbols and spaces at its start. That title holds after its program ended, and until the next program sets one. A title that was set before the program ran, such as one of the shell, names nothing. When no title was set, or nothing of it is left, the name is the file name of the program in the start command. A symbol is a character of the category S of Unicode, so `·` and `*` stay.

#### Scenario: The agent sets a title

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets the title `✳ Fix the login` or `$+ Fix the login`
- **THEN** the name of the tab is `Fix the login`

#### Scenario: A title starts with a mark that is no symbol

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets the title `· Fix the login` or `* Fix the login`
- **THEN** the name of the tab is that title, with its mark

#### Scenario: A title holds a symbol after its start

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets the title `✳ a + b ✳`
- **THEN** the name of the tab is `a + b ✳`

#### Scenario: The agent sets another title

- **GIVEN** a tab named `Fix the login` after the title of its agent
- **WHEN** its agent sets the title `Write the tests`
- **THEN** the name of the tab is `Write the tests`

#### Scenario: The shell sets a title before the agent runs

- **GIVEN** a login shell that sets the title `zsh` before it runs a program
- **WHEN** a tab opens with the start command `claude`, and the program sets no title and reports no prompt
- **THEN** the name of the tab is `claude`

#### Scenario: Only the symbol of the title changes

- **GIVEN** a tab named `Fix the login` after the title `✳ Fix the login`
- **WHEN** its agent sets the title `⠂ Fix the login`
- **THEN** the name of the tab stays `Fix the login`

#### Scenario: The agent sets no title

- **WHEN** a tab opens with the start command `/opt/homebrew/bin/claude`, and the program reports no prompt and sets no title, or the title `✳ ` alone
- **THEN** the name of the tab is `claude`

#### Scenario: A program in the drawer sets a title

- **GIVEN** a tab named `Fix the login` after the title of its agent
- **WHEN** a program in its drawer sets the title `vim`
- **THEN** the name of the tab stays `Fix the login`

#### Scenario: The agent is started again

- **GIVEN** a tab without a given name that is `ended` and was named `Fix the login` after the title of its agent
- **WHEN** the person presses Enter, and the new agent sets no title
- **THEN** the name of the tab stays `Fix the login`

#### Scenario: The agent that was started again sets a title

- **GIVEN** a tab without a given name that is `ended` and was named `Fix the login` after the title of its agent
- **WHEN** the person presses Enter, and the new agent sets the title `Write the tests`
- **THEN** the name of the tab is `Write the tests`

### Requirement: A name that a person gave stays

A name that a person gave holds until the person gives another, whatever title the program sets, whatever a program tells and whatever the person asks of the agent. Giving an empty name takes the given name away, and the tab is named after its asked text or its agent again.

#### Scenario: The agent sets a title after the person named the tab

- **GIVEN** a tab that a person named `로그인`
- **WHEN** its agent sets the title `Fix the login`
- **THEN** the name of the tab is `로그인`

#### Scenario: The person gives another name

- **GIVEN** a tab that a person named `로그인`
- **WHEN** a person gives it the name `결제`
- **THEN** the name of the tab is `결제`

#### Scenario: The person gives an empty name

- **GIVEN** a tab without an asked text that a person named `로그인`, and whose agent set the title `Fix the login`
- **WHEN** the person gives a name without a character, or one of spaces alone
- **THEN** the name of the tab is `Fix the login`

#### Scenario: An asked text comes after the person named the tab

- **GIVEN** a tab that a person named `로그인`
- **WHEN** its agent reports the prompt `결제를 고쳐 줘`, and a program tells the asked text `결제 고치기`
- **THEN** the name of the tab is `로그인` after each

#### Scenario: The person takes the given name of a tab with an asked text away

- **GIVEN** a tab with the asked text `로그인 고치기` that a person named `로그인`, and whose agent set the title `Fix the login`
- **WHEN** the person gives a name without a character
- **THEN** the name of the tab is `로그인 고치기`

### Requirement: A name has at most 80 characters

A name, an asked text and a place text have at most 80 characters, counted as a reader counts them (grapheme clusters), and at most 1,024 bytes of UTF-8. A longer name from a person is refused with the result `name-too-long`. A longer title, a longer asked text and a longer place text are cut at the last whole character that fits.

#### Scenario: A person gives a name that is too long

- **GIVEN** a tab named `로그인`
- **WHEN** a viewer asks for a name of 81 characters, or for one of 80 characters that takes 2,000 bytes
- **THEN** the result is `name-too-long`, and the name stays `로그인`

#### Scenario: A title is too long

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets a title of 200 letters
- **THEN** the name is the first 80 letters of it

#### Scenario: The characters are few and the bytes are many

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets a title of 80 characters that takes 2,000 bytes
- **THEN** the name is the longest start of it that ends at a whole character and takes at most 1,024 bytes

#### Scenario: A told text is too long

- **WHEN** a program tells an asked text and a place text of 200 letters each, and then of 80 characters that take 2,000 bytes each
- **THEN** each telling is accepted, and each text is the first 80 letters after the first, and after the second the longest start that ends at a whole character and takes at most 1,024 bytes

#### Scenario: A prompt and the name of its folder are too long

- **WHEN** an agent reports a prompt of 200 letters and a folder whose last part has 200 letters
- **THEN** the asked text and the place text of its tab are the first 80 letters of each

### Requirement: A name holds no hidden character

Control characters, line breaks and the characters that change the direction of text are taken out of a name, of an asked text and of a place text before its length is counted and before it is kept, whether a person or a program gave it. Of an asked text and of a place text, the line is chosen before that.

#### Scenario: A title or a given name holds a hidden character

- **WHEN** an agent sets a title, or a person gives a name, that holds U+202E, U+2066, U+0001 or a line break between `abc` and `def`
- **THEN** the name is `abcdef`

#### Scenario: A name is too long only with its hidden characters

- **WHEN** an agent sets a title, or a person gives a name, of 80 letters with U+202E before each of them
- **THEN** the name is the 80 letters

#### Scenario: An asked text or a place text holds a hidden character

- **WHEN** a program tells an asked text and a place text, or an agent reports a prompt and a folder whose last part is such a text, that holds U+202E, U+2066 or U+0001 between `abc` and `def`
- **THEN** each of the two texts is `abcdef`

#### Scenario: An asked text is too long only with its hidden characters

- **WHEN** a program tells an asked text of 80 letters with U+202E before each of them
- **THEN** the asked text is the 80 letters

#### Scenario: A text of a prompt is too long only with its hidden characters

- **WHEN** an agent reports a prompt, and a folder whose last part is such a text, of 80 letters with U+202E before each of them
- **THEN** the asked text and the place text are each the 80 letters

#### Scenario: A hidden character stands before a line break

- **WHEN** a program tells an asked text of U+202E, a line break and `로그인 고치기`
- **THEN** the asked text is `로그인 고치기`

### Requirement: A name that shows as nothing counts as empty

A given name, a title, an asked text or a place text that holds nothing but spaces and characters without a visible form, such as U+200B and U+2800, counts as an empty name, as no title or as an empty text.

#### Scenario: A person gives a name that cannot be seen

- **GIVEN** a tab without an asked text that a person named `로그인`, and whose agent set the title `Fix the login`
- **WHEN** the person gives a name of U+200B alone, of U+2800 alone, of three spaces alone, or of a space between U+3164 and U+FE0F
- **THEN** the name of the tab is `Fix the login`

#### Scenario: An agent sets a title that cannot be seen

- **GIVEN** a tab without a given name and without an asked text, with the start command `claude`
- **WHEN** its agent sets a title of U+200B alone, of U+2800 alone, of three spaces alone, or of a space between U+3164 and U+FE0F
- **THEN** the name of the tab is `claude`

#### Scenario: A program tells texts that cannot be seen

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an asked text and a place text of U+200B alone, of U+2800 alone, or of three spaces alone
- **THEN** both texts are empty

### Requirement: A person moves a tab to another place

A tab can be moved to any place from the first to the last. The other tabs keep their order among themselves, and nothing else of a tab changes. Every viewer goes on showing the tab it showed. A place outside that range is refused with the result `no-such-place`.

#### Scenario: The last tab moves to the front

- **GIVEN** the tabs A, B and C in this order
- **WHEN** C is moved to the first place
- **THEN** the order is C, A, B, and each program goes on running

#### Scenario: A tab moves towards the end

- **GIVEN** the tabs A, B, C and D in this order
- **WHEN** A is moved to the third place, and then to the fourth
- **THEN** the order is B, C, A, D, and then B, C, D, A

#### Scenario: The moved tab has a name, a status and an open drawer

- **GIVEN** the tabs A and B, of which B has the given name `로그인`, the status `working` and an open drawer
- **WHEN** B is moved to the first place
- **THEN** B has the same name, status and terminals, and its drawer is open

#### Scenario: Another viewer moves a tab

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** another viewer moves C to the first place
- **THEN** the first viewer still shows B

#### Scenario: The place does not exist

- **GIVEN** three tabs
- **WHEN** a viewer asks to move one to the fifth place
- **THEN** the result is `no-such-place`, and the order is unchanged

### Requirement: Closing a tab ends its programs

When a tab is closed, it leaves the list at once and the programs of its agent terminal and of its drawer shell are ended. A terminal whose program has not ended yet stays known to the holder until it has, so that no terminal runs unknown to it.

#### Scenario: A tab with a drawer shell is closed

- **GIVEN** a tab with an agent terminal and a drawer shell
- **WHEN** the tab is closed
- **THEN** the tab is gone from the list of every viewer, and the holder ends both programs

#### Scenario: A program does not end at once

- **GIVEN** a tab whose agent ignores the first signal to end
- **WHEN** the tab is closed
- **THEN** the tab is gone from the list, and the holder still counts the terminal until the program has ended

### Requirement: Closing asks first when work would be lost

The holder refuses to close a tab with the result `needs-confirmation`, and leaves it as it was, when the request does not say that a person confirmed it and one of these holds: the tab is `running` and its status is `working`, `blocked` or none, or a command runs in the drawer. The spec `holder` says when a command runs in the drawer.

#### Scenario: The agent works

- **GIVEN** a tab whose agent has the status `working` or `blocked`
- **WHEN** the person presses `cmd+w`
- **THEN** the tab stays, its programs run on, and the window asks

#### Scenario: The agent never reported

- **GIVEN** a tab whose agent runs and reported no status
- **WHEN** the person presses `cmd+w`
- **THEN** the tab stays, and the window asks

#### Scenario: A command runs in the drawer

- **GIVEN** a tab whose agent has the status `idle` and whose drawer shell runs `pnpm dev`
- **WHEN** the person presses `cmd+w` with the keyboard in the agent terminal
- **THEN** the tab stays, and the window asks

#### Scenario: Nothing would be lost

- **GIVEN** a tab whose agent has the status `idle`, `done` or `error`, and whose drawer shell, if there is one, waits at its prompt
- **WHEN** the person presses `cmd+w` with the keyboard in the agent terminal
- **THEN** the tab closes without a question

#### Scenario: The agent does not run

- **GIVEN** a tab that is `ended` or `off` and has no drawer shell
- **WHEN** the person presses `cmd+w`
- **THEN** the tab closes without a question

#### Scenario: The request says that a person confirmed it

- **GIVEN** a tab whose agent has the status `working`
- **WHEN** a viewer asks to close it and says that a person confirmed it
- **THEN** the tab closes

### Requirement: The answer to the question decides whether the tab closes

When the holder refuses a closing with `needs-confirmation`, the window of the asking viewer asks the person, with the buttons `닫기` and `취소`. `닫기` closes the tab. `취소` or Escape leaves it as it was, with the keyboard in the terminal it was in before. When the tab closes meanwhile, the question goes. A closing that is refused while a question is shown, such as the next one of a command that closes several tabs, is asked after that question got its answer, one question at a time and none left out.

#### Scenario: The person confirmed

- **GIVEN** a tab whose agent has the status `working`
- **WHEN** the person presses `닫기` in the question
- **THEN** the tab closes

#### Scenario: The person cancelled

- **GIVEN** a tab whose agent has the status `working`
- **WHEN** the person presses `취소` or Escape in the question
- **THEN** the tab stays, and the keyboard is in the terminal it was in before

#### Scenario: The tab closes while the question is shown

- **GIVEN** a viewer that asks whether to close a tab
- **WHEN** another viewer closes that tab
- **THEN** the question is gone, and no other tab closes

#### Scenario: A command closes two tabs that work

- **GIVEN** two tabs whose agents have the status `working`, and a command that closes both
- **WHEN** the command runs, and the person presses `취소` in the first question and `닫기` in the second
- **THEN** one question is shown at a time, the first tab stays and the second closes

### Requirement: The question before closing keeps the keys

While the question before closing is shown, two keys answer it: Escape as `취소` does, and Command with Return as `닫기` does. No other key answers it, and no key reaches a terminal or runs a command.

#### Scenario: The person confirms with the keyboard

- **GIVEN** a tab whose agent has the status `working`, and the question whether to close it
- **WHEN** the person presses Command with Return
- **THEN** the tab closes, as with `닫기`

#### Scenario: The person types while the question is shown

- **GIVEN** a tab whose agent has the status `blocked`, and the question whether to close it
- **WHEN** the person types `y`, presses Enter and presses `cmd+t`
- **THEN** the question is still shown, no terminal receives a key, and no tab opens or closes

### Requirement: The question before closing names what stops

The text of the question says which work stops, as the refusal `needs-confirmation` names it.

| What would be lost | Text |
| --- | --- |
| The work of the agent | `탭을 닫을까요? 에이전트의 작업이 중단되고, 되돌릴 수 없어요` |
| The command in the drawer | `탭을 닫을까요? 서랍에서 실행 중인 명령이 중단되고, 되돌릴 수 없어요` |
| Both | `탭을 닫을까요? 에이전트의 작업과 서랍에서 실행 중인 명령이 중단되고, 되돌릴 수 없어요` |

#### Scenario: Only the agent works

- **WHEN** the window asks about a tab whose agent works and whose drawer runs no command
- **THEN** it shows the text for the work of the agent

#### Scenario: Only the drawer runs a command

- **WHEN** the window asks about a tab whose agent is `idle` and whose drawer runs a command
- **THEN** it shows the text for the command in the drawer

#### Scenario: Both run

- **WHEN** the window asks about a tab whose agent works and whose drawer runs a command
- **THEN** it shows the text for both

### Requirement: The neighbour is shown after the shown tab closes

A viewer that showed the closed tab shows the tab that took its place, or the last tab when none did. A viewer that showed another tab goes on showing that one.

#### Scenario: A tab in the middle closes

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** B is closed
- **THEN** that viewer shows C

#### Scenario: The last in the order closes

- **GIVEN** the tabs A, B and C, and a viewer that shows C
- **WHEN** C is closed
- **THEN** that viewer shows B

#### Scenario: Another tab closes

- **GIVEN** the tabs A, B and C, and a viewer that shows C
- **WHEN** A is closed
- **THEN** that viewer shows C

### Requirement: The window stays when the last tab closes

After the last tab closed, the holder has no tab and opens none by itself. The window stays open and shows `열린 탭이 없어요` with a button `새 탭` that opens a tab. It shows the same whenever there is no tab, also when none was closed, unless an opening was refused.

#### Scenario: The last tab closes

- **GIVEN** one tab
- **WHEN** it is closed
- **THEN** there is no tab, no program is started, and the window shows `열린 탭이 없어요` and the button `새 탭`

#### Scenario: The button is pressed

- **GIVEN** a window that shows `열린 탭이 없어요`
- **WHEN** the person presses `새 탭`
- **THEN** there is one tab, and the window shows it

#### Scenario: The first tab cannot be opened

- **GIVEN** a holder without a tab, and a computer without the program `claude` of the start command
- **WHEN** the app starts
- **THEN** the window shows the text for `command-missing` with the button `새 탭`

### Requirement: A tab stays when its agent ends by itself

When the program of an agent terminal ends without a request to close, the tab becomes `ended`. It keeps its place, its name, its drawer shell and what the agent left on the screen of its terminal, which the spec `engine` gives for a program that ended, and shows `에이전트가 끝났어요. Enter를 누르면 다시 시작해요` in a box over it, which has the place and the size of the box that a drawer shows when its shell failed. An open drawer stays open, and the keyboard stays in the terminal that had it.

#### Scenario: The person leaves the agent

- **GIVEN** three tabs, of which the second is named `로그인`, has a drawer shell and has an agent terminal that is 1,000 points wide
- **WHEN** the agent of the second ends with the exit status 0
- **THEN** the tab is `ended`, it is still the second and named `로그인`, its drawer shell runs on, and the tab shows what the agent left on the screen, with `에이전트가 끝났어요. Enter를 누르면 다시 시작해요` in a box whose lower edge is 8 points above the end of the agent terminal, 608 points wide, and as high as its two lines of text with a blank of 12 points above and below them

#### Scenario: The agent ends while the drawer has the keyboard

- **GIVEN** a tab with an open drawer that has the keyboard
- **WHEN** the agent of the tab ends with the exit status 0, and the person presses `l`
- **THEN** the tab is `ended`, its drawer is still open, and the drawer shell receives `l`

#### Scenario: The agent ends while its terminal has the keyboard

- **GIVEN** a tab with an open drawer, whose agent terminal has the keyboard
- **WHEN** the agent of the tab ends with the exit status 0, and the person presses `l`
- **THEN** the drawer shell receives nothing

#### Scenario: The agent terminal is narrow and low

- **GIVEN** a tab that is 400 points wide, with an agent terminal of 5 rows of 12 points above an open drawer
- **WHEN** the agent of the tab ends with the exit status 0
- **THEN** the box is 400 points wide, its lower edge is 8 points above the end of the agent terminal, and no part of it is over the drawer

#### Scenario: The agent is killed

- **WHEN** a signal ends the agent of a tab
- **THEN** the tab is `ended`, and the other tabs are unchanged

### Requirement: Enter starts the agent of an ended tab again

Enter in the agent terminal of a tab that is `ended` starts the agent again in that terminal and in the folder of the tab. Every other key that is no key of hanji does nothing there.

#### Scenario: Enter is pressed

- **GIVEN** a tab with the folder `~/work` that is `ended`
- **WHEN** the person presses Enter in its agent terminal
- **THEN** the agent runs in `~/work`, and the tab is `running`, in its place and with its given name, and nothing of the agent before is on its screen

#### Scenario: A letter is pressed

- **GIVEN** a tab that is `ended`
- **WHEN** the person presses `a` in its agent terminal
- **THEN** the tab stays `ended`

#### Scenario: Two viewers press Enter

- **GIVEN** a tab that is `ended` and shown in two viewers
- **WHEN** Enter is pressed in both at the same time
- **THEN** one program is started

### Requirement: A tab whose agent cannot start stays

When the agent of a tab that exists cannot be started, the tab stays as it is with its folder and its commands, and shows why in place of the screen. Enter tries again.

| Result | Text |
| --- | --- |
| `folder-missing` | `폴더를 열 수 없어요: <folder>. 폴더를 되돌린 뒤 Enter를 눌러 주세요` |
| `command-missing` | `명령을 찾지 못했어요: <program>. 설치한 뒤 Enter를 눌러 주세요` |
| `no-terminal` | `새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 Enter를 눌러 주세요` |
| `no-memory` | `메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 Enter를 눌러 주세요` |
| `shell-not-started` | `셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인한 뒤 Enter를 눌러 주세요` |
| `start-timed-out` | `10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인한 뒤 Enter를 눌러 주세요` |
| `already-running`, while the tab is not `running` | `이전 에이전트가 아직 끝나지 않아서 시작하지 못했어요. 잠시 뒤에 Enter를 눌러 주세요` |

A tab that is not `running` gets `already-running` when its agent outlived a failed holder and has not ended yet, as the spec `holder` says.

#### Scenario: The folder of a tab is gone

- **GIVEN** a tab that is `off`, with the start command `claude` and the resume command `claude --resume {session}`, and whose folder `~/work` was deleted
- **WHEN** a viewer shows it
- **THEN** the tab stays `off` with the folder `~/work` and the same two commands, no program runs, and it shows `폴더를 열 수 없어요: ~/work. 폴더를 되돌린 뒤 Enter를 눌러 주세요`

#### Scenario: The command of a tab is gone

- **GIVEN** a tab that is `ended` and whose program `claude` was removed
- **WHEN** the person presses Enter
- **THEN** the tab stays `ended`, and shows `명령을 찾지 못했어요: claude. 설치한 뒤 Enter를 눌러 주세요`

#### Scenario: The start fails for a reason outside the tab

- **GIVEN** a tab that is `off`
- **WHEN** a viewer shows it, and its start ends with `no-terminal`, `no-memory`, `shell-not-started` or `start-timed-out`
- **THEN** the tab stays `off`, no program runs, and it shows the text for that result

#### Scenario: The agent of before has not ended

- **GIVEN** a tab that is `off`, and whose agent outlived a failed holder and waits for a file system that does not answer
- **WHEN** a viewer shows the tab, the agent of before ends 1 minute later, and the person then presses Enter
- **THEN** until the Enter the tab is `off` and shows the text for `already-running`, and after it the tab is `running`

#### Scenario: The folder is back

- **GIVEN** a tab that shows that its folder cannot be opened
- **WHEN** the folder exists again and the person presses Enter
- **THEN** the tab is `running`

### Requirement: The drawer shell starts in the folder of the tab when the drawer is first opened

Opening the drawer of a tab without a drawer shell starts one in the folder of the tab, also when the agent works in another folder. No shell is started for a drawer that was not opened. Which shell runs is in the spec `holder`.

#### Scenario: The drawer is opened for the first time

- **GIVEN** a tab with the folder `~/work` and no drawer shell
- **WHEN** the person presses `cmd+j`
- **THEN** a shell starts in `~/work` and is shown below the agent terminal

#### Scenario: The agent moved to another folder

- **GIVEN** a tab with the folder `~/work` whose agent changed its own folder to `~/other`
- **WHEN** the drawer is opened for the first time
- **THEN** the shell starts in `~/work`

#### Scenario: The drawer is not opened

- **GIVEN** a tab whose drawer was never opened
- **WHEN** its agent ends and is started again, and the app ends and is started again
- **THEN** the tab has no drawer shell

### Requirement: A drawer whose shell cannot start stays closed

When the shell of a drawer cannot be started, the drawer stays closed, no shell runs, the result names the reason, and the window of the asking viewer shows the text for it.

| Result | Text |
| --- | --- |
| `folder-missing` | `서랍을 열지 못했어요. 폴더를 열 수 없어요: <folder>` |
| `no-terminal` | `새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 다시 시도해 주세요` |
| `no-memory` | `메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 다시 시도해 주세요` |
| `shell-not-started` | `셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인해 주세요` |
| `start-timed-out` | `10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인해 주세요` |

#### Scenario: The folder is gone

- **GIVEN** a tab without a drawer shell whose folder `~/work` was deleted
- **WHEN** the person opens the drawer
- **THEN** the drawer stays closed, no shell runs, the result is `folder-missing`, and the window shows `서랍을 열지 못했어요. 폴더를 열 수 없어요: ~/work`

#### Scenario: The start fails for a reason outside the tab

- **WHEN** the person opens a drawer for the first time, and the start of its shell ends with `no-terminal`, `no-memory`, `shell-not-started` or `start-timed-out`
- **THEN** the drawer stays closed, no shell runs, and the window shows the text for that result

### Requirement: The drawer shell lives on while the drawer is closed

Closing the drawer hides it and ends nothing. Opening it again shows the same shell with what it wrote meanwhile.

#### Scenario: A command writes while the drawer is closed

- **GIVEN** a drawer shell that runs a command that prints a line each second
- **WHEN** the drawer is closed for 3 seconds and opened again
- **THEN** the command still runs, and the lines of those 3 seconds are there

### Requirement: The keyboard follows the drawer

When the drawer has opened, the keyboard is in it, and when it has closed, the keyboard is in the agent terminal. Each key press goes to one terminal. Where a key goes that is pressed before the drawer has opened or closed is in the spec `window`.

#### Scenario: The drawer opens

- **GIVEN** the keyboard in the agent terminal
- **WHEN** the person presses `cmd+j`, and presses `l` after the drawer has opened
- **THEN** the drawer shell receives `l`, and the agent terminal receives nothing

#### Scenario: The drawer closes

- **GIVEN** the keyboard in the drawer
- **WHEN** the person presses `cmd+j`, and presses `l` after the drawer has closed
- **THEN** the agent terminal receives `l`, and the drawer shell receives nothing

### Requirement: The keyboard moves between the agent and an open drawer

While the drawer is open, `cmd+shift+j` or a click moves the keyboard to the other terminal of the tab, and both stay shown.

#### Scenario: The key is pressed

- **GIVEN** an open drawer with the keyboard in it
- **WHEN** the person presses `cmd+shift+j` twice
- **THEN** the keyboard is in the agent terminal after the first press and in the drawer after the second, and the drawer is still open

#### Scenario: The person clicks

- **GIVEN** an open drawer with the keyboard in the agent terminal
- **WHEN** the person clicks in the drawer, and then in the agent terminal
- **THEN** the keyboard is in the drawer after the first click and in the agent terminal after the second, and the drawer is still open

#### Scenario: The drawer is closed

- **GIVEN** a closed drawer
- **WHEN** the person presses `cmd+shift+j`
- **THEN** the drawer stays closed, and the keyboard stays in the agent terminal

### Requirement: A tab returns the keyboard to the terminal that had it

A viewer that shows a tab again puts the keyboard into the terminal of that tab that had it last in this viewer, and into the agent terminal when none had it or the drawer that had it is closed.

#### Scenario: The drawer had the keyboard

- **GIVEN** a tab whose open drawer has the keyboard
- **WHEN** the person shows another tab and then this one
- **THEN** the keyboard is in the drawer

#### Scenario: No terminal of the tab had the keyboard in this viewer

- **GIVEN** a tab with an open drawer that a viewer has not shown yet
- **WHEN** the viewer shows the tab
- **THEN** the keyboard is in the agent terminal

#### Scenario: The drawer was closed meanwhile

- **GIVEN** a viewer in which the drawer of a tab had the keyboard, and that shows another tab now
- **WHEN** another viewer closes that drawer, and the first viewer shows the tab again
- **THEN** the keyboard is in the agent terminal

### Requirement: The drawer is open or closed for every viewer

Whether the drawer of a tab is open is one value of the tab, the same in every viewer. A request to open an open drawer, or to close a closed one, is accepted and changes nothing.

#### Scenario: One of two viewers opens the drawer

- **GIVEN** two viewers that show the same tab
- **WHEN** one of them opens the drawer
- **THEN** both show it open, and the keyboard of the other viewer stays where it was

#### Scenario: One of two viewers closes the drawer

- **GIVEN** two viewers that show the same tab with an open drawer, each with the keyboard in the drawer
- **WHEN** one of them closes the drawer
- **THEN** both show it closed, with the keyboard in the agent terminal

#### Scenario: The drawer is already as a viewer asks for it

- **GIVEN** a tab with an open drawer, and a second tab with a closed one
- **WHEN** a viewer asks to open the drawer of the first and to close that of the second
- **THEN** the result of both is `accepted`, the drawer of the first is open with the same shell, that of the second is closed, and no program is started or ended

### Requirement: The drawer closes when its shell ends

When the drawer shell ends, the drawer closes and the tab has no drawer shell. The next opening starts a new one.

#### Scenario: The person leaves the shell

- **GIVEN** an open drawer whose shell started more than 2 seconds ago
- **WHEN** the person types `exit`
- **THEN** the drawer closes, and the keyboard is in the agent terminal

#### Scenario: The shell ends while the drawer is closed

- **GIVEN** a closed drawer whose shell was ended by a signal
- **WHEN** the person opens the drawer
- **THEN** a new shell starts in the folder of the tab

### Requirement: The drawer stays open when its shell fails at the start

When the drawer shell ends within 2 seconds of its start with an exit status other than 0 or by a signal, the drawer stays open with the last output of the shell and shows `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요` in a box over it. The box stands at the end of the drawer, with 8 points between its lower edge and that end. It is as wide as the drawer and 608 points at most, and as high as its two lines of text with a blank of 12 points above and below them. In a drawer that is too low for that, the two blanks are smaller, down to none, so that the box stays in the drawer. What it does not cover stays in view, as the ends of the rows beside it do in a drawer wider than the box, and the 8 points under it. Enter starts a new shell, every other key that is no key of hanji does nothing there, and closing the drawer drops the output.

#### Scenario: A startup file of the shell is broken

- **GIVEN** a shell whose startup file prints `bad option`, and then exits with 1 or ends the shell by a signal
- **WHEN** the person opens the drawer
- **THEN** the drawer stays open and shows `bad option` and `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요`

#### Scenario: The output of the shell fills the drawer

- **GIVEN** a drawer of 20 rows that is 1,000 points wide, and a shell whose startup file fills them with `row 1` to `row 20` and then exits with 1
- **WHEN** the person opens the drawer
- **THEN** `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요` stands in a box that is 608 points wide, as high as its two lines of text with a blank of 12 points above and below them, and whose lower edge is 8 points above the end of the drawer, and `row 1` to `row 20` are in view, those beside the box at its left

#### Scenario: The output of the shell fills a narrow drawer

- **GIVEN** a drawer that is 500 points wide and that 20 rows of 16 points fill, and the same shell
- **WHEN** the person opens the drawer
- **THEN** the box with the text is 500 points wide and covers `row 17` to `row 19`, the lower part of `row 16` and the upper half of `row 20`, and `row 1` to `row 15` and the lower half of `row 20` are in view

#### Scenario: The drawer is lower than the box with its blanks

- **GIVEN** a drawer of 5 rows of 12 points under the agent terminal, and the same shell
- **WHEN** the person opens the drawer
- **THEN** the box is lower than in a high drawer and holds both lines of its text, its lower edge is 8 points above the end of the drawer, and no part of it is over the agent terminal

#### Scenario: The shell fails later

- **GIVEN** an open drawer whose shell started more than 2 seconds ago
- **WHEN** the shell ends with the exit status 1
- **THEN** the drawer closes

#### Scenario: Enter is pressed

- **GIVEN** a drawer that shows that its shell ended at the start
- **WHEN** the person presses Enter in it
- **THEN** a new shell starts in the folder of the tab

#### Scenario: A letter is pressed

- **GIVEN** a drawer that shows `bad option` of a shell that ended at the start
- **WHEN** the person presses `a` in it
- **THEN** no shell starts, and the drawer still shows `bad option` and `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요`

#### Scenario: The drawer is closed after the failure

- **GIVEN** a drawer that shows `bad option` of a shell that ended at the start
- **WHEN** the person closes the drawer, repairs the startup file and opens the drawer again
- **THEN** a new shell runs in the drawer, and `bad option` is not shown

### Requirement: The open drawer takes 40 percent of the rows

An open drawer has 40 percent of the rows of the tab, rounded down, and at least 5. The agent terminal has the others, above it, so that its last row stays in view. In a tab of fewer than 10 rows the drawer has half of them, rounded down.

#### Scenario: A tab of 50 rows

- **GIVEN** an agent that shows a question in its last row
- **WHEN** the drawer opens in a tab of 50 rows
- **THEN** the drawer has the lower 20 rows and the agent terminal the 30 above it, and the question is in view

#### Scenario: A tab of 54 rows

- **WHEN** the drawer opens in a tab of 54 rows
- **THEN** the drawer has 21 rows and the agent terminal 33

#### Scenario: A tab of 12 rows

- **WHEN** the drawer opens in a tab of 12 rows
- **THEN** the drawer has 5 rows and the agent terminal 7

#### Scenario: A tab of 9 rows

- **WHEN** the drawer opens in a tab of 9 rows
- **THEN** the drawer has 4 rows and the agent terminal 5

#### Scenario: The drawer closes

- **GIVEN** an open drawer in a tab of 50 rows
- **WHEN** it closes
- **THEN** the agent terminal has 50 rows

### Requirement: The agent list has one row a tab in the order of the tabs

The agent list shows one row for each tab with its name, in the order of the tabs. A change of a status moves no row.

#### Scenario: An agent begins to wait

- **GIVEN** the tabs A, B and C
- **WHEN** the status of C becomes `blocked`
- **THEN** the rows are A, B and C in this order

#### Scenario: A tab is moved

- **GIVEN** the tabs A, B and C
- **WHEN** C is moved to the first place
- **THEN** the rows are C, A and B in this order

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

### Requirement: The status of a tab is what its agent reported

The status of a tab is taken from the status records that the engine of its agent terminal keeps. A record that is `blocked` decides first: the main record if it is `blocked`, or else the `blocked` record that was reported last. Without one, the main record decides, and without a main record the tab has no status. The kind and the message of the tab are those of the record that decides. The text on the screen decides nothing.

#### Scenario: A helper of the agent waits

- **GIVEN** an agent whose main record is `working` with the message `테스트 실행`
- **WHEN** a record with an `id` reports `blocked` with the kind `permission` and the message `파일 삭제`
- **THEN** the status of the tab is `blocked` with the kind `permission`, and its message is `파일 삭제`

#### Scenario: Two helpers of the agent wait

- **GIVEN** an agent whose main record is `working`, and a record `a` that is `blocked` with the kind `question`
- **WHEN** a record `b` reports `blocked` with the kind `auth`
- **THEN** the status of the tab is `blocked` with the kind `auth`

#### Scenario: The agent and a helper wait

- **GIVEN** an agent whose main record is `blocked` with the kind `question`
- **WHEN** a record with an `id` reports `blocked` with the kind `permission`
- **THEN** the status of the tab is `blocked` with the kind `question`

#### Scenario: A helper alone reports

- **GIVEN** an agent without a main record
- **WHEN** a record with an `id` reports `working`
- **THEN** the tab has no status

#### Scenario: A helper of the agent fails

- **GIVEN** an agent whose main record is `working`
- **WHEN** a record with an `id` reports `error`
- **THEN** the status of the tab is `working`

#### Scenario: A program in the drawer reports

- **GIVEN** a tab whose agent has the status `idle`
- **WHEN** a program in its drawer reports `working`
- **THEN** the status of the tab is `idle`

#### Scenario: The screen says something else than the report

- **GIVEN** a tab whose agent has the status `working`
- **WHEN** the agent prints `Do you want to proceed?` and reports nothing
- **THEN** the status of the tab is `working`

### Requirement: A running tab without a status shows no mark

The row of a tab that is `running` and has no status shows no mark, and its accessible name holds no status.

#### Scenario: The agent never reported

- **GIVEN** a running agent that reported nothing
- **WHEN** it shows `Do you want to proceed?` on its screen
- **THEN** its row shows the name of the tab and no mark, and the accessible name of the row is the name of the tab alone

#### Scenario: The agent took its report back

- **GIVEN** an agent with the status `working`
- **WHEN** it reports `clear`
- **THEN** its row shows the name of the tab and no mark

### Requirement: A row tells the status of its tab by a mark

The row of a tab with a status shows the mark of the status. Each mark has the accessible name of the table, and the accessible name of the row ends with that of the mark.

| Status | Asks for the person | Mark | Accessible name |
| --- | --- | --- | --- |
| `blocked`, kind `permission` | yes | `◆` | `허락 필요` |
| `blocked`, kind `question` | yes | `◆` | `답변 필요` |
| `blocked`, kind `auth` | yes | `◆` | `로그인 필요` |
| `blocked` without a kind | yes | `◆` | `확인 필요` |
| `error` | yes | `✕` | `오류` |
| `done`, not yet seen | yes | `✓` | `완료` |
| `working` | no | a sign that turns | `작업 중` |
| `idle`, and `done` that was seen | no | `○` | `쉬는 중` |

#### Scenario: The agent waits for a permission

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `permission`
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `허락 필요`

#### Scenario: The name of the mark ends the name of the row

- **WHEN** the status of a tab named `결제` with the place text `refund-twice` is `blocked` with the kind `permission`, and then `error`
- **THEN** the accessible name of its row ends with `허락 필요`, and then with `오류`, each after `refund-twice`

#### Scenario: The agent waits for an answer

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `question`
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `답변 필요`

#### Scenario: The agent waits for a sign-in

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `auth`
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `로그인 필요`

#### Scenario: The agent waits and gives no kind

- **WHEN** the status of a tab named `결제` is `blocked` without a kind
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `확인 필요`

#### Scenario: The agent failed

- **WHEN** the status of a tab named `결제` is `error`
- **THEN** its row shows `✕`, and the accessible name of the row holds `결제` and `오류`

#### Scenario: The agent finished

- **WHEN** the status of a tab named `결제` that nobody looks at becomes `done`
- **THEN** its row shows `✓`, and the accessible name of the row holds `결제` and `완료`

#### Scenario: The agent works

- **WHEN** the status of a tab is `working`
- **THEN** its row shows a sign that turns and no words of the status, and the accessible name of the mark is `작업 중`

#### Scenario: The agent rests

- **WHEN** the status of a tab is `idle`, or a `done` that was seen
- **THEN** its row shows `○` and no words of the status, and the accessible name of the mark is `쉬는 중`

#### Scenario: The marks that ask for the person are read

- **WHEN** the accessible names of the marks are read for `blocked` with the kinds `permission`, `question` and `auth` and without a kind, for `error`, and for a `done` that was not seen
- **THEN** they are `허락 필요`, `답변 필요`, `로그인 필요`, `확인 필요`, `오류` and `완료`

### Requirement: The marks of the statuses differ in shape

The marks that the rows of the agent list show for the statuses and for a tab whose agent does not run differ in shape and not in color alone. `blocked` has one mark for all its kinds, which the accessible name of the row tells apart.

#### Scenario: The list is seen without color

- **GIVEN** seven tabs, five with the statuses `blocked`, `error`, `done` that was not seen, `working` and `idle`, one that is `off`, and one that is `ended`
- **WHEN** the agent list is shown in a picture without color
- **THEN** no two of the seven marks have the same shape

#### Scenario: Agents wait for different things

- **GIVEN** four tabs that are `blocked`, with the kinds `permission`, `question` and `auth` and without a kind
- **WHEN** the agent list is shown
- **THEN** the four rows have the same mark, and the accessible name of each holds the words of its kind

### Requirement: A change of status moves nothing in the list

The room of the mark is kept in a row in every status, and in a row without a mark, so that no name, no line under a name and no row moves when a status changes.

#### Scenario: Each status in turn

- **WHEN** a tab goes through `idle`, `working`, `blocked`, `error`, `done` and no status
- **THEN** the boxes of all names, of all lines under the names and of all rows have the same place and size after each change

### Requirement: Looking at a tab marks its done as seen

A tab is looked at when a viewer whose window is in front has shown it for 1 second without a break. No window is in front while the screen is locked or sleeps, or while another person is signed in. A `done` of a tab that is looked at is seen, for every viewer. One that was seen through a viewer on another device alone is not seen any more when the channel of that viewer is found cut and the `done` came after the last frame of its device, as the spec `holder` says. A `blocked` and an `error` of a running agent stay until the agent reports something else.

#### Scenario: The person shows the tab

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** the person shows it in a window in front for 1 second
- **THEN** its row shows the mark of `idle` in every viewer

#### Scenario: The person passes the tab

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** the person shows it for less than 1 second on the way to another tab
- **THEN** its row still shows the mark of `done`

#### Scenario: The person passes the tab twice

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** the person shows it for 0.6 seconds, then another tab, and then it again for 0.6 seconds
- **THEN** its row still shows the mark of `done`

#### Scenario: The window is behind another

- **GIVEN** a viewer that shows the tab in a window that is not in front
- **WHEN** the agent reports `done` and 10 seconds pass
- **THEN** its row still shows the mark of `done`

#### Scenario: The person is away from the screen

- **GIVEN** a viewer that shows the tab in a window in front
- **WHEN** the screen is locked, goes to sleep, or another person signs in, and then the agent reports `done` and 10 seconds pass
- **THEN** its row still shows the mark of `done`

#### Scenario: The person already looks

- **GIVEN** a tab that has been looked at for a minute
- **WHEN** its agent reports `done`
- **THEN** its row shows the mark of `idle`

#### Scenario: The device that shows the tab lost its net

- **GIVEN** a tab that a viewer on another device alone has looked at for a minute, and a viewer on this computer that shows another tab
- **WHEN** the device loses its net, the agent of the tab reports `done` 10 seconds later, and the holder finds the channel cut
- **THEN** from then on the row of the tab shows the mark of `done` in the viewer on this computer

#### Scenario: The done came before the last frame of the device

- **GIVEN** a tab that a viewer on another device alone has looked at for a minute, and a viewer on this computer that shows another tab
- **WHEN** the agent of the tab reports `done`, the device sends a frame after that and then loses its net, and the holder finds the channel cut
- **THEN** the row of the tab shows the mark of `idle` in the viewer on this computer

#### Scenario: A viewer on this computer looked too

- **GIVEN** a tab that a viewer on another device and a viewer on this computer, in a window in front, have both looked at for a minute
- **WHEN** the device loses its net, the agent of the tab reports `done` 10 seconds later, and the holder finds the channel cut
- **THEN** the row of the tab shows the mark of `idle`

#### Scenario: The person looks at a waiting agent

- **GIVEN** a tab whose status is `blocked` or `error`
- **WHEN** the person looks at it for 10 seconds
- **THEN** its row shows the same mark as before, with the same accessible name

#### Scenario: A waiting agent goes on

- **GIVEN** a tab whose status is `blocked` or `error`
- **WHEN** its agent reports `working`
- **THEN** its row shows the mark of `working`

### Requirement: A repeated done is not new

A `done` that follows a `done` of the same agent terminal without another state between them stays seen when the first was seen.

#### Scenario: The agent sends a summary after its done

- **GIVEN** a tab whose `done` was seen
- **WHEN** its agent reports `done` again with another message
- **THEN** its row shows the mark of `idle`

#### Scenario: The agent worked meanwhile

- **GIVEN** a tab that nobody looks at and whose `done` was seen
- **WHEN** its agent reports `working` and then `done`
- **THEN** its row shows the mark of `done`

### Requirement: A row says when no agent runs

The row of a tab that is `off` shows the mark `□` with the accessible name `꺼짐`, and the row of a tab that is `ended` the mark `■` with the accessible name `끝남`, each without words. The mark of a `done` or of an `error` that the agent reported before it ended shows in place of `■` until the tab was looked at.

#### Scenario: The tab came back after a restart

- **WHEN** a tab named `결제` is `off`
- **THEN** its row shows `□` and no words of its state, and the accessible name of the row holds `결제` and `꺼짐`

#### Scenario: The agent ended

- **GIVEN** a tab named `결제` whose agent has the status `idle`
- **WHEN** the agent ends
- **THEN** its row shows `■` and no words of its state, and the accessible name of the row holds `결제` and `끝남`

#### Scenario: The agent ended while it worked or waited

- **GIVEN** a tab whose agent has the status `working`, or `blocked` with the kind `permission`
- **WHEN** the agent ends
- **THEN** its row shows `■`, and neither the turning sign nor `◆`

#### Scenario: The agent finished or failed, and ended

- **GIVEN** a tab that nobody looks at
- **WHEN** its agent reports `done` or `error` and ends
- **THEN** its row shows the mark of `done` or of `error`, and `■` after the person looked at the tab

### Requirement: A click on a row shows its tab

A click on a row shows the tab of that row in the viewer that was clicked, with the keyboard in the tab. Every other viewer goes on showing the tab it showed.

#### Scenario: A row is clicked

- **GIVEN** a viewer that shows the first tab
- **WHEN** the person clicks the third row and types `y`
- **THEN** the viewer shows the third tab, and its terminal receives `y`

#### Scenario: Another viewer shows the same tab

- **GIVEN** two viewers that show the first tab
- **WHEN** the person clicks the third row in one of them
- **THEN** that viewer shows the third tab, and the other still shows the first

### Requirement: A person renames a tab in its row

A double click on a row, or `cmd+shift+r` for the shown tab, makes the name in the row editable with the present name selected. Enter keeps the new name, and Escape or a click elsewhere leaves the old one. Enter on a name that was not changed changes nothing. The field takes no character beyond the limit of a name. Meanwhile no key reaches a terminal or runs a command. When the tab closes meanwhile, the field goes and the typed name is dropped.

#### Scenario: The person gives a name

- **WHEN** the person double-clicks a row, types `결제` and presses Enter
- **THEN** the name of the tab is `결제` in every viewer, and the keyboard is back in the tab

#### Scenario: The key to rename is pressed

- **GIVEN** a viewer that shows the second of three tabs, named `로그인`
- **WHEN** the person presses `cmd+shift+r`
- **THEN** the name in the second row is editable, and `로그인` is selected in it

#### Scenario: The person changes their mind

- **GIVEN** a tab named `로그인` whose name is being edited
- **WHEN** the person types `결제` and presses Escape or clicks elsewhere
- **THEN** the name is `로그인`, and no terminal received a key

#### Scenario: The field is full

- **GIVEN** a field that holds a name of 80 characters, or one of fewer characters that takes 1,024 bytes, with nothing selected
- **WHEN** the person types `a`
- **THEN** the field holds the same name as before

#### Scenario: The name was not changed

- **GIVEN** a tab without a given name that is named `Fix the login` after the title of its agent
- **WHEN** the person double-clicks its row and presses Enter, and the agent then sets the title `Write the tests`
- **THEN** the name of the tab is `Write the tests`

#### Scenario: A key of hanji is pressed

- **GIVEN** a tab whose agent is `idle` and whose name is being edited
- **WHEN** the person presses `cmd+w`
- **THEN** the tab stays, and its name is still being edited

#### Scenario: The tab closes meanwhile

- **GIVEN** a tab whose name is being edited in one viewer
- **WHEN** another viewer closes the tab
- **THEN** the field is gone, and no other tab gets the typed name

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
| `cmd+shift+p`, on Windows `cmd+p` | Open or close the command palette of the spec `command-palette` |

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

### Requirement: The keys for the tab before and after go around

`cmd+shift+]` on the last tab shows the first, and `cmd+shift+[` on the first shows the last.

#### Scenario: After the last

- **GIVEN** three tabs, and a viewer that shows the third
- **WHEN** the person presses `cmd+shift+]`
- **THEN** the viewer shows the first

#### Scenario: Before the first

- **GIVEN** three tabs, and a viewer that shows the first
- **WHEN** the person presses `cmd+shift+[`
- **THEN** the viewer shows the third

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

### Requirement: A request for a tab that is gone changes nothing

A request that names a tab that was closed is refused with the result `no-such-tab`, and no tab changes.

#### Scenario: Two viewers close the same tab

- **GIVEN** the tabs A and B, and two viewers
- **WHEN** both close A at the same time
- **THEN** A is closed, one viewer gets `no-such-tab`, and B stays

#### Scenario: Another request names a tab that is gone

- **GIVEN** the tab B, and a tab A that was closed
- **WHEN** a viewer asks to name A, to move it, to open its drawer or to close its drawer
- **THEN** the result of each is `no-such-tab`, and B is unchanged

### Requirement: The tabs go on while no app runs

Closing the window or ending the app changes no tab. An app that starts again while the holder runs shows the tabs as they are now.

#### Scenario: The window or the app is away for a minute

- **GIVEN** three tabs whose agents work, one of them with an open drawer in which a command runs
- **WHEN** the window is closed or the app ends, and the app is opened again a minute later
- **THEN** the agents and the command ran on, the order, the names and the open drawer are as before, and the statuses are those that the agents reported last

### Requirement: The app shows again the tab it showed last

An app that starts, or whose window is opened again, shows the tab that this app showed last. It shows the first tab when that one is gone, or when this app showed none before.

#### Scenario: The tab exists

- **GIVEN** an app that showed the third tab when it ended
- **WHEN** it starts again
- **THEN** it shows the third tab

#### Scenario: The tab is gone

- **GIVEN** an app that showed a tab that was closed since from another viewer
- **WHEN** it starts again
- **THEN** it shows the first tab

#### Scenario: The window is opened again

- **GIVEN** an app that runs on after its window was closed on the third tab
- **WHEN** the person opens the window again
- **THEN** it shows the third tab

#### Scenario: The app showed no tab before

- **GIVEN** a holder with 11 tabs that are `off`, and an app on another device that never showed a tab
- **WHEN** the app starts and attaches to that holder
- **THEN** it shows the first tab

### Requirement: The tabs come back after the holder ended

When a holder starts after the last one ended, for a restart of the computer or a crash, it has the tabs of the last one with their order, their names, given or taken from a title, their asked texts and place texts, told or given by a prompt, and their folders, commands and reported sessions. It also has the session of the last request of each tab, so that a further prompt of that session changes no asked text. Each of them is `off`, has a closed drawer and no drawer shell, and has no status. When a change of the tabs is saved is in the spec `holder`.

#### Scenario: The computer restarts

- **GIVEN** 11 tabs with given names and reported sessions, whose agents have the status `working`, and three of which have an open drawer
- **WHEN** the computer restarts and the app starts, or the holder is killed and a new one runs
- **THEN** the 11 tabs are there in their order with their given names, folders, commands and sessions
- **AND** each was `off` and without a status when the holder began, no drawer is open, and no drawer shell runs

#### Scenario: A tab without a given name comes back

- **GIVEN** a tab without a given name that was named `Fix the login` after the title of its agent
- **WHEN** the holder starts again
- **THEN** the name of the tab is `Fix the login` until its agent sets a title

#### Scenario: A tab with told texts and texts of a prompt comes back

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported the prompt `테스트를 돌려 줘` in the folder `/work/shop`
- **WHEN** the holder starts again, and a program then tells two empty texts with the secret of the next start of its agent
- **THEN** the texts are `로그인 고치기` and `fix-login` before the telling, and `테스트를 돌려 줘` and `shop` after it

#### Scenario: A session was reported without a prompt before the restart

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`, and then the session `s2` of an older conversation without a prompt
- **WHEN** the holder starts again, the agent continues `s2` and reports it with the prompt `결제를 고쳐 줘`
- **THEN** the asked text of the tab is `결제를 고쳐 줘`

#### Scenario: The session of a prompt goes on after a restart

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** the holder starts again, the agent continues `s1` and reports it with the prompt `테스트도 써 줘`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`

### Requirement: The window tells of tabs that are not saved or could not be read

When the holder tells `not-saved` or `set-aside`, as the spec `holder` says, the window shows the text for it. How long it shows the text is in the spec `window`.

| Result | Text |
| --- | --- |
| `not-saved` | `탭을 저장하지 못하고 있어요. 디스크의 남은 공간을 확인해 주세요` |
| `set-aside` | `저장된 탭을 읽지 못했어요. 파일은 <file>로 남겨 두었어요` |

#### Scenario: The tabs cannot be saved

- **WHEN** the holder tells `not-saved`
- **THEN** the window shows the text for `not-saved`

#### Scenario: The saved tabs cannot be read

- **WHEN** the holder tells `set-aside` with the name of a file
- **THEN** the window shows the text for `set-aside` with that name

### Requirement: The agent of a tab that came back starts when the tab is shown

The agent of a tab that is `off` starts when a viewer first shows the tab, and not before, while the option `:start-agents` of the spec `lisp` is `:when-shown`, its default.

#### Scenario: The app starts after a restart of the computer

- **GIVEN** 11 tabs that are `off`
- **WHEN** the app starts and shows the third
- **THEN** the agent of the third tab starts, and the other ten stay `off`

#### Scenario: Two viewers show the tab

- **GIVEN** a tab that is `off`
- **WHEN** two viewers show it at the same time
- **THEN** one program is started

### Requirement: The configuration can have all agents start at once

When an app whose option `:start-agents` is `:at-once` starts, or attaches to a new holder after the one before ended, the agent of every tab that is `off` starts, whether or not a viewer shows the tab.

#### Scenario: The app starts after a restart of the computer

- **GIVEN** 11 tabs that are `off`, and a configuration that sets `:start-agents` to `:at-once`
- **WHEN** the app starts and shows the third
- **THEN** the agents of all 11 tabs start

#### Scenario: The holder fails while the app runs

- **GIVEN** three tabs whose agents run, and an app whose configuration sets `:start-agents` to `:at-once`
- **WHEN** the holder is killed, and the app attaches to the new one
- **THEN** the agents of all three tabs start

#### Scenario: One of the agents cannot start

- **GIVEN** three tabs that are `off`, of which the folder of the second was deleted, and a configuration that sets `:start-agents` to `:at-once`
- **WHEN** the app starts
- **THEN** the first and the third are `running`, and the second is `off`

### Requirement: The holder learns the session of an agent from the agent

The holder keeps for each tab the session that a program in its agent terminal reported last. A report can say that the conversation of its session holds nothing yet. The tab then has that session for a sent text of the spec `holder`, and none that its agent continues, because an agent keeps no conversation that holds nothing. When a prompt of that session was reported before it, such a report changes nothing. The holder takes a report, also one that comes after the agent ended, only when the report carries the secret that the holder gave to that agent terminal at its last start, and a session is 1 to 128 letters and digits of ASCII, `-` and `_` that do not begin with `-`. Any other report is refused with the result `session-refused` and changes nothing.

#### Scenario: The agent begins another session

- **GIVEN** a tab whose agent reported the session `s1`
- **WHEN** the person opens another conversation and the agent reports `s2`
- **THEN** the session of the tab is `s2`

#### Scenario: The agent begins a conversation that holds nothing yet

- **GIVEN** a tab whose agent reported the session `s1`, with the start command `claude` and the resume command `claude --resume {session}`
- **WHEN** the agent reports the session `s2`, whose conversation holds nothing yet, and the computer restarts
- **THEN** `claude` runs when a viewer shows the tab

#### Scenario: The conversation gets its first prompt

- **GIVEN** a tab whose agent reported the session `s2`, whose conversation holds nothing yet
- **WHEN** the agent reports `s2` with the prompt `로그인을 고쳐 줘`
- **THEN** the session of the tab is `s2`, and it is continued after a restart of the computer

#### Scenario: The start of a conversation is reported after its first prompt

- **GIVEN** a tab whose agent reported the session `s2` with the prompt `로그인을 고쳐 줘`
- **WHEN** a hook that took longer reports that the conversation of `s2` holds nothing yet
- **THEN** the session of the tab stays `s2`, and it is continued after a restart of the computer

#### Scenario: The start of a conversation is reported with the secret of no agent

- **GIVEN** a tab with the session `s1`
- **WHEN** a report with a secret that no agent terminal has says that the conversation of `s2` holds nothing yet
- **THEN** the result is `session-refused`, and the session of the tab stays `s1`

#### Scenario: The start of a conversation is reported after the agent ended

- **GIVEN** a tab with the session `s1` and the start command `claude`, whose agent was ended by a signal
- **WHEN** a process that the agent left behind reports that the conversation of `s2` holds nothing yet, and the person presses Enter
- **THEN** `claude` runs

#### Scenario: The secret is that of another terminal

- **GIVEN** a tab with the session `s1`, and a second tab
- **WHEN** a report carries the secret of the agent terminal of the second tab and the session `s2`
- **THEN** the session of the first tab stays `s1`, and that of the second is `s2`

#### Scenario: The secret is that of an earlier start

- **GIVEN** a tab whose agent ended, was started again with Enter and reported the session `s2`
- **WHEN** a process that the agent before left behind reports `s1` with the secret of its own start
- **THEN** the result is `session-refused`, and the session stays `s2`

#### Scenario: The report comes after the agent ended

- **GIVEN** a tab with the session `s1` whose agent was ended by a signal and was not started again
- **WHEN** a process that the agent left behind reports `s2` with the secret of that agent's start
- **THEN** the session of the tab is `s2`

#### Scenario: The session has another form

- **WHEN** a report with the right secret gives a session that is empty, has 129 letters, holds a space, is `세션`, or begins with `-` as `--dangerously-skip-permissions` does
- **THEN** the result is `session-refused`, and the session of the tab is unchanged

#### Scenario: The session has 128 characters

- **WHEN** a report with the right secret gives the session `aZ0-_` with 123 times `b` after it
- **THEN** the result is `accepted`, and the session of the tab is that one

### Requirement: The commands for Claude Code report its session

`claude-command` and `claude-resume-command` make Claude Code report its session at its start, after each change of it and with each prompt. A conversation that Claude Code has just begun, at its start or for `/clear`, is reported as one that holds nothing yet. No settings file of Claude Code is changed for this.

#### Scenario: Claude Code starts

- **WHEN** a tab opens with `claude-command` as its start command and the person gives a prompt, or the agent of a tab is started again with `claude-resume-command`
- **THEN** the holder has the session of that conversation for the tab

#### Scenario: The computer restarts before the first prompt

- **GIVEN** a tab that was opened with `claude-command`, in which the person gave no prompt
- **WHEN** the computer restarts and a viewer shows the tab
- **THEN** `claude-command` runs, and Claude Code stands ready for a prompt

#### Scenario: The computer restarts before the first prompt after a new start

- **GIVEN** a tab that runs Claude Code, in which the person gave a prompt, left Claude Code and pressed Enter, and gave no prompt since
- **WHEN** the computer restarts and a viewer shows the tab
- **THEN** `claude-command` runs, and Claude Code stands ready for a prompt

#### Scenario: The person clears the conversation

- **GIVEN** a tab that runs Claude Code from `claude-command` or `claude-resume-command`
- **WHEN** the person enters `/clear`, and then a prompt
- **THEN** a restart of the computer after `/clear` begins with `claude-command`, and one after the prompt continues the new conversation

#### Scenario: The person opens an older conversation

- **GIVEN** a tab that runs Claude Code from `claude-command` or `claude-resume-command`
- **WHEN** the person enters `/resume` and chooses an older conversation
- **THEN** the session of the tab is that of the older conversation

#### Scenario: The settings of Claude Code are read

- **WHEN** hanji was installed, started and used to open a tab
- **THEN** the settings files of Claude Code have the bytes that they had before

### Requirement: An agent continues its session

When the agent of a tab that exists is started and the tab has a session and a resume command, the resume command runs, with the session in place of each `{session}` in its arguments. Otherwise the start command runs.

#### Scenario: The tab has a session

- **GIVEN** a tab that is `off` with the session `s1` and the resume command `claude --resume {session}`
- **WHEN** a viewer shows it
- **THEN** `claude --resume s1` runs in the folder of the tab

#### Scenario: The resume command names the session twice

- **GIVEN** a tab that is `off` with the session `s1` and the resume command `agent --log={session}.log --resume {session}`
- **WHEN** a viewer shows it
- **THEN** `agent --log=s1.log --resume s1` runs

#### Scenario: The tab has no session

- **GIVEN** a tab that is `off`, with the start command `claude` and no session
- **WHEN** a viewer shows it
- **THEN** `claude` runs in the folder of the tab

#### Scenario: The configuration set no resume command

- **GIVEN** a tab that is `off` with the session `s1`, the start command `claude` and no resume command
- **WHEN** a viewer shows it
- **THEN** `claude` runs in the folder of the tab

### Requirement: A session is used for one start

A resume command that runs takes the session from the tab, and the tab has one again when the agent reports it. A session that cannot be continued is therefore tried once. A start that fails leaves the session with the tab.

#### Scenario: The session no longer exists

- **GIVEN** a tab that is `off` with a session that Claude Code deleted
- **WHEN** a viewer shows it, and `claude` prints `No conversation found with session ID` and ends with 1
- **THEN** the tab is `ended` with that output in view, and Enter runs the start command

#### Scenario: The start fails

- **GIVEN** a tab that is `off` with the session `s1` and the resume command `claude --resume {session}`, whose start failed with `start-timed-out`
- **WHEN** the person presses Enter, and the program can be started
- **THEN** `claude --resume s1` runs

#### Scenario: The session was continued

- **GIVEN** a tab whose agent was started with the session `s1` and reported `s1` again
- **WHEN** the computer restarts and a viewer shows the tab
- **THEN** the resume command runs with `s1`

### Requirement: An agent that the person ended is not continued

When an agent ends with the exit status 0, its tab loses the session, and a report that comes after that end gives it none. When it ends with another status or by a signal, the tab keeps it. An agent that ended at most 5 seconds before the holder was told to end counts as running, and its tab keeps the session.

#### Scenario: The person leaves the agent

- **GIVEN** a tab with the session `s1`
- **WHEN** the agent ends with 0 and the person presses Enter
- **THEN** the start command runs

#### Scenario: A report comes after the person left the agent

- **GIVEN** a tab with the session `s1`
- **WHEN** the agent ends with 0, a report of that agent names `s1` after the end, and the person presses Enter
- **THEN** the report is answered `accepted`, and the start command runs

#### Scenario: The agent is killed or fails

- **GIVEN** a tab with the session `s1`
- **WHEN** a signal ends the agent, or it ends with 1, and the person presses Enter
- **THEN** the resume command runs with `s1`

#### Scenario: The computer shuts down

- **GIVEN** a tab with the session `s1`
- **WHEN** the computer shuts down, the agent ends with 0 and the holder is told to end 2 seconds later
- **THEN** the tab has the session `s1` after the start of the computer

#### Scenario: The person left the agent before the computer shuts down

- **GIVEN** a tab with the session `s1`
- **WHEN** the agent ends with 0, and the holder is told to end 6 seconds later
- **THEN** the tab has no session after the start of the computer

### Requirement: A session belongs to one tab

A session that a tab reports is taken from every other tab that has it, so that no two tabs continue the same conversation.

#### Scenario: The person opens the conversation of another tab

- **GIVEN** the tab A with the session `s1` and the tab B with `s2`
- **WHEN** the agent of B reports `s1`, and the computer restarts
- **THEN** B continues `s1`, and A runs the start command

### Requirement: The product speaks Korean

Every text that hanji itself shows is in Korean, whatever language the system is set to. The names of tabs, the place texts, the folders, the programs and the output of a program are shown as they are.

#### Scenario: The system is set to English

- **GIVEN** a computer whose language is English
- **WHEN** an agent waits for a permission
- **THEN** the accessible name of its row holds `허락 필요`

#### Scenario: A message, a button and a menu on an English system

- **GIVEN** a computer whose language is English
- **WHEN** the person closes the last tab and opens the menus of the app
- **THEN** the window shows `열린 탭이 없어요` and the button `새 탭`, and each item that hanji puts into the menus is in Korean, such as `기본 설정 사용`

#### Scenario: A program writes in English

- **WHEN** an agent without an asked text sets the title `Fix the login` and prints `Do you want to proceed?`
- **THEN** the name of its tab is `Fix the login`, and its terminal shows `Do you want to proceed?`

#### Scenario: A text names a folder or a program

- **WHEN** a tab cannot be opened because the folder `~/Work Files` or the program `my-agent` does not exist
- **THEN** the text that the window shows holds `~/Work Files` or `my-agent` as it is

#### Scenario: A person asks in English

- **WHEN** an agent reports the prompt `Fix the login` in a folder named `fix-login`
- **THEN** the row of its tab shows `Fix the login` and `fix-login`

### Requirement: A program tells the texts of its tab

A tab has an asked text, which says what the person asked of its agent, and a place text, which says where the work is done, such as the name of a worktree. Each of the two may be empty. In a new tab the asked text is empty, and the place text is the one that its folder gives. A program tells one of them or both for the tab whose agent terminal has the secret that the program gives. A text that it names takes the place of the one that was told before, an empty one takes that away, so that the text stands that the prompts or the folder of the tab give, and a text that it does not name stays as it is. The secret is the one that the holder gave to the agent terminal at its last start. The holder takes such a telling also after the agent ended. One with any other secret is refused with the result `tell-refused` and changes nothing.

#### Scenario: A tab is opened

- **WHEN** a tab is opened in the folder `~/work/shop`
- **THEN** its asked text is empty, and its place text is `shop`

#### Scenario: A told asked text is taken away

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an empty asked text and names no place text
- **THEN** the asked text is empty, and the place text is `fix-login`

#### Scenario: Both texts are told

- **GIVEN** a tab without a given name
- **WHEN** a program tells the asked text `로그인 고치기` and the place text `fix-login` with the secret of its agent terminal
- **THEN** the name of the tab is `로그인 고치기` and its place text `fix-login`, in every viewer

#### Scenario: One text is told

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** a program tells the place text `fix-login-again` alone, and then the asked text `결제 고치기` alone
- **THEN** the texts are `로그인 고치기` and `fix-login-again` after the first, and `결제 고치기` and `fix-login-again` after the second

#### Scenario: A told text is taken away

- **GIVEN** a tab in the folder `~/work/shop` with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an empty place text and names no asked text
- **THEN** the place text is `shop`, and the asked text is `로그인 고치기`

#### Scenario: The secret is that of another terminal

- **GIVEN** two tabs without texts
- **WHEN** a program tells the asked text `로그인 고치기` with the secret of the agent terminal of the second tab
- **THEN** the second tab has that asked text, and the first has none

#### Scenario: The secret is wrong or that of an earlier start

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent ended and was started again with Enter
- **WHEN** a program tells other texts with a secret that no agent terminal has, and another one tells them with the secret of the start before
- **THEN** each gets `tell-refused`, and the texts of the tab are as before

#### Scenario: A telling comes after the agent ended

- **GIVEN** a tab whose agent ended and was not started again
- **WHEN** a process that the agent left behind tells the place text `fix-login` with the secret of that agent's start
- **THEN** the place text of the tab is `fix-login`

#### Scenario: The agent of a tab with told texts is started again

- **GIVEN** a tab that is `ended`, with the told texts `로그인 고치기` and `fix-login`
- **WHEN** the person presses Enter
- **THEN** the tab has the same two texts

### Requirement: A request of a prompt gives the asked text

The report of a session can hold a prompt and the folder in which the agent works. A prompt is a command when the text that is kept of it begins with `/` and its first word holds no other `/`, and a request when that text is not empty and is no command. A request becomes the asked text that the prompts of the tab give when the last request that was reported for the tab had another session, or when there was none. No other prompt changes that text, and neither does a report that is refused, the end of the agent or a new start of it.

#### Scenario: A prompt begins with the path of a file

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `/work/shot.png 이 화면을 고쳐 줘`
- **THEN** the asked text is `/work/shot.png 이 화면을 고쳐 줘`

#### Scenario: A command carries words

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `/fix 로그인`, and then `s1` with the prompt `테스트도 써 줘`
- **THEN** the asked text is empty after the first report and `테스트도 써 줘` after the second

#### Scenario: A command stands after an empty line

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with a prompt of a line break and then `/model`
- **THEN** the asked text is empty

#### Scenario: The agent of a tab with a request is started again

- **GIVEN** a tab that is `ended`, whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘` in the folder `/work/fix-login`
- **WHEN** the person presses Enter
- **THEN** the texts of the tab are `로그인을 고쳐 줘` and `fix-login`

#### Scenario: The first prompt

- **GIVEN** a tab without a given name and without texts
- **WHEN** its agent reports the session `s1` with the prompt `로그인을 고쳐 줘`
- **THEN** the name of the tab is `로그인을 고쳐 줘`

#### Scenario: A further prompt of the session

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** it reports `s1` with the prompt `테스트도 써 줘`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`

#### Scenario: Another session begins

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** it reports the session `s2` without a prompt, and then `s2` with the prompt `결제를 고쳐 줘`
- **THEN** the asked text is `로그인을 고쳐 줘` after the first report and `결제를 고쳐 줘` after the second

#### Scenario: A prompt begins with a slash

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `/model`, and then `s1` with the prompt `로그인을 고쳐 줘`
- **THEN** the asked text is empty after the first report and `로그인을 고쳐 줘` after the second

#### Scenario: A command is the first prompt of another session

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** it reports the session `s2` with the prompt `/model`
- **THEN** the asked text is `로그인을 고쳐 줘`

#### Scenario: A prompt shows as nothing

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt U+200B, and then `s1` with the prompt `로그인을 고쳐 줘`
- **THEN** the asked text is `로그인을 고쳐 줘`

#### Scenario: The person goes back to an earlier session

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`, and then `s2` with the prompt `결제를 고쳐 줘`
- **WHEN** it reports `s1` with the prompt `로그인 화면도 봐 줘`
- **THEN** the asked text is `로그인 화면도 봐 줘`

#### Scenario: The report of a prompt is refused

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘` in the folder `/work/fix-login`
- **WHEN** a report with a secret that no agent terminal has, and one with the right secret and the session `--continue`, hold the prompt `결제를 고쳐 줘` and the folder `/work/payment`
- **THEN** the texts of the tab are `로그인을 고쳐 줘` and `fix-login`

### Requirement: The folder of the last prompt gives the place text

The place text that the prompts of a tab give is the last part of the folder that the last report with a prompt named, whether or not its prompt is a request. A report without a prompt leaves it as it is. The folder `/` has no last part and gives an empty text. The home folder of the user gives an empty text too, since its last part is the name of the account and says nothing of the work.

#### Scenario: The agent works in the home folder

- **GIVEN** a tab without texts, on a computer whose user has the home folder `/Users/person`
- **WHEN** its agent reports the session `s1` with the prompt `로그인을 고쳐 줘` and the folder `/Users/person`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`, and its place text is empty

#### Scenario: The agent leaves the home folder

- **GIVEN** a tab without a place text whose agent reported a prompt with the home folder of the user
- **WHEN** its agent reports a further prompt of the same session with the folder `/Users/person/work/fix-login`
- **THEN** the place text is `fix-login`

#### Scenario: A prompt names its folder

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `로그인을 고쳐 줘` and the folder `/work/fix-login`
- **THEN** the place text of the tab is `fix-login`

#### Scenario: The agent goes to another folder

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports a further prompt of the same session with the folder `/work/worktrees/fix-login`
- **THEN** the place text is `fix-login`, and the asked text is as before

#### Scenario: A command names its folder

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports the prompt `/model` with the folder `/work/worktrees/fix-login`
- **THEN** the place text is `fix-login`

#### Scenario: A session is reported without a prompt

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports the session `s2` without a prompt
- **THEN** the place text is `shop`

#### Scenario: The folder is the root

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports a prompt with the folder `/`
- **THEN** the place text is empty

#### Scenario: The agent goes back to the home folder

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt, on a computer whose user has the home folder `/Users/person`
- **WHEN** its agent reports a prompt with the folder `/Users/person`
- **THEN** the place text is empty

### Requirement: What a program told goes before what a prompt gave

The asked text of a tab is the one that a program told while that is not empty, and else the one that a prompt gave. The same holds for the place text, by itself.

#### Scenario: A prompt comes after a told text

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** its agent reports another session with the prompt `테스트를 돌려 줘` and the folder `/work/shop`
- **THEN** the texts of the tab are `로그인 고치기` and `fix-login`

#### Scenario: One text alone was told

- **GIVEN** a tab whose agent reported the prompt `로그인을 고쳐 줘` in the folder `/work/shop`
- **WHEN** a program tells the place text `fix-login` alone
- **THEN** the texts of the tab are `로그인을 고쳐 줘` and `fix-login`

#### Scenario: The asked text alone was told

- **GIVEN** a tab whose agent reported the prompt `로그인을 고쳐 줘` in the folder `/work/shop`
- **WHEN** a program tells the asked text `로그인 고치기` alone, and the agent then reports a prompt of the same session with the folder `/work/fix-login`
- **THEN** the texts of the tab are `로그인 고치기` and `shop` after the telling, and `로그인 고치기` and `fix-login` after the report

#### Scenario: The told texts are taken away

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported the prompt `테스트를 돌려 줘` in the folder `/work/shop`
- **WHEN** a program tells an empty asked text, and then an empty place text
- **THEN** the texts are `테스트를 돌려 줘` and `fix-login` after the first, and `테스트를 돌려 줘` and `shop` after the second

### Requirement: The first line of a text is the one that is kept

Of an asked text and of a place text with several lines, the first line that does not count as empty is kept, whether a program told the text or a prompt gave it.

#### Scenario: A prompt has several lines

- **WHEN** an agent reports the prompt `로그인을 고쳐 줘` with a line break and `테스트도 써 줘` after it
- **THEN** the asked text of its tab is `로그인을 고쳐 줘`

#### Scenario: A text begins with empty lines

- **WHEN** a program tells the asked text `로그인 고치기` and the place text `fix-login`, each with a line break, a line of three spaces and another line break before it
- **THEN** the texts of the tab are `로그인 고치기` and `fix-login`

#### Scenario: A told text has two lines

- **WHEN** a program tells the asked text `로그인 고치기` with a line break and `결제 고치기` after it, and the place text `fix-login` with a line break and `shop` after it
- **THEN** the texts of the tab are `로그인 고치기` and `fix-login`

#### Scenario: A prompt and a folder begin with empty lines

- **WHEN** an agent reports a prompt of two line breaks and then `로그인을 고쳐 줘`, with a folder whose last part is a line break and then `fix-login`
- **THEN** the texts of its tab are `로그인을 고쳐 줘` and `fix-login`

#### Scenario: A text holds line breaks alone

- **GIVEN** a tab with the told text `로그인 고치기`, whose agent reported no prompt
- **WHEN** a program tells an asked text of two line breaks
- **THEN** the asked text is empty

### Requirement: The asked text names a tab without a given name

A tab to which no person gave a name has its asked text as its name while that is not empty, whatever title its agent sets.

#### Scenario: The agent sets a title

- **GIVEN** a tab without a given name with the asked text `로그인 고치기`
- **WHEN** its agent sets the title `✳ Fix the login`
- **THEN** the name of the tab is `로그인 고치기`

#### Scenario: The asked text is taken away

- **GIVEN** a tab without a given name with the told asked text `로그인 고치기`, whose agent set the title `Fix the login` and reported no prompt
- **WHEN** a program tells an empty asked text
- **THEN** the name of the tab is `Fix the login`

#### Scenario: The asked text begins with a symbol

- **GIVEN** a tab without a given name
- **WHEN** a program tells the asked text `+ 버튼 고치기`
- **THEN** the name of the tab is `+ 버튼 고치기`

### Requirement: The commands for Claude Code report each prompt

`claude-command` and `claude-resume-command` make Claude Code report each prompt with its session and its folder. No settings file of Claude Code is changed for this, and each hook that those files give Claude Code runs as it does without hanji.

#### Scenario: The user has a hook of their own for prompts

- **GIVEN** settings of Claude Code of the user with a hook for the start of a session and one for a prompt, each of which writes a line to a file
- **WHEN** hanji opens a tab with `claude-command` and the person enters `로그인을 고쳐 줘`
- **THEN** the file has the line of each of the two hooks, and the name of the tab is `로그인을 고쳐 줘`

#### Scenario: The person enters a prompt

- **GIVEN** a tab without a given name that runs Claude Code from `claude-command` or `claude-resume-command` in the folder `~/shop`
- **WHEN** the person enters `로그인을 고쳐 줘`
- **THEN** the name of the tab is `로그인을 고쳐 줘` and its place text `shop`

#### Scenario: Claude Code went into a worktree

- **GIVEN** that tab, in which Claude Code entered the worktree `fix-login`
- **WHEN** the person enters another prompt
- **THEN** the place text of the tab is `fix-login`, and its name is as before

#### Scenario: The person clears the conversation and asks again

- **GIVEN** a tab without a given name that is named `로그인을 고쳐 줘` after a prompt
- **WHEN** the person enters `/clear`, and then `결제를 고쳐 줘`
- **THEN** the name is `로그인을 고쳐 줘` after the first and `결제를 고쳐 줘` after the second

#### Scenario: The settings of Claude Code are read after a prompt

- **WHEN** hanji opened a tab and the person entered a prompt in it
- **THEN** the settings files of Claude Code have the bytes that they had before

### Requirement: The row of a tab shows its place text under its name

The row of a tab shows the place text of the tab in a line under the name. The row of a tab without a place text shows nothing in that line but the words of a row that asks for the person, and its name stands where it stands in every other row.

#### Scenario: A tab with a place text

- **WHEN** a tab has the name `로그인 고치기` and the place text `fix-login`
- **THEN** its row shows `로그인 고치기` and under it `fix-login`

#### Scenario: A tab without a place text

- **GIVEN** two tabs that do not ask for the person, of which the first has a place text and the second none
- **WHEN** the agent list is shown
- **THEN** the second row shows its name alone, is as high as the first, and has its name as far from its upper edge as the first

#### Scenario: A place text arrives

- **WHEN** a tab without a place text gets one
- **THEN** the boxes of all names and of all rows have the same place and size as before

### Requirement: The row of a tab is read with its place text

The accessible name of the row of a tab holds, in this order, the name of the tab, its place text when it has one, and the accessible name of its state when it has one.

#### Scenario: The row is read

- **WHEN** the accessible name of the row of a tab named `로그인 고치기` with the place text `fix-login` and the status `working` is read
- **THEN** it holds `로그인 고치기`, `fix-login` and `작업 중`, in that order

#### Scenario: A row without a state is read

- **WHEN** the accessible name of the row of a running tab named `로그인 고치기` with the place text `fix-login` and without a status is read
- **THEN** it holds `로그인 고치기` and then `fix-login`, and no name of a state

#### Scenario: A row without a place text is read

- **WHEN** the accessible name of the row of a tab named `로그인 고치기` without a place text and with the status `working` is read
- **THEN** it holds `로그인 고치기` and `작업 중`, and nothing between them but what parts them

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

While the window shows another computer, the button `▾` and `cmd+o` open no menu, and a notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`.

#### Scenario: The window shows another computer

- **WHEN** the window shows the holder of 회사 맥, and the person clicks `▾`, or presses `cmd+o`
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

### Requirement: A key shows the next tab that asks for the person

The command `select-tab-to-check`, which `cmd+shift+u` runs without a configuration, shows the next tab whose row shows `◆`, `✕` or `✓`. It looks from the shown tab down, and after the last tab from the first one on. While no other tab has one of these marks, the window goes on showing the same tab.

#### Scenario: Each mark that asks

- **GIVEN** a viewer that shows the first of three tabs, of which the second works
- **WHEN** the third shows `◆`, and in other cases `✕` or `✓`, and the person presses `cmd+shift+u`
- **THEN** the viewer shows the third

#### Scenario: The marks that do not ask

- **GIVEN** a viewer that shows the first of five tabs, of which the second is `idle`, the third works, the agent of the fourth has ended and was looked at, and the `done` of the fifth was looked at
- **WHEN** the person presses `cmd+shift+u`
- **THEN** the viewer still shows the first, and no program receives a byte

#### Scenario: From the shown tab down

- **GIVEN** four tabs, of which the first, the third and the fourth show `◆`, and a viewer that shows the second
- **WHEN** the person presses `cmd+shift+u` three times
- **THEN** the viewer shows the third, then the fourth, then the first

#### Scenario: The nearest one, whatever its mark

- **GIVEN** four tabs, of which the second shows `✓`, the third `✕` and the fourth `◆`, and a viewer that shows the first
- **WHEN** the person presses `cmd+shift+u`
- **THEN** the viewer shows the second

#### Scenario: The shown tab alone asks

- **GIVEN** a viewer that shows a tab with `◆` between two that work
- **WHEN** the person presses `cmd+shift+u`
- **THEN** the viewer still shows that tab

### Requirement: A window without a tab says why none was opened

While the window shows no tab and an opening was refused, the text of the refusal stands in the place of `열린 탭이 없어요`, over the button `새 탭`, and no notice is shown for it. It stays until another opening is refused, which gives its own text, until the window shows a tab, or until the window changes to another computer. After that a window without a tab shows `열린 탭이 없어요` again, also when an opening was refused while it showed a tab. While the settings cover that place, the refusal is told in a notice too.

#### Scenario: A computer without the program of the start command

- **GIVEN** a holder without a tab, and a computer without the program `claude` of the start command
- **WHEN** the app starts, and a minute passes
- **THEN** the window shows `명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` over the button `새 탭`, and neither `열린 탭이 없어요` nor a notice

#### Scenario: The program was installed meanwhile

- **GIVEN** a window that says that `claude` was not found
- **WHEN** the person installs it and presses `새 탭`
- **THEN** the window shows the new tab, and after that tab was closed it shows `열린 탭이 없어요`

#### Scenario: The next opening is refused for another reason

- **GIVEN** a window that says that `claude` was not found
- **WHEN** the person chooses the folder `~/gone`, which is not there, for a new tab
- **THEN** the window says that this folder cannot be opened, in the place of the text before

#### Scenario: The settings cover the place

- **GIVEN** open settings in a window without a tab
- **WHEN** the person presses `cmd+t`, and the opening is refused
- **THEN** a notice tells why

#### Scenario: The window shows a tab

- **WHEN** the window shows a tab, and the opening of another one is refused
- **THEN** a notice tells why, and the shown tab stays as it is
- **AND** after that tab was closed, the window shows `열린 탭이 없어요`

#### Scenario: The window changes to another computer

- **GIVEN** a window that says that `claude` was not found on this computer
- **WHEN** the person changes it to 회사 맥, which has no tab
- **THEN** the window shows `열린 탭이 없어요`

### Requirement: The folder of a tab gives its place text until a prompt names one

Until a prompt of the tab named a folder, the place text of a tab without a told one is the last part of the folder that the tab was opened in. The folder `/` and the home folder of the user, also when it is written as `~`, give an empty text, as they do for a prompt. A tab that a version without this text opened keeps an empty one until such a prompt.

#### Scenario: A tab is opened in a folder

- **WHEN** a tab is opened in the folder `~/work/shop`, and another one in `/work/fix-login/`
- **THEN** the place text of the first is `shop` and that of the second `fix-login`, before any prompt

#### Scenario: A tab is opened in the home folder

- **GIVEN** a computer whose user has the home folder `/Users/person`
- **WHEN** a tab is opened in each of the folders `~`, `~/`, `/Users/person` and `/`
- **THEN** each has an empty place text

#### Scenario: A prompt names another folder

- **GIVEN** a tab that was opened in the folder `~/work/shop`
- **WHEN** its agent reports a prompt with the folder `/work/worktrees/fix-login`
- **THEN** the place text is `fix-login`

#### Scenario: A prompt names the home folder

- **GIVEN** a tab that was opened in the folder `~/work/shop`, on a computer whose user has the home folder `/Users/person`
- **WHEN** its agent reports a prompt with the folder `/Users/person`, and the holder ends and a new one starts
- **THEN** the place text is empty before and after the new start

#### Scenario: The tab is of a version without this text

- **GIVEN** a tab that a holder of the version 0.5.0 opened in the folder `/work/shop`, whose agent reported no prompt
- **WHEN** a holder of this version has the tab
- **THEN** its place text is empty

#### Scenario: A prompt names no folder

- **GIVEN** a tab that was opened in the folder `~/work/shop`
- **WHEN** its agent reports a prompt without a folder
- **THEN** the place text is `shop`

#### Scenario: The holder starts again before the first prompt

- **GIVEN** a tab that was opened in the folder `~/work/shop`, whose agent reported no prompt
- **WHEN** the holder ended and a new one starts
- **THEN** the place text of the tab is `shop`

### Requirement: A row that asks for the person says so in words

The line under the name of a row is one text. In a row whose mark stands for a status that asks for the person, as the table of the requirement `A row tells the status of its tab by a mark` says, it starts with the accessible name of that mark, has the color of the mark, and goes on with ` · ` and the place text when the tab has one. The row of every other tab shows no words of its state.

#### Scenario: A tab with a place text asks

- **WHEN** the status of a tab named `결제` with the place text `payment` that nobody looks at is `blocked` with the kind `permission`, with the kind `question`, with the kind `auth` and without a kind, `error`, and `done`
- **THEN** its row shows `결제` and under it the one text `허락 필요 · payment`, `답변 필요 · payment`, `로그인 필요 · payment`, `확인 필요 · payment`, `오류 · payment` and `완료 · payment`, each time the whole of it in the color of its mark

#### Scenario: A tab without a place text asks

- **WHEN** the status of a tab named `결제` without a place text is `blocked` with the kind `permission`
- **THEN** its row shows `결제` and under it `허락 필요` alone, without ` · `, in the color of the mark `◆`

#### Scenario: A tab that does not ask

- **WHEN** a tab with the place text `payment` is `working`, is `idle`, has a `done` that was seen, has no status, is `off`, and is `ended` with the mark `■`
- **THEN** the line under its name is `payment` each time, in one color that is the same in all six, and the row shows no words but its name and `payment`

#### Scenario: The agent finished or failed, and ended

- **GIVEN** a tab with the place text `payment` that nobody looks at
- **WHEN** its agent reports `done` or `error` and ends
- **THEN** the line under its name is `완료 · payment` or `오류 · payment`, and `payment` after the person looked at the tab

### Requirement: The agent list counts the other tabs that ask for the person

While one tab or more other than the shown one shows `◆`, `✕` or `✓`, the default agent list SHALL show a line with the sign `→`, the words `확인할 탭` and the count of those tabs with `개`, and with the key of `select-tab-to-check`. A press on the line SHALL run that command. While no tab other than the shown one shows one of these marks, the list SHALL show no such line, and a press at the place of the line SHALL show no other tab. While the settings stand in the place of the terminals, the shown tab SHALL be the tab behind them, which the line does not count.

#### Scenario: Tabs that ask beside the shown one

- **GIVEN** a viewer that shows the first of five tabs, of which the second works, the third shows `✓`, the fourth `✕` and the fifth `◆`
- **WHEN** the list is drawn
- **THEN** it shows the line `확인할 탭 3개` with the sign `→` and the key of `select-tab-to-check`, and the line is read as `확인할 탭 3개`

#### Scenario: The shown tab asks too

- **GIVEN** a viewer that shows a tab with `◆`, and two other tabs, of which one shows `◆`
- **WHEN** the list is drawn
- **THEN** it shows the line `확인할 탭 1개`

#### Scenario: No other tab asks

- **GIVEN** a viewer that shows a tab with `◆`, a tab that works, a tab that is `idle`, a tab whose agent has ended and was looked at, and a tab whose `done` was looked at
- **WHEN** the list is drawn, and the person presses the place where the line stands while another tab asks
- **THEN** the list shows no line with the words `확인할 탭`, and the viewer shows the same tab after the press

#### Scenario: A press on the line

- **GIVEN** four tabs, of which the first, the third and the fourth show `◆`, and a viewer that shows the second
- **WHEN** the person presses the line `확인할 탭 3개`
- **THEN** the viewer shows the third, and the line reads `확인할 탭 2개`

#### Scenario: The last other tab that asks is shown

- **GIVEN** a viewer that shows the first of two tabs, of which the second shows `✓`
- **WHEN** the person presses the line `확인할 탭 1개`, and then presses the same place again
- **THEN** after the first press the viewer shows the second tab and the list shows no line with the words `확인할 탭`, and after the second press the viewer still shows the second tab

#### Scenario: The settings stand over the tab that asks

- **GIVEN** three tabs, of which the second is the shown one, while the settings stand in the place of the terminals
- **WHEN** the second tab becomes `done`; and in another run the third too
- **THEN** the list shows no line with the words `확인할 탭` while the row of the second tab shows `✓`; and in the other run it shows the line `확인할 탭 1개`

#### Scenario: A row out of sight asks

- **GIVEN** 64 tabs, of which the 60th shows `◆` and no other asks, and a list whose rows are scrolled to the first
- **WHEN** the person presses the line `확인할 탭 1개`
- **THEN** before the press the row of the 60th tab was not in sight and the line was, and after it the viewer shows the 60th tab and its row is in sight
