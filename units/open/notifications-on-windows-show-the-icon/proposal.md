# Notifications on Windows show the icon of hanji

## Why

When a tab asks for its person on Windows, a banner with the name `hanji` comes to the lower right corner of the screen. Beside the name stands the picture that Windows gives a program without an icon, by a picture of the screen of a PC with Windows 11. The unit that brought the notifications accepted it, because the programs for Windows had no icon then. They have one now, on the taskbar, in the start menu and on their files, and the notification is the one place where a person meets hanji without it. Banners of several programs come to the same corner, and the icon is what tells them apart before a word is read.

## What Changes

- **A notification of hanji on Windows shows the icon of hanji** beside the name: the sheet of light paper with the dark prompt sign.
- It does so from the first notification on, of a hanji that is new on a PC and of one that gave notifications before. The person does nothing for it.
- hanji puts the picture in its place before each notification that a tab calls for. A person who empties the folder gets it back with the next one.
- When the picture cannot be put in its place, the notifications come as they do today, and hanji says nothing of it.

## What it costs

- hanji writes one file of about 10 KB, `%LOCALAPPDATA%\hanji\hanji.png`, and one more value in the key of the registry that already holds its name. The uninstaller takes the key away. The file stays with the records of the tabs and the logs, in the folder that the uninstaller leaves.
- `hanji.exe` grows by the size of that file.
- A person who changes `bundle/icon.png` runs the command that makes the resource file of the icon, which makes this picture too, and commits both.

## What stays out

- macOS. It shows the icon of the app on a notification by itself.
- The title, the lines and the sound of a notification.
- The title bar of the window on Windows, which shows no icon of hanji. The spec `windows` says why.

## Capabilities

### Modified Capabilities

- `windows`: two requirements are added, on the icon of a notification and on the picture that the repository holds for it.

## Impact

- `crates/hanji-window`: the notifier writes the picture and its path, and the command `write_the_icon` makes the picture.
- The door is a two-way one. After a revert, the value and the file stay on a computer that ran the new version, and Windows goes on showing the icon from them.
