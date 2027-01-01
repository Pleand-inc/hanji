## MODIFIED Requirements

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
