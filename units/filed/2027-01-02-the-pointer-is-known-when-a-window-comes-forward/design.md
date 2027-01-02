# Design

## The cause

`Canvas`, the view that draws the picture, has one tracking area for a window with the keyboard. AppKit calls `mouseMoved`, `mouseEntered` and `mouseExited` of the view for it. `Canvas` told its `hanji-app` the first and the last, and did nothing at the second. When the window lost the keyboard, `mouseExited` told that the pointer left. When the window got it back, or was shown for the first time, AppKit called `mouseEntered`, nothing was told, and the `hanji-app` knew of no pointer until the next move.

A press reaches `Canvas` also while the window is not active, as that of the right button, which leaves the other app in front, and a turn of the wheel does too. The `hanji-app` takes the place of each as the place of the pointer. AppKit calls no `mouseExited` after them, so that place stayed, and the row had its colour when the window became active with the pointer elsewhere.

`hanji.exe` tells each move that Windows tells it, and Windows tells one when a window comes under the pointer.

## The change

- `Canvas` tells a move at `mouseEntered` too. It is the same message as that of `mouseMoved`.
- `Canvas` keeps whether the `hanji-app` knows a place of the pointer, and tells once that the pointer left: at `mouseExited`, and when `Desk` tells it that the window lost the keyboard or got it.

Nothing of `hanji-app` changes.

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
| A press makes the window active, and another window gets the keyboard before the pointer moves | Nothing |
| A press makes the window active, and the pointer is outside at its next move | Nothing |
| A press makes the window active, the pointer moves inside by 3 points, and then leaves | `mouseEntered`, then `mouseExited` |

The last three rows come from the window of hanji itself, in the run 53209314757.

No `mouseEntered` came while a button was held. The covering window of another app is not settled: the window of the program had lost the keyboard to that app, and got it back in none of its looks.

## Decisions

- **The move that is told is that of `mouseEntered`, and `Desk` tells nothing by itself when its window becomes active.** AppKit says whether the pointer stands on the picture, also when another window covers it. Rejected: a message from `Desk` with the place that the window gives for the pointer. It would have to find out by itself whether another window lies between, and would run for a window whose picture the pointer is not on.
- **The window that loses the keyboard tells that the pointer left, also where AppKit does not.** After a press that made the window active AppKit calls `mouseExited` only when the pointer moved inside first.
- **The window that gets the keyboard ends a place that was told before.** AppKit calls `mouseEntered` after `windowDidBecomeKey`, so the place of a pointer that stands on the picture comes after it. A press that makes the window active is told after it too. Rejected: not to tell a press and the wheel while the window is not active. It would change what they do, which this unit leaves as it is. Rejected for both: that the `hanji-app` forgets the pointer when the window is not active. The same code serves Windows, where the order of the messages was not looked at.
- **A program in a terminal that asked for all moves is told of the pointer when the window becomes active**, as after a move, which tells nothing for the cell that the program was told last. It is so on Windows. The press that makes the window active is told to no program, as before.
- **A window that gets another place or size under a pointer that stands still stays as it is.** AppKit tells nothing of it. The next move tells the place. The finding of `window` holds it.

## The tests

The test program of the window does not become the active app by `activate()` on a Mac of GitHub, and macOS gives the main window another place when it is shown for the first time. The tests press in a window of their own first, ask whether the app is active, and give the main window its place before they put the pointer there.

Of the 14 tests, ten fail with the code of `develop` and all pass with this unit, in the run 53216779855. The other four hold what was right before: no place is told beside the window or under another one. In the run of every test 7 of 255 fail, and the same 7 failed on a Mac of GitHub before this unit.

## The other places

The sentence that the fault breaks: the `hanji-app` knows at each moment whether the pointer stands on the picture of its active window, and where.

| What changes it | Holds |
| --- | --- |
| A move, a drag, a press, a release, and the pointer leaving the picture | Yes, before this unit |
| A window that becomes active or is shown, and a `hanji-app` that starts under a window that is shown | With this unit |
| A window that is not active any more | Yes, before this unit, but for the press that made it active with no move after it. That one holds with this unit |
| A press or a turn of the wheel while the window is not active, and the window that becomes active after it | With this unit |
| A menu that closes after the pointer moved | Yes, before this unit |
| An active window that gets another place or size | No. The finding holds it |
| A pointer that leaves with its first move after the press that made the window active | No. The place of the press stays known until the pointer comes back or the window stops being active. Nothing was built for it: it was met in a test that sends the pointer from the press to the desktop in one step, and was not looked for with a mouse in a hand |
| Each of these on Windows | Yes for a window that comes forward and for the quick terminal, seen on a computer with Windows 11. The others were not looked at there |

## The questions of the design levels

- Screens: the shape and the colour for the pointer come earlier. No text, colour or size changes.
- Data, calls and services: none is touched.

## Scenario review

One run searched 1 requirement: 7 clauses, of which 2 were shown in part, and 2 behaviors.

The look at the built app found the press in a window that is not active, and the requirement became two: `The window program of macOS tells where the pointer stands when its window becomes active` and `The window program of macOS tells when the pointer stands on its picture no more`. A second run searched both: 12 clauses, of which 4 were not shown, 2 of them in part, and 4 behaviors.

Ended: 2027-01-01T21:45:00Z

Ended: 2027-01-01T23:17:07Z

Cut:

- `window` / `The window program of macOS tells where the pointer stands when its window becomes active`: written as one requirement, apart from `The window program of macOS shows the shape that the app gives`, because what the window program tells and what it shows are two behaviors.
- The sentence on a window that is not active any more, with its scenarios, was split off into `The window program of macOS tells when the pointer stands on its picture no more`.
- No scenario of the main spec was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The pointer beside the picture of the quick terminal | | `The pointer stands beside the window` names both windows |
| The half second counts from when the window became active | | `The quick terminal opens over another app`, `The main window comes forward` and `A window becomes active again and again` |
| The row under the old place of the pointer has its colour after the pointer went away while the window was not active | "When the window is not active any more, the window program tells that the pointer left" | `The pointer leaves a window that is not active` |
| The row has its colour when another window covers it | "or another window that would take a press lies between the two, a window that becomes active tells no place" | `Another window covers the row` |
| Another window over the quick terminal | | `Another window covers the row` names both windows |
| A window that lets presses through lies over the row, and the row has no colour | "another window that would take a press" | `A window that lets presses through lies over the row` |
| That the pointer left is told before anything else of it | | `The pointer stays where the right button was pressed` |
| No button keeps its colour | | `The pointer moves off the picture` names the button for a new tab |
| The first move after the press that made the window active leads out of it | | `The first move after the press that brought the window forward leads out of it` |

Asked:

- none. The view of the trial heard nothing under a covering window, and the main spec gives the colour to a node under the pointer alone. Whether a program in the terminal is told of the place is decided above, and `A program asked for all moves` shows it.

Dropped:

- The row that was pressed with the right button has its colour and the hand while the other app is in front: "and the window is active" of `A node under the pointer shows its colour for that` forbids the colour, and the scenario `A window that is not active` of `The shape of the mouse tells what a press does` forbids the hand.
- A selection stops when the pointer is drawn beyond the edge with the button held: `A drag above the first row scrolls back` rejects it, and this unit does not change when AppKit calls `mouseExited`.

Not searched: what the two searches added, and `The wheel over a window that is not active`. A reading of the code after the searches found that case of the sentence on a place that was told while the window was not active, which stood already and did not change.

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

No run looked. A run starts the built product from a folder on the computer of a person, and hanji for macOS takes the pointer, the keyboard and the screen of that person, and its identifier is the one of the hanji that they use. What the unit changes was looked at in the built app on a Mac of GitHub instead, in the run 53219399852, by a program that put the pointer in its place, brought the app forward and read the shape before it moved the pointer again. The app of `develop` was looked at in the same way in that run.

| The pointer stood | `develop` | This unit |
| --- | --- | --- |
| Where the quick terminal opened over TextEdit, for the first time and once more | The arrow | The text shape both times |
| On the row of a tab that is not shown, as hanji came in front of Finder | The arrow | The hand, and the row had its colour |
| On the row of the shown tab | The arrow | The hand |
| On the button for a new tab | The hand. Why it was right there was not looked for | The hand |
| On the terminal of the main window | The arrow | The text shape |
| On the desktop beside the window | The arrow | The arrow |
| Where the row of a tab stood once hanji was started again | The arrow | The hand, and the row had its colour |
| On the desktop, after a press of the left button, a press of the right button and a turn of the wheel on the row of a tab while Finder was in front | The arrow, and the row had its colour each time | The arrow, and the row had no colour for the pointer |

After a move of 3 points the shape of this unit was the same in each case. A program that asked for all moves got one report as the window came forward with the pointer on another cell, and none with the pointer on the cell that it was told last. The app was brought forward by `open`, and not by Command-Tab. The press of the left button that a program makes leaves Finder in front there, also when it is in the title of TextEdit. So that run shows no press that brings hanji forward, which the tests of the window do.

No run read or used the change for a press and for the wheel in a window that is not active: both were found after the look before the build.

Ended: 2027-01-02T00:32:44Z

## Not verified

- A mouse of a person on a Mac, and Command-Tab.
- A window of another app that covers the place. A panel of the same app was tried.

