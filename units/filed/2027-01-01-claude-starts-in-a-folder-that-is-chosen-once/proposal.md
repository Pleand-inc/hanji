# Claude starts in a folder that is chosen once

## Why

A new tab opens in the home folder until a person finds the row `새 탭의 폴더` in the settings, so Claude starts in a place where no work is. What changes the place for one tab is a button with the word `폴더…` beside `새 탭`, and nothing says what it does. Both buttons stand at the foot of the list, far from the tabs that they make.

hanji asks once, at its first start, in which folder Claude starts. A new tab opens there without a question. The ways to another folder and to the settings stand in the list, named by what they do.

## What changes

- At the first start the window asks `Claude를 어느 폴더에서 시작할까요?` and offers the folders used before, the home folder and the folder panel. `시작`, or Enter, keeps the choice and opens the first tab there.
- It asks when the app starts, until a folder is chosen. A tab that the person opens in another way ends the question until the next start. It never asks a person who chose a folder in the settings or sets one in a file.
- `새 탭` stands at the top of the list, over the tabs, with its key. It opens a tab in the chosen folder at once.
- The button `폴더…` goes. A small button at the right of `새 탭` opens the menu of the folders, and the menu says over its items what a choice does: `다른 폴더에서 새 탭`.
- An item of that menu begins with the name of the folder, and its path follows.
- `설정` stands at the foot of the list with its key. While the settings are open it is the marked row, and no tab is.
- A configuration can write the part of the first start, show the key of a command, give a node a width that ends at a greatest one, end the words of a text at its right edge, and put a title into a menu.

## What stays

- The option `:new-tab-folder`, the row that changes it in the settings, and the keys `cmd+t`, `cmd+o` and `cmd+,`.
- The look of the settings. It changes in a unit of its own, after this one.
- The rows of the tabs, their marks, their colours and their height.
- The tab bar that a person can place, but for its marked tab while the settings are open.

## Limits

- The folders are offered from those in which hanji opened a tab before. At the first start of a new computer these are none, and the list holds the home folder alone, with the way to the panel. hanji looks through no folder to find more, because macOS asks the person for each look into folders such as `문서`.
- Another folder than the offered first one is chosen with the mouse or through VoiceOver. No key moves the choice. Enter starts.
- A window that shows another computer asks nothing, because a folder is chosen on the computer that has it.
- The colours of the approved drawing for the pointer and for the marked row are fainter than those that hanji has since the unit before this one. Those of hanji stay.

## Capabilities

- `first-start`: new. When the window asks, what it offers, what the choice does.
- `tabs`: the first tab, which hanji opens by itself, waits for the choice, and the menu of the folders has its new place and its title.
- `components`: the line of the list, the button beside it, the row of a folder, the main button, and the first start.
- `design-tokens`: the accent, its text, its border, and the sizes of the first start.
- `lisp`: the sixth part, `start-in`, `key-of`, `at-most`, the third place of the words of a text, the title of a menu, and what the view tells of the settings.
- `window`: what the keys, the menus and a notice do while the window asks.
- `catalog`: the entries of the new components, and the counts and numbers that they change.
- `lines`: the count of the tokens that `hanji lines` prints.
