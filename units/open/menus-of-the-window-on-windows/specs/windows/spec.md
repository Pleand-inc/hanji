## ADDED Requirements

### Requirement: The menu of the window holds the menus of the app on Windows

The menu of the window is the one that Windows opens on a click on the icon in the title bar, on a secondary click on the title bar and on Alt with Space. Below the items of Windows it holds a line and then the menus that the app gives, each under its name, in the order of the app. Each of them holds the items and the lines between them in the order of the app, with a check mark at an item that the app marks, and grey where the app turns an item off. An `&` in a name or in the text of an item is shown as it is. The window has no menu bar.

#### Scenario: The menus of hanji

- **WHEN** hanji runs with its default configuration, and the person presses Alt with Space
- **THEN** the menu of the window ends with a line, `hanji`, `편집`, `보기` and `윈도우`, below the item of Windows that closes the window
- **AND** `편집` holds `복사`, `붙여넣기`, `찾기`, a line and `이모지 및 기호`

#### Scenario: Items in their states

- **WHEN** the app of a test gives a menu `R&D` with an item `A&B` that has a check mark, a line and an item that is turned off
- **THEN** the name of the menu is shown as `R&D` and the first item as `A&B` with a check mark, and the last item is grey

#### Scenario: The title bar

- **WHEN** the person clicks the title bar with the secondary button, and in another case the icon in it with the primary one
- **THEN** each time the menu that opens ends with the menus of the app

### Requirement: An item of the menus names its key as Windows writes it

An item whose key the app gives shows behind its text the keys that a person presses for it on Windows, as the requirement on the keys of `cmd` counts them: the names `Ctrl`, `Alt` and `Shift` of those that are held, in this order, and the key, a letter in its upper case, with `+` between them. An item without a key, and one whose key has no keys on Windows, shows none.

#### Scenario: The keys of hanji

- **WHEN** the configuration binds no key of an item, and the person opens `편집` and `보기` in the menu of the window
- **THEN** `복사` shows `Ctrl+Shift+C`, `글자 크게` shows `Ctrl+Shift+=`, and `이모지 및 기호`, whose key is `cmd+ctrl+space`, shows none

#### Scenario: The keys that are held

- **WHEN** the app of a test gives items with the keys `cmd+shift+]`, `opt+b`, `ctrl+opt+x`, `ctrl+space` and `cmd+opt+w`, and one without a key
- **THEN** the items show `Ctrl+Alt+Shift+]`, `Alt+B`, `Ctrl+Alt+X`, `Ctrl+Space`, and the last two none

### Requirement: A chosen item of the menus runs on Windows

When the person chooses an item of a menu of the app, `hanji.exe` tells the app that item, and the app does what the spec `window` says of it. An item of Windows does in the window of hanji what it does in each window, and the app is told of no chosen item.

#### Scenario: Pasting from the menu

- **WHEN** the clipboard holds `from-the-menu`, and the person opens the menu of the window with Alt and Space and chooses `붙여넣기` in `편집` with the arrows and Enter
- **THEN** the row of the prompt holds `from-the-menu`

#### Scenario: An item of Windows

- **WHEN** the person chooses the item of Windows that minimises the window
- **THEN** the window is minimised, and the app is told of no chosen item

### Requirement: The menus of the window follow the app

When the app gives other menus, the menu of the window holds them in place of the earlier ones when it opens the next time. A menu of the window that is open then stays open as it is.

#### Scenario: The default configuration is chosen

- **WHEN** the person chooses `기본 설정 사용` in the menu of the window and opens `hanji` there again
- **THEN** the item has a check mark, and the menu of the window holds each menu of hanji once

#### Scenario: Other menus under an open menu

- **WHEN** the menu of the window is open, and the app of a test gives other menus
- **THEN** the open menu holds the earlier ones until it ends, and the next one holds the other ones alone

### Requirement: The item for the emoji opens the emoji panel of Windows

On the order to list the emoji, `hanji.exe` strikes the Windows key with the period, the keys on which Windows opens its emoji panel.

#### Scenario: The item is chosen

- **WHEN** the app of a test orders that the emoji are listed
- **THEN** the period goes down and up while the Windows key is held, and no key is held after it

## MODIFIED Requirements

### Requirement: The window program of Windows speaks the messages of the window program of macOS

`hanji.exe` starts the `hanji-app.exe` that stands beside it and reads each message that the window program of macOS reads. It answers the messages that a picture waits for: it tells the room of the window, the measures of the fonts that it was told to use, and each picture that it drew. A message of a kind that it does not act on yet is read whole and passed over. When one of the two programs ends, the other ends within 1 s, as the spec `window` says of macOS. When no `hanji-app.exe` stands beside `hanji.exe`, the window says so in the words that the window program of macOS has for a missing file.

#### Scenario: The first pictures

- **WHEN** `hanji.exe` is started while a folder of the `PATH` holds another `hanji-app.exe`, and the program of the tab then writes a line
- **THEN** the app that runs is the file beside `hanji.exe`, it is told the room and the measures of the fonts, and it is told of the first picture and of the picture with the line that each was drawn

#### Scenario: A message that is not acted on yet

- **WHEN** `hanji-app.exe` sends a message of a kind that this window program does not act on, such as the one with the elements for a screen reader and the one with the text that a screen reader says, and a picture after it
- **THEN** the window program draws that picture

#### Scenario: One of the two ends

- **WHEN** `hanji-app.exe` is ended from outside while the window shows a tab, and in another start `hanji.exe` is ended from outside
- **THEN** each time the other of the two ends within 1 s, and the holder and the program of the tab run on

#### Scenario: A missing app

- **WHEN** `hanji.exe` is started and no `hanji-app.exe` stands beside it
- **THEN** the window shows the words that the window program of macOS shows when a file of the app is missing

### Requirement: The keys of the modifiers are told on Windows

`hanji.exe` tells each press and each release of Shift, of Control and of Alt as the key of a modifier, with the bits that hold after it, counted as the requirement on the keys of `cmd` counts them. When the window stops being active, or a menu opens over it, while one of them is held, `hanji.exe` tells that none is held.

#### Scenario: Control, then Shift

- **WHEN** the person presses Control, then Shift beside it, and releases both
- **THEN** `hanji-app.exe` is told of four keys of modifiers: the first with the bit of control alone, the second with the bit of `cmd` alone, and the last with none of the four bits

#### Scenario: Alt

- **WHEN** the person presses and releases Alt
- **THEN** `hanji-app.exe` is told of two keys of modifiers, the first with the bit of option alone and the second with none

#### Scenario: Alt beside the two

- **WHEN** the person holds Control and Shift, and presses and releases Alt
- **THEN** `hanji-app.exe` is told of the press with the bits of `cmd` and of shift, and of the release with the bit of `cmd` alone

#### Scenario: A release in another window

- **WHEN** the person holds Control and Shift, a window of another program becomes active, and the two keys are released there
- **THEN** `hanji-app.exe` was told, when the window stopped being active, of a key of a modifier with none of the four bits

#### Scenario: The Alt that opened the menu of the window

- **WHEN** the person opens the menu of the window with Alt and Space, releases both, and leaves it with Escape
- **THEN** the last key of a modifier that `hanji-app.exe` was told of holds none of the four bits

#### Scenario: A link under the pointer

- **WHEN** the pointer is on an address in the text of the tab, and the person holds Control and Shift
- **THEN** the address is underlined while both are held, as the spec `window` says of the key Command

### Requirement: An open menu on Windows takes the keys

While a menu that the app ordered or the menu of the window is open, the keys that the person strikes go to the menu and are not told to the app.

#### Scenario: Keys under an open menu

- **WHEN** a menu of two items, a line and a third item is open, and the person strikes `a`, the down arrow three times and Return
- **THEN** the menu ends with the line 3, and the app is told no key and no text

#### Scenario: Keys under the open menu of the window

- **WHEN** the menu of the window is open, and the person strikes the arrows and Return on an item of the app
- **THEN** the app is told of that item, and of no key and no text

### Requirement: The window of Windows goes on under an open menu and under an open panel

While a menu that the app ordered, the menu of the window or the folder panel is open, the window program of Windows draws the pictures that the app sends and follows its orders.

#### Scenario: A picture under an open menu and under an open panel

- **WHEN** a menu that the app ordered is open, in another case the menu of the window, in a third the folder panel, and the app sends a picture
- **THEN** each time the app is told that the picture was drawn, and the menu or the panel is still open

#### Scenario: Another order under an open menu

- **WHEN** a menu is open, and the app orders that the fonts of one width are told
- **THEN** the app is told them while the menu is open
