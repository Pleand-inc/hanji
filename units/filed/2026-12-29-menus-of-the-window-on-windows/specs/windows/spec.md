## ADDED Requirements

### Requirement: The menu of the window holds the menus of the app on Windows

The menu of the window is the one that Windows opens on a click on the icon in the title bar, on a secondary click on the title bar and on Alt with Space. Below the items of Windows it holds a line and then the menus that the app gives, each under its name, in the order of the app. Each of them holds the items and the lines between them in the order of the app, with a check mark at an item that the app marks, and grey where the app turns an item off. An `&` in a name or in the text of an item is shown as it is. The window has no menu bar, and Alt that is pressed alone opens no menu.

#### Scenario: The menus of hanji

- **WHEN** hanji runs with its default configuration, and the person presses Alt with Space
- **THEN** the menu of the window ends with a line, `hanji`, `편집`, `보기` and `윈도우`, below the item of Windows that closes the window
- **AND** `편집` holds `복사`, `붙여넣기`, `찾기`, a line and `이모지 및 기호`, and the window has no menu bar

#### Scenario: Alt alone

- **WHEN** the person presses and releases Alt, and then strikes `a`
- **THEN** no menu is open, and `hanji-app.exe` is told of the text `a`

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
- **THEN** `복사` shows `Ctrl+Shift+C` behind its text, `글자 크게` shows `Ctrl+Shift+=`, and `이모지 및 기호`, whose key is `cmd+ctrl+space`, shows none

#### Scenario: The keys that are held

- **WHEN** the app of a test gives items with the keys `cmd+shift+]`, `opt+b`, `ctrl+opt+x`, `ctrl+space` and `cmd+opt+w`, and one without a key
- **THEN** the items show `Ctrl+Alt+Shift+]`, `Alt+B`, `Ctrl+Alt+X`, `Ctrl+Space`, and the last two none

### Requirement: A chosen item of the menus runs on Windows

When the person chooses an item of a menu of the app, `hanji.exe` tells the app that item, and the app does what the spec `window` says of it. A text that an input method has in work when the menu opens is told before the item. The item `윈도우 닫기` does what the item of Windows that closes the window does: the window and the app end, and the holder and the programs of the tabs go on. An item of Windows does in the window of hanji what it does in each window, and the app is told of no chosen item.

#### Scenario: Pasting from the menu

- **WHEN** the clipboard holds `from-the-menu`, and the person opens the menu of the window with Alt and Space and chooses `붙여넣기` in `편집` with the arrows and Enter
- **THEN** the row of the prompt holds `from-the-menu`

#### Scenario: Pasting from the menu after a syllable

- **WHEN** the clipboard holds `ab`, `한` is in work at the prompt, and the person chooses `붙여넣기` in the menu of the window
- **THEN** the row of the prompt holds `한ab`

#### Scenario: Closing from the menu

- **WHEN** `echo before-the-close` was typed with Enter, the person chooses `윈도우 닫기` in `윈도우`, and `hanji.exe` is started again for the same folder
- **THEN** `hanji.exe` and `hanji-app.exe` ended with the choice, the holder is the same process as before, and the window shows the line `before-the-close`

#### Scenario: An item of Windows

- **WHEN** the person chooses the item of Windows that minimises the window
- **THEN** the window is minimised, and the app is told of no chosen item

### Requirement: The menus of the window follow the app

When the app gives other menus, the menu of the window holds them in place of the earlier ones when it opens the next time. A menu of the window that is open then stays open as it is. Windows puts its own menu back before the other menus are written, so an item that another program added to the menu of the window goes with the earlier ones.

#### Scenario: The default configuration is chosen

- **WHEN** the person chooses `기본 설정 사용` in the menu of the window and opens `hanji` there again
- **THEN** the item has a check mark, and the menu of the window holds each menu of hanji once

#### Scenario: Other menus under an open menu

- **WHEN** the menu of the window is open, and the app of a test gives other menus
- **THEN** the open menu is still open and holds the earlier ones until it ends, and the next one holds the other ones alone

#### Scenario: An item of another program

- **WHEN** another program added an item to the menu of the window, and the app of a test gives menus after it
- **THEN** the menu of the window that opens next holds the items of Windows and the menus of the app, and not that item

### Requirement: The item for the emoji opens the emoji panel of Windows

On the order to list the emoji, `hanji.exe` strikes the Windows key with the period, the keys on which Windows opens its emoji panel. An emoji that Windows gives the window as a character of two halves is told to the app once, as one text.

#### Scenario: The item is chosen

- **WHEN** the app of a test orders that the emoji are listed
- **THEN** the period goes down and up while the Windows key is held, and no key is held after it

#### Scenario: An emoji of two halves

- **WHEN** Windows gives the window the two halves of `😀` one after the other
- **THEN** the app is told of the text `😀` once, and of no other text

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

#### Scenario: A menu that opens while Control is held

- **WHEN** the person holds Control, and the app orders a menu
- **THEN** `hanji-app.exe` is told, while the menu is open and Control is still down, of a key of a modifier with none of the four bits

#### Scenario: A link under the pointer

- **WHEN** the pointer is on an address in the text of the tab, and the person holds Control and Shift
- **THEN** the address is underlined while both are held, as the spec `window` says of the key Command

### Requirement: An open menu on Windows takes the keys

While a menu that the app ordered or the menu of the window is open, the keys that the person strikes go to the menu and are not told to the app. The Space that opens the menu of the window together with Alt is not told either. When no menu is open any more, the next key is told to the app.

#### Scenario: Keys under an open menu

- **WHEN** a menu of two items, a line and a third item is open, and the person strikes `a`, the down arrow three times and Return
- **THEN** the menu ends with the line 3, and the app is told no key and no text

#### Scenario: Keys under the open menu of the window

- **WHEN** the person opens the menu of the window with Alt and Space, and strikes the arrows and Return on an item of the app
- **THEN** the app is told of that item, and of no key and no text, the Space among them

#### Scenario: The letter after Escape

- **WHEN** the person opens a menu of the app in the menu of the window with the keys, leaves both with Escape twice, and strikes `a`
- **THEN** after the first Escape the menu of the window is still open, and the app is told of the text `a`

#### Scenario: The letter after another end of a menu

- **WHEN** the person chooses an item of the app in the menu of the window, in another case leaves a menu that the app ordered with Escape, and in a third chooses an item in it, and then strikes `a`
- **THEN** each time the app is told of the text `a`

### Requirement: The window of Windows goes on under an open menu and under an open panel

While a menu that the app ordered, the menu of the window or the folder panel is open, the window program of Windows draws the pictures that the app sends and follows its orders. A menu that the app orders while the menu of the window is open opens when that one ended.

#### Scenario: A picture under an open menu and under an open panel

- **WHEN** a menu that the app ordered is open, in another case the menu of the window, in a third the folder panel, and the app sends a picture
- **THEN** each time the app is told that the picture was drawn, and the menu or the panel is still open

#### Scenario: Another order under an open menu

- **WHEN** a menu that the app ordered is open, in another case the menu of the window, in a third the folder panel, and the app orders that the fonts of one width are told
- **THEN** each time the app is told them while the menu or the panel is open

#### Scenario: A menu that the app orders under the menu of the window

- **WHEN** the menu of the window is open, the app orders a menu of one item, and the person leaves the menu of the window with Escape
- **THEN** the menu of the window stays as it is until it ends, and the menu of one item is open after it

### Requirement: The Hanja key replaces the word before the cursor

`hanji.exe` tells Windows where on the screen the text in work stands, and the list of characters that the Hanja key opens stands below it. The list is for what Windows takes from the syllables that were written one after the other and of which the last is in work, as in each text box of Windows. What the person chooses takes the place of the syllables that Windows took, and of no other: `hanji.exe` tells Backspace once for each character of them that was sent, and then the choice as text. When the person leaves the list without a choice, the syllables stay as they were typed. A key other than those of the input method, a press of a button of the mouse, a menu that opens, another window, and another terminal or field that gets the keys end the word: what stands before them is not replaced. Neither hanji nor the program in the tab gets a key that the list takes. The list closes when the person turns to another window or to another tab, and when a menu opens.

#### Scenario: The second of two syllables

- **WHEN** the person types the keys of `한국`, presses the Hanja key and chooses the first word of the list
- **THEN** the list stands below the cells of `국`, which is in work
- **AND** the program in the tab gets one Backspace and then `寒國`, and the row of the prompt holds `寒國`

#### Scenario: A syllable before the end of a word

- **WHEN** the person types the keys of `한`, then types a space, in other cases presses the End key, presses in the terminal, goes to another window and back, opens a menu of the app in the menu of the window and leaves both, or opens the field for the name of the tab and leaves it with Escape, and then types the keys of `국`, presses the Hanja key and chooses the first character of the list
- **THEN** each time `한` stays as it is, and `國` stands where `국` was in work

#### Scenario: A list for a part of three syllables

- **WHEN** `나한국` was typed with `국` in work, Windows takes `한국` for its list, and the person chooses `寒國`
- **THEN** the program in the tab gets one Backspace and then `寒國`
- **AND** when Windows takes all three syllables, the program gets two Backspaces and then the choice

#### Scenario: Another device closes the tab of a word

- **WHEN** `한` was sent to the shown tab, another device closes that tab, and the person types the keys of `국` in the tab that is shown next, presses the Hanja key and chooses the first character of the list
- **THEN** the program in that tab gets `國` and no Backspace

#### Scenario: Escape in the list

- **WHEN** the list of the Hanja key is open for `한국`, and the person presses Escape
- **THEN** no list stands on the screen, and the row of the prompt holds `한국`

#### Scenario: An arrow in the list

- **GIVEN** a shell that ran a command, which the up arrow brings back
- **WHEN** the list of the Hanja key is open for `한국`, and the person presses the up arrow and Escape
- **THEN** the row of the prompt holds `한국`

#### Scenario: Enter in the list below a field

- **WHEN** the field for the name of a tab is open, and the person types the keys of `한국`, presses the Hanja key, chooses the first word of the list with Enter, types `1` and presses Enter
- **THEN** the list stands below the field
- **AND** the tab has the name `寒國1`

#### Scenario: Another tab while the list is open

- **WHEN** the list of the Hanja key is open for `한국` in the second of two tabs, and the person presses the first tab
- **THEN** no list stands on the screen
- **AND** the row of the prompt of the second tab holds `한국`

#### Scenario: Another window while the list is open

- **WHEN** the list of the Hanja key is open for `한국`, and the person goes to another window
- **THEN** no list stands on the screen
- **AND** the row of the prompt holds `한국`

#### Scenario: A menu while the list is open

- **WHEN** the list of the Hanja key is open for `한국`, and the person opens the menu of the window with a secondary click on the title bar
- **THEN** no list stands on the screen beside the open menu
- **AND** the row of the prompt holds `한국`

#### Scenario: Nothing in work

- **WHEN** the person types the keys of `한` and a space, presses the Hanja key, and types the keys of `안` and a space
- **THEN** no list opens, and the row of the prompt holds `한 안`

