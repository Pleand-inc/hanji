## Purpose

From any app one key shows a window of hanji with one shell at an edge of the screen, and the same key hides it. This spec says when that window is shown and hidden, where it stands, what its shell is, and what the person sees when the key cannot be taken. It holds on macOS and on Windows, and a requirement or a scenario that names one of the two holds there alone.

The words of this spec:

- The quick terminal is that window.
- The quick shell is the shell in it.
- A key of the quick terminal is, on Windows, a key that a configuration binds to `toggle-quick-terminal` with `global:` before it, written as the spec `lisp` says, and, on macOS, the key that the person gave to the service of hanji in the settings of macOS.
- The main window is the window with the tabs.
- The app of before is the app that had the keyboard when the quick terminal got it. It can be hanji itself with its main window.

In each scenario that names no other key, "the key" is Control, Option and Enter: on Windows the file of lines holds `bind global:ctrl+opt+enter toggle-quick-terminal`, and on macOS the person gave that key to the service. Where a scenario names a line with `global:` and holds on macOS too, the person gave the key of that line to the service there. How the holder keeps the quick shell is in the spec `holder`.

## ADDED Requirements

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

## MODIFIED Requirements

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
