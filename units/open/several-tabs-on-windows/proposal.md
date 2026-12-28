# Several tabs on Windows

## Why

On Windows hanji shows one window with one tab, and a person can do nothing in it but type into that tab.

- No key reaches `hanji-app` with the bit of `cmd`, and every default key that acts on tabs, on the clipboard, on the find bar and on the settings is a key with `cmd`. A question, such as the one before several pasted lines, is confirmed with `cmd` and Enter alone.
- The window program of Windows sends nothing of the mouse, so no row of the list can be pressed and no text can be selected.
- It passes over the orders of the clipboard, and `hanji-app` answers a read of the clipboard itself with nothing, so nothing is copied and nothing is pasted.
- It tells a scale of 1 whatever the display. On a display at 150% the text is two thirds of its size.
- The default configuration names fonts of macOS, so a notice about a missing font covers part of the list from the first start, and a folder such as `C:\work` is refused as the folder of a new tab.

This unit brings what a person needs to work in several tabs on a Windows computer, and a way to put that build on such a computer.

## What Changes

- **The keys of `cmd`.** On Windows, Control and Shift held together stand where macOS has Command: `ctrl+shift+t` opens a tab, `ctrl+shift+w` closes one, `ctrl+shift+c` and `ctrl+shift+v` copy and paste, `ctrl+shift+f` opens the find bar. Alt beside them stands where macOS has Shift beside Command: `ctrl+shift+alt+]` shows the tab after. A line of a configuration that names `cmd`, alone or with `shift`, therefore means the same act on the three systems, and one file of the person serves all of them.
- **The mouse.** The window program tells each press, release, move and turn of the wheel, with the count of the clicks. A press on a row shows its tab, a drag selects text, a double click a word and a triple click a line, the wheel scrolls the history, and a program that asked for the mouse gets it.
- **The clipboard.** The end of a selection and the key for a copy write the text to the clipboard of Windows, and the key for a paste reads it. Files that were copied in the Explorer are pasted as their paths.
- **What the picture holds.** The window program draws the outlines, the text fields and the turning signs of a picture, so the field in which a tab is renamed and the find bar are seen.
- **The scale.** The window program tells the scale of the display that the window is on, measures and draws the text for it, and tells both again when the window moves to a display of another scale. The window opens at 1200 by 800 points and does not stay smaller than 480 by 320 points.
- **The default configuration.** On Windows the default configuration names no font of macOS, and the notice about a missing font is not shown for it. A folder is named there as Windows names it, such as `C:\work`, with each `\` written twice where a file of the configuration asks for that, or with `/`.
- **A build to download.** The workflow keeps the three programs of each build of `develop` as one file that a person downloads on a Windows computer and starts without installing.

## What it costs

- A key with Control and Shift reaches no program in a tab, as a key with Command reaches none on macOS. The control characters that a keyboard of the United States gives with Shift are among them: Control with `_`, with `^` and with `@`. Control with `/` and Control with Space give the first and the third without Shift.
- A key that a configuration names with `cmd` and `opt`, or with `cmd` and `ctrl`, has no keys on Windows. No default key is one.
- On a layout whose key AltGr gives letters, a key that gives a letter with AltGr and Shift types that letter, and cannot be a key of `cmd` with `shift`.
- The window cannot be kept from being made smaller than its smallest size while it is dragged. It takes the smallest size when the drag ends.
- A press of the left button with Control held counts as a secondary click, as on macOS, so it shows no tab.
- A pasted path of a file that holds `%NAME%`, `$` or a backtick can be read by the shell of the tab as another path, also between its quotes.
- A tab can change its count of columns when the window comes to a display of another scale, with a font or a size other than the default.
- The file to download is not signed. Windows asks before it starts a program that a browser downloaded.
- Each push to `develop` that changes the code or the default configuration builds the programs a second time, optimised, on the Windows computer of GitHub. A change of `configuration/` starts the workflow from now on, also for a pull request.

## What stays out

Each of these is a later unit, and hanji on Windows lacks it until then.

- The menus: the menu of folders that `열기` and its key open, the menu of a secondary click, and the panel that chooses a folder. A secondary click and that key do nothing.
- The settings as Windows needs them: the list of fonts to choose from, the place of the file of the person, and the words that name keys and settings of macOS.
- Hangul while it is composed, drawn at the cursor. The syllable in work is shown by Windows in its own small window, and the finished syllable reaches the program.
- Reports of agents, `send-text`, notifications and the mark on the icon.
- What a screen reader is told.
- Opening a link, and the key that minimises the window. A link is underlined while the keys of `cmd` are held, and a press on it opens nothing.
- The list of emoji, which Windows opens with its own key.
- The upgrade that keeps the tabs, remote access, a tab that starts in WSL by itself, installing, signing, and the start of the holder at sign-in.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `windows`: the keys of `cmd`, the mouse, the clipboard, the items of a picture, the scale, the default configuration and the build to download.
- `lines`: `hanji lines` prints no line for the families of a font where the default configuration describes none, which is so on Windows.

## Impact

- `crates/hanji-window`: the keys of `cmd` and of the modifiers, the messages of the mouse and of the wheel, the clipboard, three more items of a picture, and the scale with its fonts and sizes.
- `crates/hanji-app`: on Windows it waits for the answer of the window to a read of the clipboard, and pastes a file as Windows names it.
- `crates/hanji-configuration` and `configuration/`: the values of the default configuration that differ by system stand in one file for each system, and a folder is read as its system names it.
- `.github/workflows/windows.yml`: the tests of this unit, and on `develop` the optimised build with the file to download.
- `specs/windows/spec.md` and `specs/lines/spec.md`.
- macOS: the default configuration gives the values that it gives today, and the tests of macOS show it.
- Delegated runs: one for the search of the scenarios, and runs that build the parts.
- A look at hanji on a Windows computer of a person follows the merge: the person downloads the file of the build and starts `hanji.exe`. Nothing is put on that computer by another way.
