# Design

## Context

The window program of Windows gives a notification under the identity `kr.co.salesmaker.hanji`, and writes the value `DisplayName` under the key of that identity in the registry of the user, because Windows shows no banner for an identity without it. The unit `notifications-on-windows` left the icon out, with the reason that the programs had none. The unit `an-icon-of-hanji-on-windows` gave the programs theirs as a resource, which Windows does not read for a notification.

## What a trial showed

On a PC with Windows 11, build 26300, at the scale 100 percent, notifications were given under identities made for the trial, each with a `DisplayName`, and a picture of the corner of the screen was taken for each.

| The value `IconUri` | What stood beside the name |
| --- | --- |
| None | The picture that Windows gives a program without an icon |
| The path of `hanji.exe`, which holds the icon as a resource | Nothing, an empty place |
| The path of a PNG of 64 pixels | The icon |
| The path of a PNG of 256 pixels | The icon |
| None, and after a first notification the path of a PNG of 256 pixels | The icon, on the next notification |

So Windows wants a file of a picture, and an identity that gave notifications before takes the icon without anything else. A banner whose value names what Windows cannot draw has an empty place, which is worse than the picture of a program without an icon. That is why the value is written only after the file is there.

## Decisions

### The window program holds the picture and writes it into the folder of hanji

`hanji.exe` holds the bytes of the picture and writes them to `%LOCALAPPDATA%\hanji\hanji.png`, the folder that holds the records of the tabs.

Reason: nothing but the window program then knows of the picture, and a hanji that was unpacked from the programs of a run has the icon as an installed one does.

Left out: a file beside the programs. The installer, its script, the artifact of the workflow and the update would each have to carry one more file, and each of them has a list of files and a test of it.

Left out: the folder for temporary files. Windows and its person empty it, and the icon of the notifications that the notification center still holds would go.

### A hanji with a folder of its own writes the same file

The path is the same for a hanji that was started with `--folder`, because the key of the registry is one for the user. With a path in the folder of a trial, the icon of the hanji in use would be gone with that folder.

### The file is compared before it is written

The notifier reads the file and writes it only when its bytes are others. Two window programs of one user, such as the one in use and one of a trial, then do not write a file that Windows may be reading.

What this leaves: when two programs hold different pictures, the one that asked last wins. They show the same key and the same name today.

### A write that breaks off is mended by the next one

A write that ends in the middle, such as on a full disk, leaves a file that is no picture, and a value of before then names it. Each question of the app compares the file again and writes it anew. Left out: a second file that is renamed over the first, which Windows may hold open.

### A picture that is not there is no reason to say that nothing is allowed

Without the name Windows shows no banner, so the answer is that nothing is allowed. Without the picture Windows shows the banner, so the answer stays what it is.

### One picture of 256 pixels

Windows scales the picture to the place beside the name. 256 pixels are enough for the largest scale of a display, and the resource file holds a picture of that size already, so the command makes no new one.

### The command writes the picture, and the test compares dots

The crate `png`, with which the command already reads `bundle/icon.png`, writes the picture. Its bytes may change with a version of the crate while the dots stay, so the test compares the dots.

## The questions of the design levels

- **Who owns the data.** The window program owns the file and the value. No other program of hanji reads either.
- **Partial failure.** The file is there and the value is not written: Windows shows what it showed before, and the next question writes it. The value is there and the file was taken away by someone: the app asks before each notification, so the file is there again before the next one.
- **Compatibility.** A version before this one leaves the value and the file as they are, and its notifications show the icon.
- **Content.** No word changes.

## Which test shows what

The tests of the notifier run on the Windows of GitHub with an identity and a folder of their own, and one test runs the window program itself. No test there draws a banner that is read. "A banner on the screen" is shown by a picture of the screen of a PC with Windows 11.

## Scenario review

Two requirements with nine scenarios were searched. The run returned 15 clauses, four of them not shown, and three behaviors.

Ended: 2027-01-02T01:20:38Z

Cut:

- none. The delta adds two requirements and changes none of the main spec

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The value is written after the file | none | The order was taken out of the requirement. What it was for stands in it: no value is written where the file cannot be |
| The picture stands on each notification | none | "A banner on the screen" has two notifications, one after the other. The sentence speaks of the banner, and not of the notification center, which nobody looked at |
| The command writes the picture, and does not only leave the one that is there | none | "The picture of the repository" begins in a folder without the picture |
| The picture is a PNG | none | The same scenario |
| The value cannot be written, and the answer is that nothing is allowed | "When the picture cannot be put in its place, the notifications come as they do today", of the proposal | The requirement names the value beside the file, and "The value cannot be written" |
| The picture of another version stands there with its value, the file cannot be written, and nothing says what becomes of the value | none | The requirement says that the value stays, and "The picture cannot be written over the one of another version". An old icon of hanji tells more than the picture of a program without one |
| The command writes a PNG without compression, of 262 KB | The size that the proposal names | The requirement gives a limit of 50,000 bytes, and "The picture of the repository" |

Asked:

- none

Dropped:

- none

Not searched: the sentence on a value that cannot be written and on one that stays, the limit of the size, and the scenarios "The picture cannot be written over the one of another version" and "The value cannot be written".

## Use as the user

### The look before the build

The run was handed a developer with agents in tabs of hanji on Windows 11, what they use today (Windows Terminal with WSL 2 and herdr), what they came for, and the sections on what changes and what stays out of the proposal in its first version. Not recorded was what they expect of the icon.

| What the run met | What was done |
| --- | --- |
| Whether the first notification after an update, and the first one of a new hanji, has the icon | It has, because the app asks Windows before each notification that it gives. The proposal says so |
| Whether hanji tries again, and whether anything tells the person, when the picture could not be put in its place | It tries before each notification and says nothing. The proposal says so |
| A person empties the folder | The picture is there again before the next notification. The proposal says so |
| The uninstaller leaves the file | Left. The spec `installer-for-windows` has the folder stay with the records of the tabs, and the question of the uninstaller says that they stay |
| What the taskbar, Alt+Tab and the start menu show | The button on the taskbar shows the icon already, by the spec `windows`. The start menu and Alt+Tab are in no spec and were not looked at |
| The icon tells the program and not the agent | Left. The title is the name of the tab, and the last line says what it asks for, by the spec `attention` |
| How the sheet stands out on a light and on a dark banner | Seen on the light one. The dark one is under "Not verified" |
| Older notifications in the notification center after an update | There are none. The window program takes the ones before away when it starts, by the spec `windows` |
| Whether the settings of Windows show the icon in their list | Under "Not verified" |

Ended: 2027-01-02T01:20:38Z

### The look after the build

No run made one. A person meets the change on the screen of a PC with Windows, and the run has none: this Mac cannot start the program, and the one PC at hand is the computer of a person. The lead session started the built programs there while nobody used it, and took the pictures that "A banner on the screen" asks for.

## Not verified

- The banner in the dark look of Windows, at another scale than 100 percent, and on Windows 10.
- The icon in the notification center, in the list of the settings of Windows, in the start menu and in Alt+Tab.
- Whether Windows draws a new picture when a later version writes another one under the same path.
