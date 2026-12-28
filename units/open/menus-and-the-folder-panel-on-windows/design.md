# Design: menus and the folder panel on Windows

## Context

A command of the configuration asks for a line of a list, for a folder or for a font of one width. `hanji-app` orders the window program with four messages: to open a menu at a point, to open the folder panel, to close what is open, and to tell the fonts of one width. It waits for the answer, which carries the number of the order.

The window program of Windows (`crates/hanji-window`) reads the four and does nothing, and `pipe/passed_over.rs` of `hanji-app` answers in its place that nothing was chosen.

Its messages are handled by the desk, which lives in the handler of the messages of the window. A menu and a dialog of Windows run a loop of their own inside the call that opens them. A call from the handler would hold the desk until the person chose.

Two trials ran on a computer of GitHub with Windows 10.0.26100 before the unit was written, and the decisions below name what they showed.

## Decisions

### The menu is `TrackPopupMenu`, and the panel is `IFileOpenDialog`

Both are safe functions of `winsafe` 0.0.29, which the window program has. The call for the menu gives the chosen item back, so that no message of a choice has to be read. The dialog chooses folders of the file system alone.

Reason: a person on Windows knows both, and Windows gives them their keys, their place on the screen and their words for a screen reader.

Rejected: a menu that hanji draws, as it draws the settings. It would be dark where the window is dark, and it would need its own keys, its own place at the edge of the screen and its own elements for a screen reader, on Windows alone.

### They open outside the handler of the messages

The desk hands what is to be opened over a channel to a chooser. The chooser runs in the closure that `run_with` of `windows-window` calls after each message, outside the handler. The loop of the menu or of the dialog then gives the messages of the window to the handler as before, and the desk goes on.

Reason: in the first trial a picture was drawn under an open menu and under an open panel, on this way alone. It needs no second thread, and a menu has to open on the thread of its window.

Rejected: a thread of its own for the dialog. The dialog would then belong to a window of another thread, and an order would have to be carried to that thread to close it.

### What waits is read as a whole before something opens

The chooser reads each order that waits, drops one that a later order closes, and opens the last one that is left. So a menu that was closed before it opened does not open, and what was ordered after it does.

### An order closes the panel through the windows of the thread

To close a menu the desk calls `EndMenu`. To close the panel it ends each window of the class of a dialog that belongs to the thread, with `EndDialog`. It does so only while the panel that is open has the number of the order, and again at each tick until that panel ended, because the dialog may have been ordered and have no window yet.

Reason: in the second trial `IFileDialog::Close` answered three times that it closed the dialog, and the dialog stayed. `EndDialog` closed it at the first call, and the call that had opened the dialog then failed, which the chooser tells as no folder.

A window that the dialog puts up itself, such as the one that says that a folder is not there, is of the same class and thread and ends with it.

### The program closes an open menu before it ends

Where the window program ends, it calls `EndMenu` before it asks its loop to end.

Reason: in the first trial the window stayed for 30 s after the app had ended under an open menu. The loop of a menu does not end with the message that ends the loop of a program. The loop of the dialog does, and in the second trial the program ended under both.

### The mouse and the keys are let go before something opens

Before the desk hands over what is to be opened, it tells the app that the mouse was taken away and that the keys that are held were let go.

Reason: the release of a button and of a key goes to the menu, and the app would hold them as pressed.

### An `&` is doubled, and a tab character is a space

Windows takes an `&` in the text of an item as the sign of a key and a tab character as the start of a second column. A name of a tab can hold both.

### A font is of one width when five letters are

The window program looks at the regular face of each installed family and takes those whose `i`, `l`, `M`, `W` and `0` are there and have the same width. It does so on a thread of its own, because it reads each font of the computer.

Reason: Windows has no list of such fonts, and a mark in the file of a font is set by its maker. The width of the letters is what a terminal needs.

Rejected: the mark `isFixedPitch` of the font. The crate that reads the fonts does not give it.

### `hanji-app` names a folder by its parts

`used_folders.rs` reads a folder as a path of the system, takes the folder of the user or `~` from its start, and writes the parts that are left with `/`. A folder outside is written from its parts, by the system.

Reason: the folder that the panel gives is written with `\`, and one of the configuration with either sign. Compared as text, one folder stood three times in the menu. With `/` the name is the same text on each system, and `~/shop` in a configuration and in the menu look the same.

Rejected: `~\shop` on Windows. A command that compares a folder with a text would then need two texts.

### `hanji-app` answers for the window no longer

`pipe/passed_over.rs` goes. Each order that waits for an answer has one from the window program.

## The questions of the design levels

This unit touches the levels code and architecture. It adds no text that hanji writes: the texts of the items, of the panel and of its button come from `hanji-app`, as on macOS.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The chooser opens and tells the end. The desk hands over, closes and goes on with the window. `choosing.rs` holds what is decided without Windows | `windows`: "An item is chosen with the keys", "A menu is closed" |
| Code | Are external values kept apart? | The texts of the items come from a configuration and from the names of tabs. `&` and a tab character lose their meaning for Windows | `windows`: "A menu in the window" |
| Code | Does success also hold on the combined path? | One test presses the key with the three programs, chooses in the menu and in the panel, and reads the tabs and the list | `windows`: "The menu and then the panel" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns the lines, the folders and their names, and what a choice does. The window program owns how Windows shows them | `windows`: "A folder of the user in its forms", "The end of a menu is told with the chosen line" |
| Architecture | What is compatible? | The orders and the answers are those of the window program of macOS, byte for byte | `windows`: "An item is chosen with the keys", "The panel is left" |
| Architecture | How far does a failure reach? | A menu or a dialog that Windows does not open ends without a choice, and the command goes on as if the person had left it | No scenario. Windows cannot be made to refuse one at will |

## Risks

- A menu and the dialog are light while the window of hanji is dark.
- When Windows loses the device that draws, the canvas is made again only after the open menu or panel ended.
- The class `#32770` belongs to each dialog of Windows. The window program opens no other dialog on that thread now. One that is added later would be ended by an order that closes a panel while that panel is open.
- A family whose five letters have one width and whose other letters have not is told as one of one width.
- The menu of the folders shows a folder of WSL as Windows writes it. A panel that is to begin at a folder that Windows does not have begins where Windows begins it.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How the menu and the dialog look on Windows 11, with its scale and its Korean words | A look on a PC with Windows 11 |
| That a menu at the edge of the screen is moved by Windows | The same look. The requirement leaves the place to Windows |
| That a menu opens over the window when the person went to another program between the key and the menu | Not looked at |

## Domains read

`windows-app-windows` of Home. It names no menu and no dialog.
