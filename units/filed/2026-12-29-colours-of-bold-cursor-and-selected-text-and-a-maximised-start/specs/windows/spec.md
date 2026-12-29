# windows

## ADDED Requirements

### Requirement: The window of Windows starts maximised when the option asks for it

When the option `:start-maximised` of the spec `lisp` is on, the window of Windows is maximised, as Windows does it, from the first moment that it is seen. A window that was asked to start minimised is maximised once it is shown. When the person restores the window that started maximised, it has the size that a start with the option off gives on that display. The option is read when hanji starts, and changes nothing of a window that is open.

#### Scenario: The option is on

- **WHEN** `hanji.exe` is started with the option on
- **THEN** the first that is seen of the window is maximised on the display on which it opens, and the taskbar is still shown

#### Scenario: The person restores the window

- **WHEN** `hanji.exe` was started with the option on, on a display of 2560 by 1440 pixels at 100%, and the person presses the button of the title that restores the window
- **THEN** its picture is 1200 by 800 pixels

#### Scenario: The window is restored on a display with less room

- **WHEN** `hanji.exe` was started with the option on, on a display of 1920 by 1080 pixels at 150%, and the person presses the button of the title that restores the window
- **THEN** the whole window, with its frame, lies on the display beside the taskbar, in the size that it has there after a start with the option off

#### Scenario: hanji is asked to start minimised

- **WHEN** `hanji.exe` is started with the option on by a program that asks for a minimised window, and the person then opens the window from the taskbar
- **THEN** the window is minimised until then, and maximised after that

#### Scenario: The option changes while hanji runs

- **WHEN** a configuration that turns the option on comes into force while the window is open with a picture of 1200 by 800 points, and in another run one that turns it off while the window is maximised from the start
- **THEN** the window keeps its size and its place each time, and at the next start of `hanji.exe` it is maximised in the first case and opens as with the option off in the second

## MODIFIED Requirements

### Requirement: The window of Windows opens at 1200 by 800 points and does not stay under 480 by 320

While the option `:start-maximised` is off, the window opens with a picture of 1200 by 800 points, and on a display with less room than that, with its frame, no larger than the room that Windows leaves beside its taskbar. Whether the option is on or off, the window is not shown before `hanji-app` has read the configuration, but for a window without a `hanji-app.exe` beside `hanji.exe`, which waits for nothing. A window that the person made smaller than 480 points wide or 320 points high takes that width or that height when the change ends.

#### Scenario: The first size

- **WHEN** `hanji.exe` is started on a display of 2560 by 1440 pixels at 100%, and in another start on one of 3840 by 2160 pixels at 150%
- **THEN** its picture is 1200 by 800 pixels in the first start and 1800 by 1200 pixels in the second

#### Scenario: A display with less room

- **WHEN** `hanji.exe` is started on a display of 1920 by 1080 pixels at 150%
- **THEN** the whole window, with its frame, lies on the display beside the taskbar

#### Scenario: The configuration takes a while to read

- **WHEN** `hanji.exe` is started with the option off on a display of 2560 by 1440 pixels at 100%, and `hanji-app` has read the configuration 1 s after the start
- **THEN** no window is seen in that second, and the first that is seen of the window has its picture of 1200 by 800 pixels

#### Scenario: A window that is made too small

- **WHEN** the person drags the edge of the window until its picture is 300 by 200 points, and lets go
- **THEN** the picture is 480 by 320 points

#### Scenario: A window that is too narrow alone

- **WHEN** the person drags the edge of the window until its picture is 300 by 600 points, and lets go
- **THEN** the picture is 480 by 600 points

### Requirement: The settings on Windows have no row for the Option key

On Windows the settings hold the rows that the spec `settings` gives, in their order, without the row `Option 키`. A file may set `:option-key` on Windows as on macOS, and the option changes nothing there of what a key gives.

#### Scenario: The rows on Windows

- **WHEN** a person without a configuration opens the settings on Windows
- **THEN** they hold `새 탭의 폴더`, `에이전트 시작`, `시작할 때 최대화`, `알림`, `글꼴`, `글자 크기`, `굵은 글자 밝게`, `배경의 진하기`, `커서 모양`, `커서 깜빡임`, `선택하면 복사`, `설정 파일` and `에이전트에게 맡기기` in this order, and no other row

#### Scenario: A file sets the option

- **WHEN** a file of the person on Windows sets `:option-key` to `:characters`
- **THEN** the configuration is in force with that value

#### Scenario: A letter with Alt under each value of the option

- **WHEN** the option is `:alt`, and in another case `:characters`, and the person presses B with Alt on Windows
- **THEN** the program in the tab gets Escape and `b` in each case

