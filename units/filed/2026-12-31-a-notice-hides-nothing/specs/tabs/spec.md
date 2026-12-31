## ADDED Requirements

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

## MODIFIED Requirements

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

- **GIVEN** the tabs `로그인` and `결제` in this order, and a folder `~/old` in the menu of the button `열기` that was deleted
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
