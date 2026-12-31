## MODIFIED Requirements

### Requirement: The menu of the window holds the menus of the app on Windows

The menu of the window is the one that Windows opens on a click on the icon in the title bar, on a secondary click on the title bar and on Alt with Space. Below the items of Windows it holds a line and then the menus that the app gives, each under its name, in the order of the app. Each of them holds the items and the lines between them in the order of the app, with a check mark at an item that the app marks, and grey where the app turns an item off. An `&` in a name or in the text of an item is shown as it is. The window has no menu bar, and Alt that is pressed alone opens no menu.

#### Scenario: The menus of hanji

- **WHEN** hanji runs with its default configuration, and the person presses Alt with Space
- **THEN** the menu of the window ends with a line, `hanji`, `탭`, `편집`, `보기` and `윈도우`, below the item of Windows that closes the window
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
