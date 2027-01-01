# Design

## The cause

`Canvas`, the view that draws the picture, has one tracking area for a window with the keyboard. AppKit calls `mouseMoved`, `mouseEntered` and `mouseExited` of the view for it. `Canvas` told its `hanji-app` the first and the last, and did nothing at the second. When the window lost the keyboard, `mouseExited` told that the pointer left. When the window got it back, or was shown for the first time, AppKit called `mouseEntered`, nothing was told, and the `hanji-app` knew of no pointer until the next move.

`hanji.exe` tells each move that Windows tells it, and Windows tells one when a window comes under the pointer.

## The change

- `Canvas` tells a move at `mouseEntered` too. It is the same message as that of `mouseMoved`.

Nothing else of the program changes, and nothing of `hanji-app`.

## What AppKit tells

A program with windows of its own and the tracking area of `Canvas` ran on a Mac of GitHub with macOS 26, in the runs 53200010470, 53201438800 and 53202566115. The pointer stood still in each row but those that name a move of it.

| What happened | What the view heard |
| --- | --- |
| The window gets the keyboard, or is shown with it | `mouseEntered`, once |
| A panel is shown over another app, and again after it was hidden | `mouseEntered`, once each time |
| The tracking area is made after the window was shown, or made anew | `mouseEntered`, once |
| The active window comes under the pointer | `mouseEntered`, once |
| Another window gets the keyboard, or the panel is hidden | `mouseExited`, once |
| The person presses in the window of an app that is not active | The press and the release, and no `mouseEntered` |
| A menu closes after the pointer moved | `mouseMoved`, twice |
| A panel of the same app covers the place, and the window gets the keyboard | Nothing |
| The active window gets another place or size, and the pointer is still inside | Nothing |

No `mouseEntered` came while a button was held. The covering window of another app is not settled: the window of the program had lost the keyboard to that app, and got it back in none of its looks.

## Decisions

- **The move that is told is that of `mouseEntered`, and `Desk` tells nothing by itself when its window becomes active.** AppKit says whether the pointer stands on the picture, also when another window covers it. Rejected: a message from `Desk` with the place that the window gives for the pointer. It would have to find out by itself whether another window lies between, and would run for a window whose picture the pointer is not on.
- **A program in a terminal that asked for all moves is told of the pointer when the window becomes active**, as after a move. It is so on Windows. The press that makes the window active is told to no program, as before.
- **A window that gets another place or size under a pointer that stands still stays as it is.** AppKit tells nothing of it. The next move tells the place. The finding of `window` holds it.

## The other places

The sentence that the fault breaks: the `hanji-app` knows at each moment whether the pointer stands on the picture of its active window, and where.

| What changes it | Holds |
| --- | --- |
| A move, a drag, a press, a release, and the pointer leaving the picture | Yes, before this unit |
| A window that becomes active or is shown, and a `hanji-app` that starts under a window that is shown | With this unit |
| A window that is not active any more | Yes, before this unit |
| A menu that closes after the pointer moved | Yes, before this unit |
| An active window that gets another place or size | No. The finding holds it |
| Each of these on Windows | Yes for a window that comes forward and for the quick terminal, seen on a computer with Windows 11. The others were not looked at there |

## The questions of the design levels

- Screens: the shape and the colour for the pointer come earlier. No text, colour or size changes.
- Data, calls and services: none is touched.

## Scenario review

One run searched 1 requirement: 7 clauses, of which 2 were shown in part, and 2 behaviors.

Ended: 2027-01-01T21:45:00Z

Cut:

- `window` / `The window program of macOS tells where the pointer stands when its window becomes active`: written as one requirement, apart from `The window program of macOS shows the shape that the app gives`, because what the window program tells and what it shows are two behaviors.
- No scenario of the main spec was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The pointer beside the picture of the quick terminal | | `The pointer stands beside the window` names both windows |
| The half second counts from when the window became active | | `The quick terminal opens over another app`, `The main window comes forward` and `A window becomes active again and again` |
| The row under the old place of the pointer has its colour after the pointer went away while the window was not active | "When the window is not active any more, the window program tells that the pointer left" | `The pointer leaves a window that is not active` |
| The row has its colour when another window covers it | "or another window lies between the two, a window that becomes active tells no place" | `Another window covers the row` |

Asked:

- none. The view of the trial heard nothing under a covering window, and the main spec gives the colour to a node under the pointer alone.

Dropped:

- none

Not searched: the two sentences and the two scenarios that the search added, and the case of `The main window comes forward` in which hanji is started again, which the look before the build added.

## Use as the user

### Before the build

One run that had only the text of What Changes, the users and what they came for read it as a developer with several agents on a Mac, who uses Ghostty with herdr today. Which moment the developer meant who said that the mouse does not change is not recorded, and the brief said so.

| Returned | What was done |
| --- | --- |
| Whether the change answers the developer who said that the mouse does not change over what can be clicked | Left. The main spec `window` names each thing that has the hand in "The shape of the mouse tells what a press does", and two units before this one made and mended it |
| The first window of a started hanji under a still pointer | The proposal names the start, and `The main window comes forward` has the case |
| The quick terminal closes over the window of hanji | The proposal names it, and `A window becomes active again and again` shows it |
| The colour of a row in the quick terminal | Left. "The quick terminal draws the terminal alone" answers it: it has no row |
| The quick terminal coming in from the edge | Left. It stands in its place at once, and no movement is drawn |
| What a press on a row of a window behind does | Left. "The press that moves the focus is not reported" answers it |
| The colour of the row under the pointer beside that of the open tab | Left. "A node under the pointer shows its colour for that" and the looks of the catalog answer it, and this unit does not change them |
| The shape after the quick terminal closed over another app | Left. "The window program of macOS shows the shape that the app gives" answers it: outside the window the shape is what macOS gives |
| The colour and the hand as the window stops being active | Left. "A node under the pointer shows its colour for that" and "The shape of the mouse tells what a press does" answer it |
| The list changes under a pointer that stands still | Left. `Something else comes under a pointer that stands still` answers it |
| How the version with this change arrives, and the running agents | Left. This unit changes nothing of an update |

### After the build

No run looked. A run starts the built product from a folder on the computer of a person, and hanji for macOS takes the pointer, the keyboard and the screen of that person, and its identifier is the one of the hanji that they use. What the unit changes was looked at in the built app on a Mac of GitHub instead, in the run 53202908023, by a program that put the pointer in its place, brought the app forward and read the shape before it moved the pointer again.

| The pointer stood | The shape before | The shape after, without a move |
| --- | --- | --- |
| Where the quick terminal opened over TextEdit, for the first time and once more | The arrow | The text shape both times |
| On the row of a tab that is not shown, as hanji came in front of Finder | The arrow | The hand, and the row had its colour |
| On the row of the shown tab, and on the button for a new tab | The arrow | The hand |
| On the terminal of the main window | The arrow | The text shape |
| On the desktop beside the window | The arrow | The arrow |
| Where the row of a tab stood once hanji was started again | The arrow | The hand, and the row had its colour |

After a move of 3 points the shape was the same in each case. The app was brought forward by `open`, and not by Command-Tab.

Ended: 2027-01-01T21:50:16Z

## Not verified

- A mouse of a person on a Mac, and Command-Tab.
- A window of another app that covers the place. A panel of the same app was tried.

