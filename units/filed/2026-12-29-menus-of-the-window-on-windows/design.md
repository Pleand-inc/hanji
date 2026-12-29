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

### `윈도우 닫기` ends the window and the app

The order to close the window ends `hanji.exe` on Windows, and with it `hanji-app.exe`. The holder keeps the tabs.

Reason: the item of Windows that closes the window does the same. On macOS the app goes on without a window, and the Dock brings the window back. Windows has no place that would bring back the window of a program without one.

### What is held is let go when a menu opens

The desk lets go of the button and of the keys that it holds as pressed when Windows says that a menu opened, whichever menu it is. Until now it did so before it ordered a menu of its own.

Reason: Windows opens the menu of the window itself, and the release of Alt goes to it. The folder panel is no menu, so the desk still lets go before it orders one.

The desk ends the text in work at the same moment. Reason: the input method keeps the word that the Hanja key would replace. The person may paste from the menu, and the Backspace for that word would then take what was pasted.

### The menu of the window ends with its last open menu

When the menu of the window closes, the window program ends the state in which Windows sends the keys to a menu. It does so at the next paint, which it asks for at that moment.

Reason: Windows leaves that state on after Escape, for the menu bar that a window may have. On a PC with Windows 11 the letter `q` after Escape was lost, and `w` after it reached the tab. A menu that the app ordered meanwhile did not open. This window has no menu bar, so nothing is left to choose from.

A window with such a menu printed what Windows sent on that PC, for each moment at which `EndMenu` was called.

| The moment of the call | What came of it |
| --- | --- |
| None | The first letter after Escape was lost, and the menu state ended with it |
| While `WM_UNINITMENUPOPUP` is handled | The call succeeded, and the first letter was lost all the same |
| At a message that was posted then | The state ended at once, and the first letter came |
| At the paint that was asked for then | The same |

`WM_UNINITMENUPOPUP` says `MF_SYSMENU` of a menu inside the menu of the window too. The handle of the menu tells the two apart.

The window takes a menu of its own at its start and keeps the handle. Until a window asks for its menu it shows the one that Windows shares among windows, and the first question gives it a copy with another handle. A window that asked only when its menu closed compared with that copy: where the app had given no menus, the state stayed on after Escape, and the menu that the app ordered did not open (run 52459813743).

Rejected: a message of its own that is posted. The window program has no such message, and `PostMessage` is an unsafe function of the library. It wakes itself with a paint already, when something came from the app.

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

## Seen on a PC with Windows 11

The build 26300 at a scale of 100 %, with Korean as its language.

- The menu of the window ends with a line, `hanji`, `편집`, `보기` and `윈도우`. `편집` shows its items with their keys, and `이모지 및 기호` without one.
- `이모지 및 기호` opened the emoji panel over the window, below the cursor of the terminal. The emoji that was chosen there stood at the prompt once.

On Windows Server 2025 the keys of the panel were struck, and no panel was on the screen.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How the menus look at another scale than 100 % | A look on a PC with such a screen |

## Scenario review

9 requirements and 24 scenarios were searched. The run returned 39 clauses, 5 of them not shown or shown in part, and 6 behaviors.

Ended: 2026-12-29T04:33:00Z

A second run searched "An open menu on Windows takes the keys" alone, with its 3 scenarios, after a look on a PC gave it a sentence. It returned 4 clauses, 1 of them shown in part, and no behavior.

Ended: 2026-12-29T05:11:57Z

A third run searched "The Hanja key replaces the word before the cursor" alone, with its 10 scenarios, after the word that the Hanja key replaces came to `develop` and a menu that opens was added to what ends it. It returned 12 clauses, 1 of them shown in part, and 2 behaviors.

Ended: 2026-12-29T06:25:38Z

Cut:

- Reworded: the scenario "The title bar" named the secondary click alone. It names the click on the icon too, which the requirement lists beside it. Nothing was split, and nothing was taken out

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "The window has no menu bar" | | "The menus of hanji" |
| Alt that is pressed alone opens the menu, and the next key goes to it | "Alt that is pressed alone opens no menu" | "Alt alone" |
| "shows behind its text the keys" | | "The keys of hanji" |
| `윈도우 닫기` leaves hanji running without a window, as on macOS, where the Dock brings the window back | "The item `윈도우 닫기` does what the item of Windows that closes the window does" | "Closing from the menu" |
| "A menu of the window that is open then stays open" | | "Other menus under an open menu" |
| An item that another program added stays when the app gives other menus | "an item that another program added to the menu of the window goes with the earlier ones" | "An item of another program" |
| An emoji that the person chose reaches the app twice or by halves | "is told to the app once, as one text" | "An emoji of two halves" |
| "a menu opens over it, while one of them is held, `hanji.exe` tells that none is held" | | "A menu that opens while Control is held" |
| The Space that opens the menu of the window is told to the app too | "The Space that opens the menu of the window together with Alt is not told either" | "Keys under the open menu of the window" |
| "follows its orders", for the menu of the window and for the folder panel | | "Another order under an open menu" |
| A menu that the app orders takes the place of the open menu of the window | "A menu that the app orders while the menu of the window is open opens when that one ended" | "A menu that the app orders under the menu of the window" |
| "When no menu is open any more, the next key is told to the app", for a chosen item and for a menu that the app ordered. The second run found it | | "The letter after another end of a menu" |
| "another terminal or field that gets the keys end the word", for a field. The third run found it | | The field for the name of the tab in "A syllable before the end of a word" |
| The list of the Hanja key stays on the screen when a menu opens | "The list closes when the person turns to another window or to another tab, and when a menu opens" | "A menu while the list is open" |
| A text that is pasted from the menu reaches the program before the syllable that was in work | "A text that an input method has in work when the menu opens is told before the item" | "Pasting from the menu after a syllable" |

Asked:

- none

Dropped:

- none

Not searched: the sentences and the scenarios of the table above

## Domains read

`windows-app-windows` of Home. It named no menu when this design was written. Its file `menus.md` now holds what was measured here.
