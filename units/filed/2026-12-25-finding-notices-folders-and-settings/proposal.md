# Finding, notices, folders and settings

## Why

hanji runs agents in tabs and shows which of them needs the person. For a day of work with it these things are missing:

- A new tab opens in one folder, which a file sets. A person who works in several repositories types `cd` in each new tab, or starts the agent in the wrong place.
- A word in the output is found by scrolling and reading.
- A tab that waits is seen in the list alone. A person in another app learns of it when they come back.
- Each option is a form in a Lisp file. A person who has never seen that file cannot change the size of the letters for good.
- The order of the tabs changes by a key alone, and a tab that is not shown cannot be closed without showing it.
- The app has no icon of its own in the Dock, in the Finder and in a notification.
- The protocol has version 2 while the programs still have 0.1.0. An app brings its newer holder only when its own version is newer. An app and a holder that both say 0.1.0 and speak different versions of the protocol therefore stay apart, and the window shows no tab.
- hanji was begun to take less memory than the two programs that it replaces. No command of the repository shows whether it does.

## What Changes

- **Folders.** Beside `새 탭` stands the button `열기`, with the key `cmd+o`. It opens a menu with the last 10 folders in which a tab was opened, and `폴더 고르기…`, which opens the folder panel of macOS.
- **Finding.** `cmd+f` lays a line over the first rows of the terminal that has the keyboard, with a field and a count such as `2/3`. The whole kept history is searched, whatever the case of the letters. Enter goes to the older match, Shift with Enter to the newer one, and Escape closes the line and leaves the view.
- **Notices.** When a tab begins to wait, fails or is done while nobody looks at it, macOS shows a notification with the name of the tab, its place and its state, and the icon in the Dock has the count of such tabs. A click on the notification shows the tab. macOS is asked for the permission when a tab calls for the first time.
- **Settings, in the window.** `cmd+,` shows the settings in the place of the terminals: ten options whose value can be chosen. A choice is kept in `~/.config/hanji/settings.scm`, a file of its own, and is in force at once. No file of the person is changed. An option that a file of the person sets is shown with the name of that file, and is not offered.
- **Settings, in a file.** An item of the menu and a row of the settings open `init.scm` in the app that macOS uses for plain text.
- **Settings, with an agent.** An item of the menu and a row of the settings open a tab in the folder of the configuration. A guide for the agent lies there.
- **Moving a tab.** A row is dragged to another place, and a line shows where it will stand.
- **A secondary click** on a row opens a menu with `이름 바꾸기` and `탭 닫기`.
- **An icon**: a sheet of light paper with a dark prompt sign.
- **The version of the programs** becomes 0.2.0. A list in the repository names, for each version of the protocol, the version of the programs that brought it, and a check fails when the protocol gets a version and the programs do not.
- **Memory.** A command of the repository compares the footprints of hanji, of Ghostty and of herdr. Beside the promise that hanji takes less than the two together stands a second one: the two programs of hanji without a window, which do the work of herdr, take less than herdr.
- For the configuration in Lisp: the parts `:find-bar` and `:settings`, the option `:notifications`, the properties `:on-secondary-click`, `:moves-tab` and `:find-field` of a node, and the operations `show-menu`, `used-folders`, `choose-folder`, `choose-font`, `save-option`, `open-find`, `open-settings`, `close-settings`, `edit-configuration` and `open-tab-in-configuration`.

## What it costs

- The find line covers the first row or two of the terminal while it is open. The view moves only when a match would lie under it.
- The settings are worked with the pointer or VoiceOver. No key goes from one choice to the next.
- Of a text that stands more than 10,000 times, the 10,000 newest matches are counted and gone through. The older ones are reached by a longer text.
- Nobody is called while the app is closed. The holder runs on and shows nothing.
- A person who refuses the permission once is not asked again. The settings then say where it is turned on.
- The folders in which tabs were opened are kept in a file of the app, up to 10 of them.
- The folder of the configuration gets the files `AGENTS.md` and `CLAUDE.md` when the file or the agent is opened from hanji.
- An option that is set both in `init.scm` and in `settings.scm` keeps the configuration from coming into force, as each option that is set twice does. The settings never cause it. A person who writes into `init.scm` an option that they chose before in the settings does, and the notice names both places.

## What stays out

- Two terminals in one window, and pictures in the output.
- A notice of a new version of hanji.
- The relay and everything of another device. While the window shows another computer, the menu of folders, the choice of a folder in the settings and the agent for the settings are refused with a sentence.
- The screens of the web service.
- Telling the state of a tab outside hanji.
- A change of the look: no value of a token changes, no token is added, and the title bar stays.
- Commands and colours in the settings. They are written in a file.

## Capabilities

### New Capabilities

- `finding`: the find line, what a match is, how far back is looked and how the matches are gone through.
- `attention`: when a tab calls, the notification, the count in the Dock, the permission, and turning it off.
- `settings`: what the settings in the window offer, the file that keeps it, the file of the person, and the agent.

### Modified Capabilities

- `tabs`: a tab in another folder, the folders that are kept, the menu of a row, the drag of a row, `cmd+o`, the text for a chosen folder that is gone, and what the key to close closes while the settings are open.
- `window`: the secondary click, the menus, the drag, the icon, the two comparisons of memory and their command, the items of the menu, and where a key goes while the find line or the settings are open.
- `lisp`: the two parts, the option, the properties and the operations above, the file `settings.scm`, and what `hanji check` reads.
- `components`: the find line, the choice, the row of a setting and the settings, the second button of the agent list, and their examples.
- `catalog`: four components, five scenarios and three meanings of an input.
- `design-tokens`: the files that build nodes.
- `holder`: the check of the two versions.

## Impact

- `crates/hanji-app`: finding, the calls, the settings, the folders, the menus, the drag, and the new orders and answers between it and `hanji`.
- `swift/hanji`: the notifications, the count in the Dock, the menus, the folder panel, the list of fonts, the opening of a file, and the drawing of the line of a drag and of the matches.
- `crates/hanji-holder` and `crates/hanji-protocol`: no message changes. The protocol stays at version 2, and finding reads the history with the message that exists.
- `configuration/`: `find-bar.scm`, `settings-part.scm`, `setting-values.scm` and `example-values.scm` are new, and the components, the commands, the keys, the options and the examples get more. `catalog/catalog.json` changes with them.
- `bundle/`: the picture of the icon, the file made from it, and the key of the property list.
- `Cargo.toml`: version 0.2.0. A holder of 0.1.0 that runs hands over to the holder of 0.2.0 when the new app is opened, and the programs in its tabs run on.
- `README.md` and `package.json`: the command that compares the memory and how its state is reached.
- A configuration of the user that sets the part `:agent-list` draws its rows as before, without the second button, the menu and the drag until it takes the new properties.
