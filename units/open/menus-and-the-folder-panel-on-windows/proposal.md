# Menus and the folder panel on Windows

## Why

On macOS a secondary click on a tab opens the menu of the tab, the button `열기` and cmd+o open a menu of the folders used before, `폴더 고르기…` in that menu opens the folder panel, and a command of the configuration can offer the fonts of one width in a menu. The specs `lisp`, `tabs` and `window` say what each of them does.

On Windows none of them opens. `hanji-app` sends the same orders to the window program of Windows as to that of macOS, and the window program of Windows reads them and does nothing. So that a command does not wait for ever, `hanji-app` answers in place of the window that nothing was chosen. A person on Windows who clicks a tab with the secondary button, or strikes O with Control and Shift, sees nothing happen, and can open a tab in another folder only by writing the folder into the configuration.

A folder on Windows also has more than one way to be written. The menu of the folders keeps a folder in the folder of the user as `~/shop\api`, and keeps `~\shop`, `~/shop` and the full path as three folders.

## What Changes

- **A menu of a command is a menu of Windows.** It stands at the point that the app names, holds the items and the lines between them, and is chosen from with the keys and with the mouse, as each menu of Windows is.
- **The window goes on under an open menu and under an open panel.** Pictures are drawn and orders are followed while one of them is open, as on macOS.
- **An order closes what is open**, so that a menu and the panel give way to a question, to another holder and to a new configuration, as the spec `window` says.
- **The folder panel is the dialog of Windows that chooses a folder**, with the text of the app as its title and the word of the app on its button. It begins at the folder that the app names, and the window takes no input while it is open, as on macOS.
- **The fonts of one width are told**, so that the menu of the fonts opens.
- **A folder has one name on Windows.** A folder in the folder of the user is kept and shown as `~/shop/api`, however it was written, and another one as Windows writes it, such as `C:\work`.
- **`hanji-app` no longer answers in place of the window.** The code for it goes.

## What it costs

- Windows draws the menu and the dialog. They stay light where the window of hanji is dark, and the words on the button that cancels the dialog are in the language of Windows.
- The folders that `hanji-app` kept on Windows before this change under another name stay in the list under that name until ten newer ones took their places.
- The tests of the window program press keys and the mouse on the computer where they run, as the tests of the mouse do.

## What stays out

- The menu bar and the list of the emoji. They are later units, and the window program still passes their orders over.
- A dark menu, and a line of text in the dialog beside its title.
- The menu of a tab that a screen reader asks for. The elements for a screen reader are a later unit on Windows.
- A folder that only a program inside WSL can name, such as `/home/person`, as the folder at which the panel begins. Windows does not have it, and the dialog begins elsewhere.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/choosing.rs`: what waits to be opened, and the numbers and the texts of the items.
- `crates/hanji-window/src/windows/`: the chooser, which opens the menu and the dialog, the orders in the desk, the fonts of one width, and the end of the program under an open menu.
- `crates/hanji-window/src/said.rs`: the end of a menu, the end of the panel and the fonts of one width.
- `crates/hanji-app/src/used_folders.rs`: the name of a folder and its path. On macOS a folder that is written with `//` or `/./` gets the name without them.
- `crates/hanji-app/src/pipe/passed_over.rs` is removed.
- No code of `hanji-holder` and no Swift code changes.
