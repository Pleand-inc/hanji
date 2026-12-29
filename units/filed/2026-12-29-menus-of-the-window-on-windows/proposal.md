# The menus of hanji in the menu of the window on Windows

## Why

On macOS the menu bar holds what the app does itself: the settings, the file of the configuration, asking an agent for the settings, the default configuration, the list of computers, copying, pasting, finding, the emoji, the size of the text, and the window. Each item names the key that runs it. The spec `window` says what each item does.

On Windows no item can be chosen. `hanji-app` sends the same menus to the window program of Windows, which reads them and does nothing. Some of the items have no key, such as `기본 설정 사용`, `설정 파일 열기` and `컴퓨터 선택`. A person on Windows cannot put the default configuration in force while hanji runs, and learns no key from the window.

## What Changes

- **The menu of the window holds the menus of hanji.** It is the menu that Windows opens on a secondary click on the title bar, on a click on the icon in it, and on Alt with Space. Below the items of Windows it holds `hanji`, `편집`, `보기` and `윈도우`, each with its items, as the menu bar of macOS does.
- **An item names its key as Windows writes it**, such as `Ctrl+Shift+C` for `복사`.
- **A chosen item does what it does on macOS.**
- **`이모지 및 기호` opens the emoji panel of Windows.**
- **A menu that Alt with Space opened leaves no Alt held.** The release of Alt goes to the menu, and a program in the tab would hold the key for pressed.
- **A menu that opens ends the word in work**, as a press of a button of the mouse does. After it the list of the Hanja key is for the syllables that were typed since.

## What it costs

- The menus are one step further away than a menu bar: the person opens the menu of the window first.
- `윈도우 최소화` and `윈도우 닫기` stand in the menu `윈도우`, while Windows has the same two among its own items above.
- Windows draws the menu. It stays light where the window of hanji is dark, as the menus of the commands do.
- An item that another program put into the menu of the window goes when hanji gives other menus, such as after the configuration bound a key.

## What stays out

- A menu bar in the window. It would take a row from the terminal, or stand over it when Alt is pressed, and Alt belongs to the programs in the tabs.
- Keys that choose an item by an underlined letter. The arrows and Enter reach each item.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/menus_of_the_app.rs`: the numbers and the texts of the items, decided without Windows.
- `crates/hanji-window/src/windows/menu_of_the_window.rs`: writes the menus into the menu of the window.
- `crates/hanji-window/src/happening.rs`, `src/said.rs`, `src/windows/desk.rs`: a chosen item, the start and the end of a menu, and the two orders that were passed over.
- No code of `hanji-app`, of `hanji-holder` and no Swift code changes.
