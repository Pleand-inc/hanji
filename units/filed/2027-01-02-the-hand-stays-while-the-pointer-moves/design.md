# Design

## The cause

`window.acceptsMouseMovedEvents` was `true` for both windows. AppKit then hands each movement of the pointer also to the view that has the keyboard. That view is `Input`, an `NSTextView`, which sets the text cursor at each movement. hanji tells the window a shape only when it is another one than before, so nothing set the shape of hanji again.

A trial on a Mac of GitHub (macOS 26) showed it in the built app. With the line, the hand over the row of a tab was gone after a further movement of 3 points. Without the line, and with nothing else changed, the shape stayed over each of six places. A second trial, of the app built from this change, read the shape at four steps of 3 points each: the hand over the row of a tab, before and after a press, and over the button for a new tab; the text cursor over the terminal; the arrow over the empty part of the list, over the title, over a menu of macOS and outside the window.

## The change

- `Desk` does not set `acceptsMouseMovedEvents` any more. The picture hears of each movement through the tracking area of `Canvas`, which takes the movements in a window that does not accept them elsewhere.

## Decisions

- **The line goes, and nothing is added.** One place sets the shape over the picture, the cursor rectangle of `Canvas`. Rejected: `Input` with an empty `mouseMoved(with:)`. The unit on the shape of the mouse tried that body, with two others, against the I-beam of the tracking area of a text view, and the I-beam still came. Not tried against the movements that this unit is about.
- Why the line was set is not recorded. It stands in the first commit of the public repository.
- **The requirement names where the shape is that of macOS**: the title and the edges, a menu of macOS over the picture, and outside the window. It named only the first two, and the sentence on the movements would have had no end at the edge of the picture.

## Why it was not found before

- The spec had a scenario for a pointer that stands still, and none for one that moves on.
- The test made a window of its own, which did not set the line and in which `Input` did not have the keyboard. The new tests take the two windows of the program. The app of the tests shows no icon in the Dock and is not active by itself, so the test of the main window makes it active first: without that the window does not have the keyboard, and the test would pass with the line too.
- The checks of a pull request do not run the Swift tests of the window program.

## The other places

- The main window and the quick terminal are laid out by one function, so the line was in force in both. A third trial looked at the quick terminal of the built app, at four steps of 3 points each: over its terminal the shape is the text cursor while hanji is active, over another app with the keyboard, and after a click into it, and the arrow while another app has the keyboard, as the spec has it for a window that is not active.
- When the quick terminal opens over another app under a pointer that stands still, the shape stays the arrow until the pointer moves. The spec promises the shape of what stands under the pointer. This unit does not change that moment, and the finding of `window` holds it.

Read from the code, and not run:

- `Input` takes no tracking area and sets no cursor rectangle of its own over the picture that stands under the pointer, which the test "The place where a text is typed" holds.
- The window program of Windows has no text view.

## The questions of the design levels

- Screens: the shape alone changes. No text, colour or size does.
- Data, calls and services: none is touched.

## Scenario review

One run searched 1 requirement: 7 clauses, of which 2 were shown in part, and 2 behaviors.

Ended: 2027-01-01T12:05:03Z

Cut:

- `window` / `The window program of macOS shows the shape that the app gives`: its first sentence was split, so that the shape under a moving pointer and the change under one that stands still are each a clause.
- `window` / `The pointer moves on`: written, because no scenario moved the pointer over the picture after a shape was given.
- No scenario of the main spec was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The shape stays also over the picture of the quick terminal | | `The pointer moves on` names both windows |
| The change comes at once | | `Each shape` names half a second |
| The hand stays when the pointer leaves the window | "outside the window, the shape is what macOS gives there" | `The pointer leaves the picture` |
| The hand stays over a menu of macOS that lies over the picture | "over a menu of macOS that lies over the picture" | `The pointer leaves the picture` |

Asked:

- none

Dropped:

- none

Not searched: the two sentences and the scenario that the search itself added.

## Use as the user

### Before the build

One run that had only the text of What Changes, the users and what they came for read it as a developer with several agents on a Mac, who uses Ghostty with herdr today. Nothing that it was to have was without a record.

It found no place in the main act: the hand stays on the row of a tab while the pointer moves on over it. What it returned as left unsaid:

| Returned | What was done |
| --- | --- |
| Which things show the hand; the hand over a link while Command is held; when the hand goes; the shape under a pointer that stands still while the list changes; the shape after another app was in front; the shape over a program that asked for the mouse | Left. The main spec `window` answers each in "The shape of the mouse tells what a press does", which this unit does not change |
| The shape after a press on a row | Left. "The shape of the mouse stays from a press to its release" answers it, and the trial in the built app looked at it |
| The way back from the title and the edges | Left. The scenario "The title and the edges" has a test that comes back |
| Where "the picture" ends, and menus | The requirement now names a menu of macOS and the place outside the window |
| The shape when the quick terminal opens or closes under a pointer that stands still | Left as a finding. The spec gives an active window the shape of what stands under the pointer, and the built app shows the arrow until the pointer moves |
| How the version with this change arrives | Left. This unit changes nothing of an update |

### After the build

No run looked. A run starts the built product from a folder on the computer of a person, and hanji for macOS takes the pointer, the keyboard and the screen of that person, and its identifier is the one of the hanji that they use. What the unit changes was looked at in the built app on a Mac of GitHub instead, by a program that moved the pointer and read its shape.

Ended: 2027-01-01T12:27:24Z

## Not verified

- A mouse of a person on a Mac. The trial moved the pointer by events that a program sent.
- Why one of five runs of the test program with the line that this unit takes out ended with SIGTRAP, before it told a result. Each of five runs without the line went to its end.
