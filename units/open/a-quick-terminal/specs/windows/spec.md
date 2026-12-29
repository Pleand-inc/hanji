# windows

## ADDED Requirements

### Requirement: A key of the quick terminal has the keys of its form on Windows

On Windows a key that the configuration writes with `global:` is pressed with the keys with which the same key is pressed in the window: `cmd` stands for Control and Shift, `cmd` with `shift` for Control, Shift and Alt, `ctrl` for Control alone and `opt` for Alt. A key that has no keys in the window, such as one of `cmd` with `opt` or with `ctrl`, has none in other programs either, and the notice of the spec `quick-terminal` is shown for it.

#### Scenario: Each form

- **GIVEN** files of lines that bind, one in each file, `global:cmd+k`, `global:cmd+shift+k`, `global:ctrl+k`, `global:ctrl+opt+k`, `global:opt+k` and `global:f5` to `toggle-quick-terminal`, and another program in front
- **WHEN** the person presses K with Control and Shift, K with Control, Shift and Alt, K with Control, K with Control and Alt, K with Alt, and F5, each with its file
- **THEN** the quick terminal is shown each time, and the other program gets no key K and no F5

#### Scenario: A form without keys

- **WHEN** hanji runs with a file of lines that binds `global:cmd+ctrl+k` to `toggle-quick-terminal`, or with one that binds `global:cmd+opt+k` to it, and the person presses K with Control, with Alt, with Control and Shift, and with Control, Shift and Alt in another program
- **THEN** that program gets each of them, and the main window shows the notice for a key that the quick terminal cannot have

### Requirement: F12 is no key of the quick terminal on Windows

Windows keeps F12 for a debugger. hanji does not ask Windows for it, with or without modifiers, and the notice of the spec `quick-terminal` is shown for each such key.

#### Scenario: F12

- **WHEN** hanji runs with a file of lines that binds `global:f12` to `toggle-quick-terminal`, and the person presses F12 in another program
- **THEN** that program gets F12, and the main window shows the notice for a key that the quick terminal cannot have

#### Scenario: F12 with modifiers

- **WHEN** hanji runs with a file of lines that binds `global:ctrl+opt+f12` to `toggle-quick-terminal`, and the person presses F12 with Control and Alt in another program
- **THEN** that program gets F12, and the main window shows the notice for a key that the quick terminal cannot have

### Requirement: The quick terminal is shown without the keyboard when Windows refuses it

When Windows does not let hanji come to the front at a press of a key of the quick terminal, the keyboard stays where it was. A quick terminal that was hidden is then shown, and one that was shown without the keyboard is hidden. A press while it is shown without the keyboard asks Windows again.

#### Scenario: The program in front holds the front

- **GIVEN** a file of lines that binds `global:cmd+enter` to `toggle-quick-terminal`, and another program in front that holds the front with `LockSetForegroundWindow`
- **WHEN** the person presses Enter with Control and Shift, and then types `a`
- **THEN** the quick terminal is shown above that program, which gets the `a`

#### Scenario: The next press

- **GIVEN** the quick terminal of the scenario before, and a program in front that no longer holds the front
- **WHEN** the person presses Enter with Control and Shift, and then types `a`
- **THEN** the quick terminal is still shown, and the quick shell gets the `a`

#### Scenario: Windows refuses the next press too

- **GIVEN** the quick terminal of the scenario "The program in front holds the front", and the same program, which still holds the front
- **WHEN** the person presses Enter with Control and Shift, and then types `a`
- **THEN** the quick terminal is hidden, and that program gets the `a`

### Requirement: The notice of a holder of the version before names signing out on Windows

On Windows an app ends no holder, and a holder hands its terminals to no newer one. Where the holder that runs is of a version that does not know the quick shell, the quick terminal shows `이전 버전의 터미널이 아직 돌고 있어요. Windows에서 로그아웃했다가 다시 로그인하면 쓸 수 있어요. 열려 있는 탭은 그때 끝나요`, in place of the text that the spec `quick-terminal` has for macOS.

#### Scenario: A holder of the version before runs on Windows

- **GIVEN** a holder that speaks the version 4 of the protocol and no later one runs for the folder
- **WHEN** hanji is started for that folder on Windows and the key of the quick terminal is pressed
- **THEN** the quick terminal shows `이전 버전의 터미널이 아직 돌고 있어요. Windows에서 로그아웃했다가 다시 로그인하면 쓸 수 있어요. 열려 있는 탭은 그때 끝나요`, and the tabs of the main window are as before

## MODIFIED Requirements

### Requirement: hanji opens one window on Windows

Started without a console, such as from the Explorer, hanji shows its one window. The quick terminal of the spec `quick-terminal` is a second one, and a start does not show it. None of the three programs opens a console window.

#### Scenario: A start from the Explorer

- **WHEN** `hanji.exe` is started by a program without a console, for a folder for which no holder runs
- **THEN** the three programs run, and the windows of their processes that are on screen are the one window of `hanji.exe`

#### Scenario: A start with a key of the quick terminal

- **WHEN** `hanji.exe` is started with a file of lines that holds `bind global:ctrl+opt+enter toggle-quick-terminal`, and the key is not pressed
- **THEN** the windows of the processes of hanji that are on screen are the one window of `hanji.exe`

#### Scenario: The first press

- **GIVEN** `hanji.exe` that was started by a program without a console, with the file of lines of the scenario before, and a holder without a quick shell
- **WHEN** the person presses the key
- **THEN** the second `hanji-app.exe` and the quick shell run, and the windows of the processes of hanji and of the quick shell that are on screen are the one window of `hanji.exe` and the quick terminal

### Requirement: The window program of Windows speaks the messages of the window program of macOS

`hanji.exe` starts the `hanji-app.exe` that stands beside it and reads each message that the window program of macOS reads. It answers the messages that a picture waits for: it tells the room of the window, the measures of the fonts that it was told to use, and each picture that it drew. A message of a kind that it does not act on yet is read whole and passed over. When one of the two programs ends, the other ends within 1 s, as the spec `window` says of macOS. The quick terminal has a second `hanji-app.exe`, whose start and end are in the spec `quick-terminal`. It is of the same build as the `hanji.exe` that runs: where a new build was put in place meanwhile, no `hanji-app.exe` of it serves the quick terminal, which shows the text that the spec `quick-terminal` has for this. When no `hanji-app.exe` stands beside `hanji.exe`, the window says so in the words that the window program of macOS has for a missing file.

#### Scenario: The first pictures

- **WHEN** `hanji.exe` is started while a folder of the `PATH` holds another `hanji-app.exe`, and the program of the tab then writes a line
- **THEN** the app that runs is the file beside `hanji.exe`, it is told the room and the measures of the fonts, and it is told of the first picture and of the picture with the line that each was drawn

#### Scenario: A message that is not acted on yet

- **WHEN** `hanji-app.exe` sends a message of a kind that this window program does not act on, such as the one with the elements for a screen reader and the one with the text that a screen reader says, and a picture after it
- **THEN** the window program draws that picture

#### Scenario: One of the two ends

- **WHEN** `hanji-app.exe` is ended from outside while the window shows a tab, and in another start `hanji.exe` is ended from outside
- **THEN** each time the other of the two ends within 1 s, and the holder and the program of the tab run on

#### Scenario: A new build is in place at the first press

- **GIVEN** `hanji.exe` that runs with its window, whose quick terminal was not shown yet, and the programs of a new build that were put in the place of its own since
- **WHEN** the person presses a key of the quick terminal
- **THEN** the quick terminal shows `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요`, the one `hanji-app.exe` that runs then is that of the window, and the window shows its tabs as before

#### Scenario: A missing app

- **WHEN** `hanji.exe` is started and no `hanji-app.exe` stands beside it
- **THEN** the window shows the words that the window program of macOS shows when a file of the app is missing
