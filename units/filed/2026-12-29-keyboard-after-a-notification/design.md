# Design: the keyboard after a notification on Windows

## Context

The window program handles each message of Windows in one function that it gives to `windows-window`. The app wakes the window with a request for a paint, and the window program reads the orders of the app while it handles that paint.

`WM_SETFOCUS` and `WM_KILLFOCUS` say who has the keyboard. On the first, `hanji.exe` tells the app that the window is active and tells the input method that its text has the focus.

## The fault

1. **The reason.** The spec `windows` promises, in "The window of Windows comes to the front on the order to show it", that the keys that the person types after a press on a notification reach hanji, and shows it with a line that reaches the terminal of the tab.
2. **The scenario that shows it.** WHEN the person presses the notification of a tab behind another one, while the window of another program is in front, and strikes a letter, THEN the letter stands at the prompt. It failed on a PC with Windows 11, build 26300: the window was in front, Windows named it as the window with the focus, the cursor was an outline, and no letter came.
3. **The cause at its full width.** `SetForegroundWindow` sends `WM_SETFOCUS` before it returns. The window program calls it while it handles a paint. `windows-window` gives a message that comes while another one is handled to the default procedure of Windows, and not to the function of the program. So `hanji.exe` did not learn that it had the keyboard. The test of the order to show the window looked at the size alone. The design of the notifications named the click as not tested by a run, and the look at it on a PC pressed the notification and typed nothing after it.
4. **The kind.** An act at a moment between two others: the focus comes while an order is followed.
5. **The proposition.** What the window program holds of a state that Windows owns is what Windows says of it after each order was followed.
6. **The other places.** Of the states that Windows owns, the calls that the window program makes while it handles a message can change these. They are readings of the code.

   | State | What changes it while a message is handled | What it gives |
   | --- | --- | --- |
   | Who has the keyboard | `SetForegroundWindow` | Broken. It is the fault |
   | The size | `SetWindowPos` | Held. Each of its callers reads the size from Windows after the call |
   | The scale of the display | `SetWindowPos` | Held. The window is placed inside the display on which most of it stands |
   | Whether the window can be seen | `ShowWindowAsync` | Held. The call posts its work, and each paint compares |
   | Whether the mouse is captured | `SetCapture` | Held. The program makes the call itself and keeps what it gives |

## Decisions

### The window program asks who has the keyboard, and does not wait to be told

After the orders of the app were followed, in a paint and at each tick, `hanji.exe` asks Windows with `GetForegroundWindow` whether its window is the one in front, which gets the keys. When the answer differs from what it holds, it does what the message would have done. The two messages stay, because they come at once.

Reason: the message can be lost whenever Windows sends it inside another one, and the comparison is right whatever sent it. The window program compares in the same way whether it can be seen.

Rejected:

- To ask with `GetFocus`. It names the window that has the focus among the windows of its own thread, also while another program is in front. With the front locked, and with a menu open in the window in front, the refused order left the focus of the thread on the window of hanji, and the app was told that the window is active (run 52460245331).
- To call `SetForegroundWindow` on a thread of its own. The message would then come by itself and not inside another one. It cures this call alone, and a loss of the focus inside another message would still go unseen.
- To set the state to active after the call. Windows does not always give the front, and the window would then show a filled cursor without the keyboard.

## The questions of the design levels

This unit touches the level code. It draws nothing new and adds no text that a person reads.

| Question | Answer | Where it is checked |
| --- | --- | --- |
| Is the responsibility clear? | The desk holds who has the keyboard. Gaining and losing it are one function each, for the message and for the comparison | `windows`: "Another window gets the keyboard" |
| Are external values kept apart? | No value from outside the program is read | Not applicable |
| Does success also hold on the combined path? | The test starts the real window program, lets it come to the front from behind another window and strikes a key | `windows`: "The order to show the window behind another one" |

## Risks

- During up to half a second, the time between two ticks, hanji can hold the wrong answer when the message was lost and no order came. Before this unit it held it until the focus changed again.

## What ran where

The tests run on each change on Windows Server 2025. A press on a notification cannot be made there, so "Hangul after a press on a notification" was looked at by hand on a PC with Windows 11, build 26300, with the program of this change. After the press the letter `q` stood at the prompt of the tab, and in a second look `한` stood there in work and then `한국`.

## Scenario review

1 requirement with 3 scenarios was searched. The run returned 5 clauses, of which 2 were shown in part and none was without a scenario, and 2 behaviors that every scenario passed.

Ended: 2026-12-29T05:52:41Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The window is told as active at a change that no order made, and before a key is struck | "without waiting for a key" | "The person goes back to the window", and the words "before the key is struck" in "The order to show the window behind another one" |
| The change to not active on an order | | "The order to minimise the window" |
| The window is told as active after an order to show it, though Windows did not give it the front | "it is not active at any other time" | "Windows keeps the other window in front" |
| The window loses the keyboard, no other window gets it, and the app is told nothing | "also when no window gets them" | "The order to minimise the window" |

Asked:

- none

Dropped:

- none

Not searched: "Windows keeps the other window in front", "The person goes back to the window", "The order to minimise the window", and the words that were added to the sentences and to the first scenario

## Domains read

- `domains/windows-app-windows` of Home: when Windows gives the front to a program, and the order of the messages of a text that is in work.
