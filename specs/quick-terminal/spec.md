# quick-terminal

## Purpose

From any app one key shows a window of hanji with one shell at an edge of the screen, and the same key hides it. This spec says when that window is shown and hidden, where it stands, what its shell is, and what the person sees when the key cannot be taken. It holds on macOS and on Windows, and a requirement or a scenario that names one of the two holds there alone.

The words of this spec:

- The quick terminal is that window.
- The quick shell is the shell in it.
- A key of the quick terminal is, on Windows, a key that a configuration binds to `toggle-quick-terminal` with `global:` before it, written as the spec `lisp` says, and, on macOS, the key that the person gave to the service of hanji in the settings of macOS.
- The main window is the window with the tabs.
- The app of before is the app that had the keyboard when the quick terminal got it. It can be hanji itself with its main window.

In each scenario that names no other key, "the key" is Control, Option and Enter: on Windows the file of lines holds `bind global:ctrl+opt+enter toggle-quick-terminal`, and on macOS the person gave that key to the service. Where a scenario names a line with `global:` and holds on macOS too, the person gave the key of that line to the service there. How the holder keeps the quick shell is in the spec `holder`.

## Requirements

### Requirement: A press of the key shows the quick terminal with the keyboard

While hanji runs and the quick terminal is hidden, a press of a key of the quick terminal shows it and gives it the keyboard, whichever app is in front. What happens where Windows refuses it the keyboard is in the spec `windows`. The main window stays as it is. A key that is held is one press. Presses count in their order, however fast they come: a second one hides the quick terminal also when it comes before the quick terminal is in view.

#### Scenario: Another app is in front

- **GIVEN** another app with the keyboard in a text field
- **WHEN** the person presses the key, and then types `ls` and Enter
- **THEN** the quick terminal is shown, the quick shell gets `ls` and Enter, and the text field gets none of these keys

#### Scenario: The main window has the keyboard

- **GIVEN** a main window that shows a tab, with the keyboard in its agent terminal
- **WHEN** the person presses the key, and then types `ls`
- **THEN** the quick terminal is shown, the quick shell gets `ls`, and the agent terminal gets no byte

#### Scenario: The main window is minimised

- **GIVEN** a main window that is minimised
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown, and the main window is still minimised

#### Scenario: The key is held

- **WHEN** the person holds the key until the keyboard repeats it, and lets go
- **THEN** the quick terminal is shown once and stays shown

#### Scenario: Two presses before the quick terminal is in view

- **GIVEN** hanji in which the key was not pressed since it was started, and another app with the keyboard in a text field
- **WHEN** the person presses the key twice, the second time before the quick terminal is in view, and then types `a`
- **THEN** the quick terminal is hidden and does not come into view later, and the text field gets the `a`

### Requirement: A press of the key hides the quick terminal while it has the keyboard

A press of a key of the quick terminal while the quick terminal has the keyboard hides it. On macOS it is hidden when the person lets go of the key, also when they let go of a modifier before. No program and no other app gets the key, a repetition of it or its release. A find bar that is open then is open again the next time that the quick terminal is shown, with its text and with the keyboard.

#### Scenario: The second press

- **GIVEN** a main window with a tab, and a quick terminal that the key showed over another app and that has the keyboard
- **WHEN** the person presses the key
- **THEN** the quick terminal is hidden, and neither the quick shell, nor the program of the tab, nor the other app gets the key

#### Scenario: The key is held while it hides on macOS

- **GIVEN** a quick terminal on macOS that has the keyboard, over another app with a text field
- **WHEN** the person holds the key until the keyboard repeats it, and lets go
- **THEN** the quick terminal is shown until they let go, is hidden once and stays hidden, and the text field gets nothing

#### Scenario: A modifier is let go before the key on macOS

- **GIVEN** a quick terminal on macOS that has the keyboard, over another app with a text field
- **WHEN** the person presses the key, lets go of Control and Option, holds Enter until the keyboard repeats it, and lets go of it
- **THEN** the quick terminal is hidden when they let go of Enter, and neither the quick shell nor the text field gets a byte

#### Scenario: The find bar is open

- **GIVEN** a quick terminal whose find bar has the keyboard
- **WHEN** the person presses the key
- **THEN** the quick terminal is hidden

#### Scenario: The quick terminal comes back with its find bar

- **GIVEN** a quick terminal whose find bar has the keyboard and holds `error`
- **WHEN** the person presses the key twice, and then types `s`
- **THEN** the find bar is open and holds `errors`, and the quick shell gets no byte

### Requirement: A press of the key gives the keyboard to a quick terminal that is shown without it

A press of a key of the quick terminal while the quick terminal is shown without the keyboard leaves it shown and gives it the keyboard, whether another window has the keyboard or none. What happens where Windows refuses it the keyboard is in the spec `windows`.

#### Scenario: The person went to another app

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, and a quick terminal that is shown while another app has the keyboard
- **WHEN** the person presses the key, and then types `ls`
- **THEN** the quick terminal is still shown, and the quick shell gets `ls`

#### Scenario: The keyboard is in no window

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, and a quick terminal that is shown while no window has the keyboard
- **WHEN** the person presses the key, and then types `ls`
- **THEN** the quick terminal is still shown, and the quick shell gets `ls`

### Requirement: Hiding gives the keyboard back to the app of before

When the quick terminal has the keyboard and is hidden without another window having taken the keyboard, the app of before has the keyboard, in the window that had it. When that window is gone, the system chooses the window that gets it. Hiding a quick terminal that does not have the keyboard leaves the keyboard where it is.

#### Scenario: The next letter

- **GIVEN** another app with the keyboard in a text field, over which the key showed the quick terminal
- **WHEN** the person presses the key, and then types `a`
- **THEN** the text field gets the `a`

#### Scenario: The main window had the keyboard

- **GIVEN** a main window with the keyboard in an open drawer, over which the key showed the quick terminal
- **WHEN** the person presses the key, and then types `a`
- **THEN** the shell of the drawer gets the `a`

#### Scenario: The app of before ended

- **GIVEN** an app over which the key showed the quick terminal, and that ended since
- **WHEN** the person presses the key, and then types `a`
- **THEN** the quick terminal is hidden, and the quick shell does not get the `a`

#### Scenario: The window of before was closed

- **GIVEN** an app with two windows, over one of which the key showed the quick terminal and which was closed since, and a main window behind the other
- **WHEN** the person presses the key, and then types `a`
- **THEN** the quick terminal is hidden, the main window stays behind the window of that app, and neither the quick shell nor the program of a tab gets the `a`

#### Scenario: Each other way of hiding

- **GIVEN** another app with the keyboard in a text field, over which the key showed the quick terminal
- **WHEN** the quick terminal is hidden by `cmd+w`, by the end of the quick shell, by the end of its `hanji-app`, or because its screen goes away, each in a run of its own, and the person types `a`
- **THEN** the text field gets the `a` each time

#### Scenario: The quick terminal is hidden without the keyboard

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, a quick terminal that the key showed over one app on the second of two screens, and another app on the first in whose text field the person types since
- **WHEN** the quick shell ends, or in another run the second screen goes away, and the person types `a`
- **THEN** the quick terminal is hidden, and that text field gets the `a` each time

### Requirement: The quick terminal hides when it loses the keyboard

While the option `quick-terminal-autohide` is `on`, which it is by default, the quick terminal is hidden as soon as it loses the keyboard, whether another window gets the keyboard or none. A window that gets it keeps it. While the option is `off`, the quick terminal stays shown above the other windows. A menu and the list of an input method that open over the quick terminal do not hide it.

#### Scenario: A click into another window

- **GIVEN** a quick terminal with the keyboard
- **WHEN** the person clicks into the text field of another app, or into the agent terminal of the main window, and types `a`
- **THEN** the quick terminal is hidden each time, and the text field or the agent terminal gets the `a`

#### Scenario: The person goes to an app without a window

- **GIVEN** a quick terminal with the keyboard on macOS, and another app that runs and has no window open
- **WHEN** the person goes to that app
- **THEN** the quick terminal is hidden, and no window has the keyboard

#### Scenario: The option is off

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, and a quick terminal with the keyboard
- **WHEN** the person clicks into a window of another app that lies partly under the quick terminal
- **THEN** the quick terminal is shown above that window, and that window has the keyboard

#### Scenario: A menu opens over the quick terminal

- **WHEN** the person opens a menu of hanji over the quick terminal, or the list of an input method opens at its cursor
- **THEN** the quick terminal stays shown

### Requirement: The quick terminal stands along one edge of the screen

The quick terminal stands at the edge that the option `quick-terminal-position` names, and is as long as that edge. Its other side takes the share of the option `quick-terminal-size`, rounded down to a pixel. The edge and the share are those of the room that the menu bar, the Dock, the housing of the camera and the taskbar leave free. By default it stands at the top and takes 40 percent of the height.

#### Scenario: The default

- **GIVEN** a screen of which 1,600 by 1,000 points are free
- **WHEN** the person presses the key
- **THEN** the quick terminal is 1,600 points wide and 400 high, and its upper edge is that of the free room

#### Scenario: Each other edge

- **GIVEN** a screen of which 1,600 by 1,000 points are free, and three files of lines that hold beside the key `set quick-terminal-size 30%` and one of `set quick-terminal-position bottom`, `set quick-terminal-position left` and `set quick-terminal-position right`
- **WHEN** the person presses the key with each of the three files
- **THEN** the quick terminal is 1,600 by 300 points at the lower edge, 480 by 1,000 points at the left edge, and 480 by 1,000 points at the right edge

#### Scenario: A share that is no whole pixel

- **GIVEN** a screen with two pixels a point, of which 1,600 by 1,002 points are free
- **WHEN** the person presses the key
- **THEN** the quick terminal is 801 pixels high, of the 801.6 that are 40 percent

#### Scenario: Something of the system stands at the edge

- **GIVEN** the option `quick-terminal-position` with the value `bottom` and a Dock or a taskbar that is always shown at the lower edge of the screen, and in another run the value `top` on a screen with a menu bar and the housing of a camera
- **WHEN** the person presses the key
- **THEN** the quick terminal touches the Dock, the taskbar or the menu bar, and no part of it lies under one of them or behind the housing

### Requirement: The quick terminal has room for 20 columns and 5 rows

Where the share gives less than the room of 20 columns and 5 rows, the quick terminal takes that room, and at most the free room of the screen.

#### Scenario: A small share and a large text

- **WHEN** the options hold a size of 10 percent and a text of 40 points, and the person presses the key on a screen of which 1,600 by 1,000 points are free
- **THEN** the terminal in it has 5 rows

#### Scenario: A small share at the left edge

- **WHEN** the options hold the position `left`, a size of 10 percent and a text of 40 points, and the person presses the key on a screen of which 1,600 by 1,000 points are free
- **THEN** the terminal in it has 20 columns

#### Scenario: The screen has less room than 5 rows

- **WHEN** the options hold a size of 10 percent and a text of 72 points, and the person presses the key on a screen of which 1,600 by 300 points are free
- **THEN** the quick terminal is 300 points high

### Requirement: A changed place holds from the next time that the quick terminal is shown

A configuration that comes into force with another position or another size moves no quick terminal that is shown. The next press that shows it uses the new values.

#### Scenario: The file is saved while the quick terminal is shown

- **GIVEN** a quick terminal that is shown at the top with 40 percent of the height, and that has the keyboard
- **WHEN** a configuration with the position `bottom` and a size of 20 percent comes into force, and the person presses the key twice
- **THEN** the quick terminal keeps its place and its size until the first press hides it, and stands at the bottom with 20 percent of the height after the second

### Requirement: The quick terminal has a fixed place

The quick terminal has no title bar and none of the buttons with which a window is closed, minimised or made larger. The person can neither move it nor change its size with the pointer.

#### Scenario: What is around the terminal

- **WHEN** the quick terminal is shown
- **THEN** no title bar and no button to close, to minimise or to enlarge it is in view

#### Scenario: A drag inside it

- **GIVEN** a quick terminal that is shown at the top
- **WHEN** the person presses the button of the mouse on its first row and moves the pointer down
- **THEN** the quick terminal keeps its place and its size

#### Scenario: A drag at its edge

- **GIVEN** a quick terminal that is shown at the top
- **WHEN** the person presses the button of the mouse on its lower edge and moves the pointer down
- **THEN** the quick terminal keeps its place and its size

### Requirement: The quick terminal opens on the screen with the keyboard

The quick terminal is shown on the screen of the window that has the keyboard at the press. When no window has it, that is the screen with the pointer. A press that gives the keyboard to a quick terminal that is shown on another screen moves it to this one.

#### Scenario: The pointer is on another screen

- **GIVEN** two screens, an app with the keyboard on the second, and the pointer on the first
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown on the second screen, with the size that the free room of that screen gives

#### Scenario: No window has the keyboard

- **GIVEN** two screens, no window with the keyboard, and the pointer on the second
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown on the second screen

#### Scenario: The quick terminal is shown on the other screen

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, a quick terminal that is shown on the first of two screens, and an app with the keyboard on the second
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown on the second screen with the keyboard, and not on the first

### Requirement: The quick terminal is hidden when its screen goes away

When the screen on which the quick terminal is shown goes away, the quick terminal is hidden, and the quick shell lives on.

#### Scenario: The cable of the screen is pulled

- **GIVEN** a quick terminal that is shown on the second of two screens
- **WHEN** that screen is unplugged, and the person presses the key
- **THEN** the quick terminal is hidden first, and after the press it is shown on the screen that is left, with the same shell

### Requirement: The quick terminal opens on the desktop in use

The quick terminal is shown on the Space of macOS, or on the virtual desktop of Windows, that is in use at the press. The press takes the person to no other one. When the person goes to another one while the quick terminal stays shown, the quick terminal goes along on macOS, and stays on its virtual desktop until the next press on Windows.

#### Scenario: The main window is on another desktop

- **GIVEN** a main window on the first of two desktops, and the second in use
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown on the second desktop, which stays in use

#### Scenario: The quick terminal was shown on another desktop before

- **GIVEN** a quick terminal that was shown and hidden on the first of two desktops, and the second in use
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown on the second desktop, which stays in use

#### Scenario: The quick terminal is still shown on another virtual desktop

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, a quick terminal that is shown on the first of two virtual desktops of Windows, and the second in use
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown on the second desktop with the keyboard, and that desktop stays in use

#### Scenario: The person goes to another Space

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, and a quick terminal that is shown on the first of two Spaces of macOS
- **WHEN** the person goes to the second without a press of the key
- **THEN** the quick terminal is in view on the second

#### Scenario: The person goes to another virtual desktop

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, and a quick terminal that is shown on the first of two virtual desktops of Windows
- **WHEN** the person goes to the second without a press of the key, and then back to the first
- **THEN** the quick terminal is not in view on the second, and is in view on the first

### Requirement: The quick terminal opens over an app in full screen

The quick terminal is shown over an app that fills the screen, which stays as large as it is and stays in view around the quick terminal.

#### Scenario: An app in full screen on macOS

- **GIVEN** an app of macOS in full screen, on a Space of its own
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown over that app, with the keyboard, the Space stays in use, and the app still fills the screen and is in view around the quick terminal

#### Scenario: A window as large as the screen on Windows

- **GIVEN** a program of Windows that shows a window without a frame, as large as the screen
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown over that window, with the keyboard, and the window is as large as before and in view around the quick terminal

### Requirement: The quick terminal is listed among no windows

The quick terminal stands in no list of windows: not in the menu `윈도우`, not on the taskbar and not among the windows that Alt and Tab offer.

#### Scenario: The lists on macOS

- **WHEN** the quick terminal is shown, and the person opens the menu `윈도우` of hanji
- **THEN** the menu does not name the quick terminal

#### Scenario: The lists on Windows

- **WHEN** the quick terminal is shown, and the person looks at the taskbar and presses Alt and Tab
- **THEN** both hold the main window alone of hanji

### Requirement: The app in front stays the active one on macOS

On macOS, showing the quick terminal leaves the app in front the active app, also while the quick terminal has the keyboard.

#### Scenario: Another app is active

- **GIVEN** another app that is active
- **WHEN** the person presses the key, and types `ls` in the quick terminal
- **THEN** the other app is still the active one

### Requirement: The quick terminal is there or not

The quick terminal is shown and hidden without a motion and without a fading. Its first frame has its place, its size, and the rows of that moment. It is in view at the press and waits for no shell: the terminal in it is empty until the shell has started, and then shows what the shell writes.

#### Scenario: It is shown for the second time

- **GIVEN** a hidden quick terminal whose shell wrote `done` meanwhile
- **WHEN** the person presses the key
- **THEN** the first frame has the place and the whole size of the quick terminal, and holds `done` in the colours that it keeps, no paler

#### Scenario: The shell is slow to start

- **GIVEN** no quick shell, and a shell that takes 8 seconds to start and then writes its prompt
- **WHEN** the person presses the key
- **THEN** the quick terminal is in view at the press with an empty terminal, and shows the prompt once the shell has written it

#### Scenario: It is hidden

- **GIVEN** a quick terminal with the keyboard
- **WHEN** the person presses the key
- **THEN** the quick terminal is gone from one frame of the screen to the next, and no frame shows it at another place, smaller or paler

### Requirement: The first press starts the quick shell in the home folder

The quick shell is the shell of a drawer, as the spec `holder` says, and starts in the home folder of the person on this computer. No quick shell starts before the quick terminal is shown for the first time.

#### Scenario: The first press

- **GIVEN** the option `new-tab-folder` with the value `~/work`, and no quick shell
- **WHEN** the person presses the key, and types `pwd` and Enter
- **THEN** a login shell of the person runs in the quick terminal and prints their home folder

#### Scenario: The main window shows another computer

- **GIVEN** a main window that shows 회사 맥
- **WHEN** the person presses the key
- **THEN** the shell in the quick terminal runs on this computer

#### Scenario: No press yet

- **WHEN** hanji was started, its configuration is in force, and the key was not pressed
- **THEN** the holder has no quick shell

### Requirement: The quick shell lives on while the quick terminal is hidden

Hiding the quick terminal ends nothing. The next press shows the same shell with what it wrote meanwhile, also when hanji was quit and started again in between.

#### Scenario: A command writes while the quick terminal is hidden

- **GIVEN** a quick shell that runs a command that prints a line each second
- **WHEN** the person hides the quick terminal, waits 3 seconds and presses the key
- **THEN** the command still runs, and the lines of those 3 seconds are there

#### Scenario: hanji is quit and started again

- **GIVEN** a quick shell in which the person set the variable `KEPT` to `yes`, whose screen holds `before`, and in which a command in the background writes `later` 5 seconds after hanji was quit
- **WHEN** hanji is quit and started again 10 seconds later, and the person presses the key and prints that variable
- **THEN** the quick terminal shows `before` and `later`, and the shell prints `yes`

### Requirement: The quick terminal goes when its shell ends

When the quick shell ends, the quick terminal is hidden, and what the shell wrote is dropped. The next press starts a new shell. A shell that fails at the start is the exception that the requirement "The quick terminal stays open when its shell fails at the start" gives.

#### Scenario: The person leaves the shell

- **GIVEN** a quick terminal with the keyboard, whose shell started more than 2 seconds ago
- **WHEN** the person types `exit` and Enter, and then presses the key
- **THEN** the quick terminal is hidden first, and after the press it shows a new shell and nothing of the one before

#### Scenario: The shell ends without a fault right after its start

- **GIVEN** a shell whose startup file exits with 0
- **WHEN** the person presses the key
- **THEN** the quick terminal is hidden once the shell has ended

#### Scenario: The shell ends with a fault later

- **GIVEN** a quick terminal that is shown, and whose shell started more than 2 seconds ago
- **WHEN** the shell exits with 1, or in another run is ended by a signal
- **THEN** the quick terminal is hidden each time

#### Scenario: The shell ends while the quick terminal is hidden

- **GIVEN** a hidden quick terminal whose shell was ended by a signal
- **WHEN** the person presses the key
- **THEN** the quick terminal shows a new shell

### Requirement: The quick terminal stays open when its shell fails at the start

When the quick shell ends within 2 seconds of its start with an exit status other than 0 or by a signal, the quick terminal stays shown as a drawer does then, with the last output of the shell and the box of the spec `tabs`. Enter starts a new shell. Hiding the quick terminal drops the output, and the next press starts a new shell.

#### Scenario: A startup file of the shell is broken

- **GIVEN** a shell whose startup file prints `bad option`, and then exits with 1 or ends the shell by a signal
- **WHEN** the person presses the key
- **THEN** the quick terminal stays shown with `bad option` and `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요`

#### Scenario: Enter is pressed after the failure

- **GIVEN** the quick terminal of the scenario "A startup file of the shell is broken", and a startup file that was mended since
- **WHEN** the person presses Enter
- **THEN** a new shell runs in the quick terminal

#### Scenario: The quick terminal is hidden after the failure

- **GIVEN** the quick terminal of the scenario "A startup file of the shell is broken", and a startup file that was mended since
- **WHEN** the person presses the key twice
- **THEN** a new shell runs in the quick terminal, and `bad option` is not shown

### Requirement: A quick terminal without a shell says why

When the quick shell cannot be started, the quick terminal is shown with the reason in the place of the terminal and the button `다시 시도`, which tries again. The main window shows no notice for it. The text is this:

| What went wrong | Text |
| --- | --- |
| `no-terminal`, `no-memory`, `shell-not-started`, `start-timed-out` | That of the spec `tabs` for a drawer |
| `folder-missing` | `홈 폴더를 열 수 없어요. 폴더가 있는지 확인하고 다시 시도해 주세요` |
| The holder cannot be reached, or a program of hanji is missing | That of the spec `window` for a window without a holder |
| On macOS the holder that runs is of a version that does not know the quick shell | `이전 버전의 터미널이 아직 돌고 있어요. hanji를 종료하고 다시 열어 주세요` |
| On Windows the holder that runs is of such a version | That of the spec `windows` |
| Another build was put in the place of hanji since hanji was started | `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요` |

#### Scenario: The shell cannot be started

- **WHEN** the person presses the key, and the start of the shell ends with `no-terminal`, `no-memory`, `shell-not-started`, `start-timed-out` or `folder-missing`
- **THEN** the quick terminal shows the text for that result and the button `다시 시도`, and the main window shows no notice for it

#### Scenario: The person tries again

- **GIVEN** a quick terminal that shows the text for `no-terminal`, and a holder that can start a terminal again
- **WHEN** the person presses `다시 시도`
- **THEN** the quick shell runs in the quick terminal

#### Scenario: The holder cannot be reached

- **WHEN** the person presses the key, and the reaching of the holder ends with `holder-not-started`, `holder-switched-off`, `version-not-common` or `too-many-viewers`
- **THEN** the quick terminal shows the text that the spec `window` has for that result and the button `다시 시도`, and the main window shows no notice for it

#### Scenario: A program of hanji is missing

- **WHEN** the person presses the key for the first time while no `hanji-app` stands beside `hanji`, or in another run while no holder runs and `hanji-holder` is missing there
- **THEN** the quick terminal shows `앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요` and the button `다시 시도`

#### Scenario: The holder of before runs on

- **GIVEN** a holder on macOS that speaks the version 4 of the protocol and no newer one, and that no newer holder replaced
- **WHEN** the person presses the key
- **THEN** the quick terminal shows `이전 버전의 터미널이 아직 돌고 있어요. hanji를 종료하고 다시 열어 주세요` and the button `다시 시도`, the main window shows no notice for it, and its tabs are as before

#### Scenario: hanji was updated while it runs

- **GIVEN** hanji in which the key was not pressed since it was started, and another build that was put in its place since
- **WHEN** the person presses the key
- **THEN** the quick terminal shows `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요` and the button `다시 시도`, and the main window shows its tabs as before

### Requirement: The quick terminal shows a lost holder

When the connection to the holder breaks, the quick terminal does what the requirement "A lost holder is shown" of the spec `window` says of the window: it says so in the notice of that requirement while it tries to attach again, and it shows the reason with the button `다시 시도` when no further try can help.

#### Scenario: The connection breaks while the quick terminal is shown

- **GIVEN** a quick terminal that is shown with its shell
- **WHEN** the connection to the holder breaks
- **THEN** its rows become faint, no cursor is drawn, and it shows the notice `터미널과 연결이 끊겼어요. 다시 연결하고 있어요`

#### Scenario: The connection of the quick terminal comes back

- **GIVEN** the quick terminal of the scenario before, and a holder that still has the quick shell
- **WHEN** the holder can be reached again
- **THEN** the quick terminal shows the present rows of the same shell within 2 seconds, and the notice is gone

#### Scenario: No further try can help

- **GIVEN** a quick terminal that lost its connection to the holder
- **WHEN** the next try to attach gives `holder-switched-off`, `version-not-common` or `too-many-viewers`
- **THEN** the quick terminal shows the text that the spec `window` has for that result and the button `다시 시도` in the place of its rows

### Requirement: The quick terminal is no tab

The quick shell is in no list of the tabs, and what counts tabs does not count it.

#### Scenario: The agent list

- **GIVEN** two tabs and a quick shell that runs
- **WHEN** the main window is shown
- **THEN** the agent list has two rows

#### Scenario: The last tab is closed

- **GIVEN** one tab and a quick shell that runs
- **WHEN** the person closes the tab
- **THEN** the main window shows what it shows without a tab, and the quick shell runs on

### Requirement: The quick terminal calls for nobody

What a program in the quick terminal reports and rings gives no notification, no mark on the icon of hanji and no sentence for a screen reader.

#### Scenario: An agent in the quick terminal waits

- **GIVEN** a hidden quick terminal in which an agent works
- **WHEN** the agent reports `blocked` and rings the bell
- **THEN** no notification appears, no sentence is spoken, and the icon of hanji has the mark that it had before

### Requirement: The settings of the terminals hold in the quick terminal

The fonts, the size of the text, the colours, the brightness of bold text, the opacity, the shape and the blinking of the cursor, the copying of a selection and the meaning of the Option key are in the quick terminal those of the configuration in force. The option `start-maximised` acts on the main window alone, and the quick terminal has the size of its own options whatever that one says.

The main window and the quick terminal read the same files: the quick terminal when its `hanji-app` starts, and both of them each time one of them reads the files again. When the files do not work at the start of that `hanji-app`, the quick terminal does what the main window does at a start with such files, as the spec `lisp` says. While the main window uses the default configuration, by the item of the menu or by the argument that the spec `lisp` names, the quick terminal uses it too.

#### Scenario: The options of the terminals

- **GIVEN** a file of lines that holds beside the key `set font-families Menlo`, `set font-size 18`, `set bright-bold on`, `set opacity 0.8`, `set terminal-background #102030`, `set cursor-shape bar`, `set cursor-blink on`, `set copy-on-select off` and `set option-key characters`
- **WHEN** the person on macOS presses the key, a program in the quick terminal writes a bold word in the named colour 1, and the person selects a word and types a letter with Option
- **THEN** the quick terminal draws its text in Menlo at 18 points on `#102030` at 0.8 and the bold word in the named colour 9, with a bar that blinks as the cursor, the clipboard is as before, and the shell gets the character that macOS gives for that key

#### Scenario: The configuration changes while the quick terminal is shown

- **GIVEN** a quick terminal that is shown
- **WHEN** a configuration with another size of the text comes into force
- **THEN** the quick terminal draws its text at that size

#### Scenario: The files are read again

- **GIVEN** a main window and a quick terminal that both draw their text at 14 points
- **WHEN** the person saves the file of lines with `set font-size 18`, and in two further runs a command calls `(reload-configuration)` right after such a save, once in the main window and once in the quick terminal
- **THEN** the main window and the quick terminal both draw their text at 18 points each time

#### Scenario: The files were broken before the first press

- **GIVEN** a configuration with a text of 18 points that came into force when hanji was started, and an `init.scm` that was saved since with a `)` missing
- **WHEN** the person presses the key for the first time
- **THEN** the quick terminal draws its text at 18 points, and shows the failure with its file and its line

#### Scenario: The default configuration is chosen

- **GIVEN** a file of lines that holds beside the key `set font-size 18`, and a quick terminal that draws its text at 18 points
- **WHEN** the person chooses the item of the menu that puts the default configuration into force, and later the same item again
- **THEN** the main window and the quick terminal both draw their text at the size of the default configuration, and after the second choice both at 18 points

#### Scenario: The maximised start is on

- **GIVEN** a file of lines that holds beside the key `set start-maximised on`, and a screen of which 1,600 by 1,000 points are free
- **WHEN** hanji is started, and the person presses the key
- **THEN** the main window fills the screen, and the quick terminal is 1,600 points wide and 400 high

### Requirement: The quick terminal draws the terminal alone

The quick terminal draws one terminal over its whole room, and no part of the configuration.

#### Scenario: The person has a window part of their own

- **GIVEN** an `init.scm` whose part `:window` holds the agent list, the tab bar and a text `안녕`
- **WHEN** the person presses the key
- **THEN** the quick terminal shows the terminal alone, over its whole room

### Requirement: The keys of a terminal work in the quick terminal

A key does in the quick terminal what it does in the main window while a drawer has the keyboard, as far as it acts on the terminal with the keyboard: copying, pasting, finding, the size of the text, and each key that the configuration binds to a command on that terminal. The size of the text that a key gives holds in the quick terminal alone.

#### Scenario: Copying and pasting

- **GIVEN** a quick terminal with the word `ls` selected
- **WHEN** the person presses `cmd+c` and then `cmd+v`
- **THEN** the clipboard holds `ls`, and the quick shell gets `ls` as a paste

#### Scenario: Several lines are pasted

- **GIVEN** a clipboard with two lines, and a program in the quick terminal that did not ask for the marking of a paste
- **WHEN** the person presses `cmd+v`
- **THEN** the question on several lines is shown in the quick terminal, and the program gets nothing before it is answered

#### Scenario: A word is looked for

- **WHEN** the person presses `cmd+f` in the quick terminal and types `error`
- **THEN** the find bar stands over the first rows of the quick terminal, with its matches there

#### Scenario: The text is made larger

- **GIVEN** a main window and a quick terminal that both draw their text at 14 points
- **WHEN** the person presses `cmd+=` in the quick terminal
- **THEN** the quick terminal draws its text at 15 points, and the main window at 14

#### Scenario: A command of the person that scrolls

- **GIVEN** an `init.scm` that defines a command that calls `(scroll-to :start)`, and binds `cmd+up` to it
- **WHEN** the person presses `cmd+up` in the quick terminal
- **THEN** the quick terminal shows the first rows of its history

### Requirement: The mouse works in the quick terminal

The mouse does in the quick terminal what the spec `window` says of it for the terminal of a tab: it selects text, its wheel scrolls, a click with Command opens a link, and a program that asked for the mouse gets its events. On Windows the keys Control and Shift stand for Command there too.

#### Scenario: Each use of the mouse

- **GIVEN** a quick terminal whose history has 100 rows, and whose screen holds the word `done` and the address `https://example.org/a`
- **WHEN** the person double-clicks the word, clicks the address with Command held, turns the wheel three rows up and back down, and then starts a program that sets the modes 1000 and 1006 and clicks in column 2 of row 3
- **THEN** the word is selected, the address is opened, the quick terminal shows its history three rows higher and then its last rows, and the program gets `CSI < 0;2;3 M` and `CSI < 0;2;3 m`

### Requirement: A key for the main window does nothing from the quick terminal

A key whose act is on the main window or on a part of it, such as a tab, a drawer or the settings, changes nothing while the quick terminal has the keyboard, and no program gets it. The quick terminal shows the notice `빠른 터미널에서는 할 수 없어요. 탭이 있는 창에서 해 주세요` for each such key, also for one whose command ends without a word in a main window that has no tab.

#### Scenario: The key of a new tab

- **WHEN** the person presses `cmd+t` in the quick terminal
- **THEN** no tab opens, the quick shell gets no byte, and the quick terminal shows the notice

#### Scenario: The keys of the drawer and of the settings

- **GIVEN** a main window that shows a tab with a closed drawer
- **WHEN** the person presses `cmd+j` and then `cmd+,` in the quick terminal
- **THEN** the drawer stays closed, no settings open in either window, the quick shell gets no byte, and the quick terminal shows the notice after each of the two keys

#### Scenario: The key to minimise

- **GIVEN** a main window that is open, and a quick terminal with the keyboard
- **WHEN** the person presses `cmd+m`
- **THEN** the main window and the quick terminal stay as they are, the quick shell gets no byte, and the quick terminal shows the notice

### Requirement: A key for the whole of hanji works in the quick terminal

A key that acts on the whole of hanji does in the quick terminal what it does in the main window. So `cmd+q` quits hanji, and the quick shell and the programs of the tabs live on in the holder. The app in front is not touched.

#### Scenario: hanji is quit from the quick terminal

- **GIVEN** a tab whose agent works, and a quick terminal over another app, with the keyboard and a shell that runs `sleep 1000`
- **WHEN** the person presses `cmd+q`
- **THEN** hanji ends with its two windows and without a question, the agent and `sleep 1000` run on in the holder, and the other app runs on and gets no key

### Requirement: The key to close hides the quick terminal

`cmd+w` in the quick terminal hides it as a press of its key does, and so does Alt with F4 on Windows. hanji and the quick shell run on.

#### Scenario: A command runs in the quick shell

- **GIVEN** a quick shell that runs `sleep 1000`, and a tab in the main window
- **WHEN** the person presses `cmd+w` in the quick terminal, and then the key
- **THEN** the quick terminal is hidden first and then shown with `sleep 1000` still running, and the tab was not closed

#### Scenario: Alt and F4 on Windows

- **GIVEN** a quick terminal on Windows with the keyboard, and a main window that is open
- **WHEN** the person presses Alt and F4
- **THEN** the quick terminal is hidden, `hanji.exe` runs on, and the main window stays open

### Requirement: The quick terminal can have a key of hanji alone

`toggle-quick-terminal` is a command. Bound to a key without `global:`, it shows and hides the quick terminal as a key of the quick terminal does, while the main window or the quick terminal has the keyboard, and other apps keep that key.

#### Scenario: The key is pressed in hanji

- **GIVEN** a file of lines that holds `bind cmd+k toggle-quick-terminal` alone, and a main window with the keyboard
- **WHEN** the person presses `cmd+k` twice
- **THEN** the quick terminal is shown with the keyboard after the first press and hidden after the second, and the main window then has the keyboard

#### Scenario: The key is pressed in another app

- **GIVEN** the same file of lines, and another app with the keyboard
- **WHEN** the person presses `cmd+k`
- **THEN** that app gets the key, and the quick terminal stays hidden

### Requirement: An input method composes in the quick terminal

What the person types in the quick terminal goes through the input method in use as in the main window, from the first key on after the quick terminal was shown.

#### Scenario: Hangul as the first keys

- **GIVEN** a Korean input method with Hangul on, and another app with the keyboard
- **WHEN** the person presses the key, and types the keys of `한` and Enter
- **THEN** the quick shell gets `한` and then Enter

#### Scenario: The quick terminal is hidden during a composition

- **GIVEN** a quick terminal in which `한` is composed and not confirmed
- **WHEN** the person presses the key
- **THEN** the quick shell gets `한` once, and the app of before gets no part of it

### Requirement: No key is taken from the other apps until the person sets one

The default configuration binds no key with `global:`, and the service of macOS ships without a key. hanji writes no key into the settings of macOS and takes none out of them, also after a new build was put in the place of `Hanji.app`. Without a key of the quick terminal hanji takes no key from another app.

#### Scenario: The configuration that hanji ships

- **GIVEN** hanji without a configuration of the person, and another app with the keyboard
- **WHEN** the person presses there Option and Space, Control and the backtick, and Control, Option and Enter, each in turn
- **THEN** that app gets each of them, and no window of hanji comes into view

#### Scenario: The service as it ships

- **WHEN** the property list of `hanji-service` in `Hanji.app` is read
- **THEN** it offers one service, and names no key for it

#### Scenario: The settings after a start

- **GIVEN** a Mac whose settings hold no key for the service, and another one whose settings hold a key for it
- **WHEN** a new build is put in the place of `Hanji.app` and opened
- **THEN** the settings of the first hold no key for the service, and those of the other hold the same key as before

#### Scenario: No key with `global:`

- **WHEN** hanji is started without a configuration of the person, and in another run with a file of lines that holds `bind cmd+k toggle-quick-terminal` alone
- **THEN** hanji asks the system for no key each time

### Requirement: hanji holds the keys of the configuration in force

On Windows hanji holds the keys of the quick terminal that the configuration in force binds, and no other one. When another configuration comes into force, it takes and gives back the keys that differ, and leaves the quick terminal shown or hidden as it is.

#### Scenario: Another key is saved

- **GIVEN** hanji that holds the key, and another app with the keyboard
- **WHEN** a configuration with `global:f5` in the place of the key comes into force, and the person presses the key and then F5
- **THEN** the other app gets the first, and the quick terminal is shown at the second

#### Scenario: Two keys

- **GIVEN** a file of lines that binds `global:f5` and `global:ctrl+opt+enter` to `toggle-quick-terminal`
- **WHEN** the person presses F5 and then the other key
- **THEN** the quick terminal is shown after the first and hidden after the second

#### Scenario: A configuration that fails

- **GIVEN** hanji that holds the key
- **WHEN** the person saves an `init.scm` with a `)` missing, and presses the key
- **THEN** the quick terminal is shown

#### Scenario: The person takes the key away

- **GIVEN** a quick terminal that is shown
- **WHEN** a configuration without a key of the quick terminal comes into force
- **THEN** the quick terminal stays shown, and `cmd+w` in it hides it

### Requirement: The key holds while hanji runs

The key shows the quick terminal from the first configuration that came into force until the window program of hanji ends. While hanji does not run, a press shows nothing and starts no `hanji`. The program in front gets the key then on Windows, and no program gets it on macOS.

#### Scenario: The key is pressed right after the start

- **WHEN** the person presses the key as soon as the main window shows its tabs
- **THEN** the quick terminal is shown

#### Scenario: The main window is closed on macOS

- **GIVEN** hanji on macOS whose main window was closed
- **WHEN** the person presses the key in another app
- **THEN** the quick terminal is shown, and the main window stays closed

#### Scenario: The main window is closed on Windows

- **GIVEN** the option `quick-terminal-autohide` with the value `off`, and a quick terminal that is shown on Windows
- **WHEN** the person closes the main window, and then presses the key in another program
- **THEN** the quick terminal goes with the main window, `hanji.exe` ends, that program gets the key, and the quick shell lives on in the holder

#### Scenario: hanji is quit

- **WHEN** hanji is quit, and the person presses the key in another app
- **THEN** hanji does not start, and that app gets the key on Windows and does not get it on macOS

#### Scenario: hanji is quit on macOS

- **GIVEN** a Mac on which hanji was quit
- **WHEN** the person presses the key in another app
- **THEN** no window comes into view, that app stays the active one, and 5 s later neither `hanji` nor `hanji-service` runs

### Requirement: A key that hanji could not take is told

When Windows does not give hanji a key of the quick terminal, the main window shows a notice for as long as that lasts, and each other key that hanji got works. hanji asks for the key again each time the main window gets the keyboard. After the text of the notice stands the key as the configuration writes it. hanji tells what Windows refuses and nothing else: a program that acts on the same keys without holding them, such as one that reads the events of the keyboard, gives no notice.

| Why | Text |
| --- | --- |
| Windows says that another program holds the key | `다른 프로그램이 이 키를 쓰고 있어요. 다른 키로 바꿔 주세요: <key>` |
| Every other reason | `이 키로는 빠른 터미널을 열 수 없어요. 다른 키로 바꿔 주세요: <key>` |

#### Scenario: Another program holds the key

- **GIVEN** another program that holds the keys of `ctrl+opt+enter` for itself
- **WHEN** hanji is started
- **THEN** the main window shows `다른 프로그램이 이 키를 쓰고 있어요. 다른 키로 바꿔 주세요: global:ctrl+opt+enter`

#### Scenario: The modifiers are written in another order

- **GIVEN** the other program of the scenario before, and a file of lines that holds `bind global:opt+ctrl+enter toggle-quick-terminal`
- **WHEN** hanji is started
- **THEN** the main window shows `다른 프로그램이 이 키를 쓰고 있어요. 다른 키로 바꿔 주세요: global:opt+ctrl+enter`

#### Scenario: Another program reads the events of the keyboard

- **GIVEN** another program that holds no key, reads the events of the keyboard and acts on Enter with Control and Option
- **WHEN** hanji is started, and the person presses the key
- **THEN** the quick terminal is shown, and the main window shows no notice for the key

#### Scenario: One of two keys is refused

- **GIVEN** another program that holds F5 for itself, and a file of lines that binds `global:f5` and `global:ctrl+opt+enter` to `toggle-quick-terminal`
- **WHEN** the person presses the second key
- **THEN** the quick terminal is shown, and the notice in the main window names `global:f5` alone

#### Scenario: The other program ends

- **GIVEN** the notice of the scenario "Another program holds the key"
- **WHEN** the other program ends, and the person goes to another app and back to the main window
- **THEN** the notice is gone, and the key shows the quick terminal

#### Scenario: A second hanji on Windows

- **GIVEN** `hanji.exe` that holds the key
- **WHEN** `hanji.exe` is started a second time, and the person presses the key
- **THEN** the second main window shows the notice for a key that another program holds, and the quick terminal of the first `hanji.exe` is shown

#### Scenario: A key without a form on Windows

- **WHEN** hanji runs on Windows with a file of lines that holds `bind global:cmd+opt+k toggle-quick-terminal`
- **THEN** the main window shows `이 키로는 빠른 터미널을 열 수 없어요. 다른 키로 바꿔 주세요: global:cmd+opt+k`

### Requirement: The key is found by its Latin letter in every input source

A key of the quick terminal with a letter, a digit or a sign is the key that gives this letter, digit or sign by the rule of the spec `window` for a shortcut, with the input source or the layout that is in use at the press.

#### Scenario: The input source is Korean

- **GIVEN** a file of lines that binds `global:ctrl+opt+t` to `toggle-quick-terminal`, and another app with the keyboard
- **WHEN** the input source is Korean, and the person presses the key `ㅅ` with Control and Option
- **THEN** the quick terminal is shown

#### Scenario: The layout changes

- **GIVEN** the same file of lines, a hidden quick terminal, and the layouts U.S. and Dvorak
- **WHEN** the person changes from U.S. to Dvorak, and presses with Control and Option the key that gives `t` in U.S. and then the one that gives `t` in Dvorak
- **THEN** the quick terminal is hidden after the first press and shown after the second

#### Scenario: A digit and a sign in Korean

- **GIVEN** a file of lines that binds `global:ctrl+opt+2` and ``global:ctrl+opt+` `` to `toggle-quick-terminal`, and another app with the keyboard
- **WHEN** the input source is Korean, and the person presses with Control and Option the key `2` and then the key of the backtick
- **THEN** the quick terminal is shown after the first press and hidden after the second

### Requirement: The key needs no permission of macOS

The key shows the quick terminal without a permission of the person: macOS asks nothing for it, and hanji stands neither in the list `손쉬운 사용` nor in the list `입력 모니터링` of its settings because of it.

#### Scenario: The first key on a new Mac

- **GIVEN** a Mac on which hanji got no permission
- **WHEN** the person gives the service the key in the settings of macOS and presses it in another app
- **THEN** the quick terminal is shown, macOS asked nothing, and neither list holds hanji

### Requirement: The quick terminal runs beside the main window

The quick terminal has a `hanji-app` of its own, which the first press starts, and which ends within 1 s when hanji ends. On macOS the first press outside hanji starts `hanji-service` too. No program runs for the quick terminal before that press. When its `hanji-app` ends in another way, the quick terminal is hidden, the main window stays as it is, and the next press starts it again and shows the same quick shell.

#### Scenario: The programs before the first press

- **GIVEN** a configuration that holds the key, which was not pressed since hanji was started
- **WHEN** the programs of hanji are listed
- **THEN** they are one window program, one `hanji-app` and one `hanji-holder`

#### Scenario: After the first press

- **WHEN** the person presses the key in another app for the first time since hanji was started, and presses it again
- **THEN** one window program, two `hanji-app` and one `hanji-holder` run after each of the two presses, and on macOS one `hanji-service`

#### Scenario: The program of the quick terminal fails

- **GIVEN** a quick terminal that is shown, and a main window with tabs
- **WHEN** the `hanji-app` of the quick terminal is ended from outside, and the person presses the key
- **THEN** the quick terminal is hidden first and then shown with the same shell, and the main window shows its tabs all the time

#### Scenario: hanji is quit

- **WHEN** hanji is quit while the quick terminal is shown
- **THEN** both `hanji-app` end within 1 s, and the quick shell lives on in the holder

#### Scenario: hanji is ended while the quick terminal is hidden

- **GIVEN** a quick terminal that was shown and hidden again
- **WHEN** `hanji` is ended from outside
- **THEN** both `hanji-app` end within 1 s

### Requirement: On macOS the key belongs to a service of macOS

`Hanji.app` offers macOS one service with the name `hanji 빠른 터미널 열기`. On macOS a key of the quick terminal is the key that the person gave to this service in the settings of macOS, and a key that a configuration binds with `global:` is none: it works in the windows of hanji alone, as the spec `lisp` says. A press of the key in an app with the menu `서비스`, and a choice of the service in that menu, do what this spec says of a press of the key. An app without that menu keeps the key.

#### Scenario: The service is there after the first start

- **GIVEN** a Mac on which `Hanji.app` was installed and not opened yet
- **WHEN** the person opens it
- **THEN** the services of macOS hold `hanji 빠른 터미널 열기` once, and it is switched on

#### Scenario: The key is pressed in another app

- **GIVEN** another app with the menu `서비스` and with the keyboard in a text field
- **WHEN** the person presses the key, types `ls`, and presses the key again
- **THEN** the quick terminal is shown with the keyboard after the first press, its shell gets `ls`, and it is hidden after the second

#### Scenario: The service is chosen in the menu

- **WHEN** the person chooses `hanji 빠른 터미널 열기` in the menu `서비스` of another app
- **THEN** the quick terminal is shown with the keyboard

#### Scenario: The service is chosen while the quick terminal is shown

- **GIVEN** a quick terminal that is shown over another app without the keyboard, and in another run with it
- **WHEN** the person chooses the service in the menu `서비스` of that app
- **THEN** the quick terminal gets the keyboard in the first run and is hidden in the other

#### Scenario: An app without the menu

- **GIVEN** another app whose menu bar holds no menu `서비스`
- **WHEN** the person presses the key there
- **THEN** that app gets the key, and the quick terminal stays hidden

#### Scenario: The same key with `global:`

- **GIVEN** a file of lines that holds `bind global:ctrl+opt+k toggle-quick-terminal`, and a service without a key
- **WHEN** the person presses that key in another app on macOS
- **THEN** that app gets the key, and the quick terminal stays hidden

### Requirement: hanji takes the key of the service while it has the keyboard

While hanji on macOS is the active app, or the quick terminal has the keyboard, the key that the settings of macOS hold for the service at the moment of the press is a press of the key of the quick terminal. It comes before a question, a field and a binding of the configuration, and no program gets it. When a key was pressed before the quick terminal got the keyboard, no program gets its repetitions or its release.

#### Scenario: The configuration binds the same key

- **GIVEN** a file of lines that holds `bind ctrl+opt+enter new-tab`, and a main window on macOS with the keyboard
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown, no tab opens, and the program of the tab gets no byte

#### Scenario: A question is open

- **GIVEN** a main window on macOS that asks whether to close a tab
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown, and the question is still open

#### Scenario: A field has the keyboard

- **GIVEN** a main window on macOS whose find bar has the keyboard and holds `error`
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown, and the find bar holds `error`

#### Scenario: No window of hanji has the keyboard

- **GIVEN** hanji that is the active app on macOS, with its main window in the Dock
- **WHEN** the person presses the key
- **THEN** the quick terminal is shown

#### Scenario: The key is still held when the quick terminal comes

- **GIVEN** another app that is active, and Control, Option and K as the key of the service
- **WHEN** the person presses the key, lets go of Control and Option, and holds K until the keyboard repeats it
- **THEN** the quick terminal is shown, and the quick shell gets no byte

#### Scenario: The key is changed while hanji runs

- **GIVEN** a quick terminal on macOS with the keyboard, and the key in the settings of macOS
- **WHEN** the person gives the service Control, Option and K there, and presses in the quick terminal the key of before and then the new one
- **THEN** the quick shell gets the first, and the quick terminal is hidden at the second

### Requirement: A key with `global:` is told on macOS

While the configuration in force on macOS binds a key with `global:` and the service has no key, the main window, and not the quick terminal, shows the notice `맥에서는 이 키를 시스템 설정의 키보드 단축키 → 서비스에서 정해 주세요: <key>`, with each such key as the configuration writes it. hanji looks for the key of the service when such a configuration comes into force and each time the main window gets the keyboard. It shows no other notice for a key with `global:`.

#### Scenario: Two keys

- **GIVEN** a service without a key
- **WHEN** hanji is started on macOS with a file of lines that binds `global:f5` and `global:opt+ctrl+enter` to `toggle-quick-terminal`, and the person opens the quick terminal from the menu `서비스` of another app
- **THEN** the one notice of the main window is `맥에서는 이 키를 시스템 설정의 키보드 단축키 → 서비스에서 정해 주세요: global:f5, global:opt+ctrl+enter`, and the quick terminal shows none

#### Scenario: The line is added

- **GIVEN** hanji that runs on macOS without a key with `global:`, and a service without a key
- **WHEN** the person saves a file of lines with `bind global:f5 toggle-quick-terminal`
- **THEN** the main window shows the notice for `global:f5`

#### Scenario: The person gives the service a key

- **GIVEN** the notice of the scenario before
- **WHEN** the person gives the service a key in the settings of macOS, and goes back to the main window
- **THEN** the notice is gone

#### Scenario: The service has a key at the start

- **GIVEN** a service with a key
- **WHEN** hanji is started on macOS with a file of lines that holds `bind global:f5 toggle-quick-terminal`
- **THEN** the main window shows no notice for `global:f5`

#### Scenario: The person takes the key of the service away

- **GIVEN** the main window of the scenario before
- **WHEN** the person takes the key away from the service in the settings of macOS, and goes back to the main window
- **THEN** the main window shows the notice for `global:f5`

#### Scenario: The line is taken away

- **GIVEN** the notice of the scenario "Two keys"
- **WHEN** the person saves the file without the two lines
- **THEN** the notice is gone

### Requirement: `hanji-service` runs from the first press until hanji ends

macOS starts `hanji-service` at the first press outside hanji, and it runs until `hanji` ends. It has no window, no icon in the Dock and no menu. It ends within 1 s after `hanji` ended, also when `hanji` was ended from outside. When it alone was ended, the next press outside hanji starts it again. When it is started while no `hanji` runs, it ends after the press and starts nothing.

#### Scenario: hanji is ended from outside

- **GIVEN** `hanji-service` that a press started
- **WHEN** `hanji` is ended with `kill -9`, and in another run is quit
- **THEN** `hanji-service` ends within 1 s each time

#### Scenario: The program is ended alone

- **GIVEN** `hanji` that runs, and `hanji-service` that a press started and that was ended with `kill -9`
- **WHEN** the person presses the key in another app
- **THEN** that press shows the quick terminal, and `hanji-service` runs again

#### Scenario: A press from another app

- **GIVEN** `hanji` that runs, no `hanji-service`, and another app that is active
- **WHEN** the person presses the key for the first time
- **THEN** `hanji-service` runs, that app stays the active one with its menu bar, and neither a window nor an icon of `hanji-service` is there
