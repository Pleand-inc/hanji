# Design

## The key of a button

`BlockButton` of `crates/hanji-app/src/block.rs` holds the key that presses it, `KeyOfAButton::CommandWithReturn` or `KeyOfAButton::Escape`, or none. Each key has a text and the width that a button with it takes, one pair for macOS and one for Windows. The block draws the title and the key as one text in the middle of the button. When the buttons with their keys are wider than the text of the question, all of them are drawn as they were before, without a key.

The app does not measure a text: the window program draws it. The widths are therefore fixed. `붙여넣기 ⌘↩`, the widest of macOS, was measured at 68 points in the font of the buttons, and its button is 96 points wide.

## The menu for tabs

`CommandForTabs` of `crates/hanji-app/src/menus.rs` is one `enum` with a number, a title and the name of a command for each item. An item runs its command with `Session::run_as_a_key_does`, which a pressed key goes through too, so that an open settings screen is closed by `닫기` as it is by its key.

`Layers::keys_that_run` gives the keys in force that run a command without a value, in the order in which a key is looked up: the person's `init.scm`, the file of lines, the default configuration. The item shows the first one that a menu can write.

Of the keys in force, the item leaves out one that Windows has no keys for, such as `cmd+opt+n`, when hanji runs there.

An item that puts something into the window asks the window program to show the window first when no part of it can be seen. On macOS the menu bar stays when the window is closed, and the key of an item then goes to the menu, because no window takes it.

The session tells the window program the menus again when they changed. That way the items turn off while a question, a panel or a field takes the keys, and the item of the drawer changes its title.

## The next tab that asks

`select-tab-to-check` is a command of the default configuration, written in `configuration/tabs.scm` and `configuration/commands.scm` like its neighbours. What asks is what `state-of` of `configuration/components.scm` gives for the mark of a row, so the key and the list never disagree.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The key stands on the button | It is read where the choice is made, and the question grows by no line | A line below the buttons: it names each button a second time |
| Return alone still answers nothing | A Return that was meant for the agent would close its tab | Return as the key of the first button |
| The items run the command in force | The item and the key that it shows do the same | The command of the default configuration, as the items for the settings do, which have to work with a broken file of the person: a person who defined `new-tab` anew would get another tab from the menu than from the key |
| An item is off while its key would do nothing | A menu that can be chosen and does nothing looks broken | Leaving the items on |
| A new tab brings a closed window back | A person who opens a tab wants to see it, and other apps of macOS open a window for it | The item is off without a window: the only way back to the tabs would be a click in the Dock |
| `설정…` and the other items that put something into the window do the same | They had the same fault: they were on and showed nothing | Mending the items for tabs alone |
| One menu `탭` | The commands act on tabs, and the product calls them so | `파일`, as other apps of macOS name it: hanji opens no file |
| The next one in the order of the list | The person sees in the list where the key goes | The one that waits longest, or the ones that wait for an answer first: the list shows neither |
| `cmd+shift+u` | It was free in the default configuration and in the menus of hanji | A key without Command: programs in the terminal get it |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Do the current state and the available actions match? | An item that does nothing now is off, and the item of the drawer names what it does now | `window`: "The keys are taken", "The window shows no tab", "The drawer is open" |
| Screen | Does a change of state move only what the user asked to move? | The buttons keep their places while the question is open, and the items of the menu keep theirs when one is off | `window`: "The items are read" |
| Screen | Does the information shown help the action? | The key stands beside the act that it does | `window`: "The question before closing" |
| Content | Is each thing named by one name? | `새 탭`, `이름 바꾸기` and `닫기` are the words of the list and of the questions | `window`: "The items are read" |

## Scenario review

The run searched 4 requirements: "A button of a question names the key that presses it", "The menu `탭` runs the commands for tabs", "A menu item names the key that runs it" and "A key shows the next tab that asks for the person". It returned 25 clauses, 11 clauses that no scenario shows or that the scenarios show in part, and 2 behaviors that every scenario passes. What it returned is a reading.

Ended: 2026-12-31T02:23:37Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The key does what the button does, for the keys other than Escape for `계속 입력` | | "The question before closing" presses both keys |
| The keys on Windows, for `붙여넣기` and `계속 입력` | | "The question on several lines", "Input that was dropped" |
| A window that is too narrow for the keys, at a width that a window can have | | "A narrow quick terminal", in the place of a main window of 220 points, which cannot be made |
| The command of the configuration in force, after another one came into force | | "Another configuration comes into force" |
| No item of `hanji`, `보기` and `윈도우` shows a key that the configuration binds | | "The configuration takes keys of each menu" |
| A bound key runs a command and no item, for an item of `탭` | | "The key of an item for tabs is pressed" |
| The first key that a menu can write, of several | | "Several keys of one command", "A key that a menu cannot write" |
| The file of lines between the `init.scm` and the default configuration | | "Several keys of one command" |
| A digit, a sign and the space bar | | "The keys that a menu can write" |
| The up arrow | | "A key that a menu cannot write" |
| From the shown tab down, among tabs with different marks | | "The nearest one, whatever its mark" |
| On Windows, an item shows no key at all when the first of its keys has no keys there | "It cannot write another key, such as F5 or the up arrow, nor on Windows a key that has no keys there" | "A key without keys on Windows" |
| `새 탭` in a closed window is on and nothing comes | "an item that puts something into it shows the window again and then does its act" | "A new tab without a window", "The window is closed" |

The last row became the requirement "A menu item brings back the window that it puts something into", which covers each item of the menus that had the same fault. The scenario "The quick terminal has the keyboard" was added while the review was sorted.

Asked:

- none. Whether a new tab brings a closed window back was decided in this design, in the table of its decisions, and no team member was asked.

Dropped:

- none

Not searched: the requirement "A menu item brings back the window that it puts something into", the scenarios and sentences that the review added, and the requirements "The default keys act on tabs", "The menu holds what the app does itself" and "The menu of the window holds the menus of the app on Windows", which change by one row, one name of a menu or one word.
