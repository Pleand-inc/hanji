# Design: the menus of hanji in the menu of the window on Windows

## Context

`hanji-app` gives the window program its menus with one message, again each time they change: when an item gets or loses its check mark, and when the configuration binds a key of an item. The window program answers with the number of the item that the person chose. Another message orders it to list the emoji.

The window program of macOS puts the menus into the menu bar of the system. A window of Windows has no such bar beside it. `crates/hanji-window` reads the two messages and does nothing.

The window has the menu that Windows gives each window with a title bar, the one with `이동`, `최소화` and `닫기`. The code of the keys already lets Alt with Space through to Windows, which opens it.

## Decisions

### The menus go into the menu of the window

Below the items of Windows stand a line and the four menus of the app, each as a menu inside the menu.

Reason: the window keeps its picture as it is, and no key is taken from the programs in the tabs. `PuTTY` puts its commands there, and the console window of Windows its menu `Edit`, so a person who uses terminals on Windows has met it there. Windows gives it the keys, the place on the screen and the words for a screen reader.

Rejected:

- A menu bar under the title bar. It takes a row from the terminal in each window, for items that a person chooses a few times.
- A menu that a tap of Alt opens. Alt alone belongs to the programs in the tabs, which are told of its press and of its release.
- The items without the four menus around them. Fifteen items would stand below those of Windows, and the names that tell them apart, such as `보기`, would go.

### All four menus are there, as on macOS

`윈도우 최소화` and `윈도우 닫기` do what two items of Windows do. They stay.

Reason: the menus are the ones that the app gives, and the window program chooses none of them. A window program that left out items by their number would have to know what each does.

### An item gets its number times sixteen

Windows sends the number of a chosen item with the message of its own commands. It keeps the four low bits for itself, and its own commands begin at `0xF000`. So the number of an item is written with sixteen times its value, and an item whose number would reach `0xF000` is left out. The numbers of hanji end at 15.

A message with a number below `0xF000` is one of the app and goes no further. Each other one goes to Windows as before.

### The keys are found by trying what a hand can hold

The rule that `cmd` is Control with Shift is written once, where the held keys are told. The text of an item looks for the keys that are told as the modifiers of the item, among the eight ways to hold Shift, Control and Alt. An item whose modifiers no way gives shows no key.

Reason: a second table from modifiers to names could say another thing than the keys do.

### The menus are written anew, and not under an open menu

On each message with menus the window program lets Windows put its own menu back, and appends the menus to it. While a menu is open it keeps the last menus that it was given, and writes them when the menu ended.

Reason: the menu that Windows puts back is another one than the one that is open. An open menu that goes away under the hand of the person would choose nothing.

Rejected: changing the items one by one. The window program would have to compare the menus with those before it, for a change that comes a few times in the life of a window.

### What is held is let go when a menu opens

The desk lets go of the button and of the keys that it holds as pressed when Windows says that a menu opened, whichever menu it is. Until now it did so before it ordered a menu of its own.

Reason: Windows opens the menu of the window itself, and the release of Alt goes to it. The folder panel is no menu, so the desk still lets go before it orders one.

### The order to list the emoji strikes the Windows key with the period

Reason: Windows has no function that opens the panel. Chromium strikes the same keys for the same item. A text box of Windows could be asked for its panel, and this window has none.

## The questions of the design levels

This unit touches the levels code and architecture. The texts of the items come from `hanji-app`, as on macOS. The names `Ctrl`, `Alt`, `Shift` and `Space` are those that Windows writes in its own menus.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `menus_of_the_app.rs` decides the number and the text of an item without Windows. `menu_of_the_window.rs` writes them and knows whether a menu is open. The desk hands both on | `windows`: "The keys that are held", "Items in their states" |
| Code | Are external values kept apart? | The numbers and the texts come from `hanji-app`. An `&` loses its meaning for Windows, and a number that Windows would take for its own is left out | `windows`: "Items in their states" |
| Code | Does success also hold on the combined path? | A test with the three programs chooses an item with the keys and reads the prompt | `windows`: "Pasting from the menu" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns the items, their order, their marks and what each does. The window program owns how Windows shows them | `windows`: "The default configuration is chosen" |
| Architecture | What is compatible? | The messages are those of the window program of macOS, byte for byte | `windows`: "Items in their states" |
| Architecture | How far does a failure reach? | When Windows gives no menu or appends no item, the window goes on with the items that are there | No scenario. Windows cannot be made to refuse one at will |

## Risks

- A program that adds its own items to the menu of each window, such as one that keeps a window on top, loses them in the window of hanji when the menus change.
- When the keys of the emoji panel are turned off by the policy of a company, the item does nothing.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How the menus look on Windows 11, with its scale and its Korean words | A look on a PC with Windows 11 |
| That the emoji panel opens over the window and gives its emoji to the tab | The same look. A Windows Server is not known to have the panel |

## Domains read

`windows-app-windows` of Home. It names no menu.
