# Design: the state of the window is asked of Windows

## Context

The window program of Windows is written on the crate `windows-window` 0.101.0. While its handler of messages runs, that crate gives each further message for the window to `DefWindowProcW` and does not call the handler (`dispatching` in `src/window.rs` of the crate). A call that the handler makes, such as `SetForegroundWindow`, `SetWindowPos` or `ShowWindow`, sends messages before it returns, and those are the ones that are missed.

The desk (`crates/hanji-window/src/windows/desk.rs`) kept the state of the window from the messages: a message changed the state that it held. Two parts were also asked of Windows at a paint and twice a second, whether the window has the keyboard and whether it is shown, each because a message of it had been missed before.

## The fault

1. **The reason.** The app acts on what it is told of the window: it lights the focus of the terminal, sends the keys to a tab, and draws for a size. Each requirement on the window rests on that being so. When a message is missed, the app is told a state that is not so.
2. **The scenarios that show it.** A click on a notification brought the window to the front in a handler, and no key reached a tab afterwards. That one was mended with a question of its own. A time of a double click that another program sets without a message is never told: `a_time_of_a_double_click_that_no_message_told_reaches_the_app` is the test of it.
3. **The cause at its full width.** The desk took a message for the state. No requirement said where the state comes from. The tests changed the window from outside, where each message arrives, and not in a handler. The first mending asked for the one part that had failed.
4. **The kind.** Order: it needs a change between the start and the end of a handler.
5. **The proposition.** What hanji takes for the state of its window is what Windows answers when it is asked.
6. **The places.** Each state of the window that the program holds, by a reading of `crates/hanji-window/src/windows/`:

| The state | How it was learned | Now |
| --- | --- | --- |
| Who has the keyboard | Two messages, and asked at a paint and twice a second | Asked |
| The size, and whether the window is shown | One message, and at a paint only that it is shown | Asked |
| Whether it is dragged | Two messages | Asked |
| The scale | One message | Its message, and asked |
| Whether the window holds the mouse, and with it the buttons that are held | One message | Asked |
| Whether a menu is open | Two messages | Asked |
| The time of a double click, the look of the apps, the lines of a notch | One message | Its message, and read twice a second |
| The keys that are held | Asked at each key | As before |
| The handle of the menu of the window | Asked each time the menus are written | As before |
| What the window program opened: a menu, a dialog | Its own record | As before |

## What Windows answers

A trial ran before the code was written, on a computer of GitHub with Windows 10.0.26100 and on a PC with Windows 11 of the build 10.0.26300. A window printed, for each message and after each change that it made in a handler, what `GetGUIThreadInfo`, `GetForegroundWindow`, `IsIconic`, `GetClientRect` and `GetDpiForWindow` answered. The two gave the same answers.

| The act | What was told | What Windows answered |
| --- | --- | --- |
| `SetWindowPos` in a handler | No `WM_SIZE` | The new size, as soon as the call returned |
| `SetForegroundWindow` in a handler | No `WM_SETFOCUS` | In front, with the focus |
| Minimised in a handler | No `WM_SIZE`, no `WM_KILLFOCUS` | Minimised, not in front, without the focus |
| Minimised in a handler with a button held | No `WM_CAPTURECHANGED` | The window does not hold the mouse |
| A menu opens | `WM_ENTERMENULOOP` | In a menu, already at that message |
| A menu ends | `WM_EXITMENULOOP` | Still in a menu at that message, and no longer at the next one |
| An edge is dragged | `WM_ENTERSIZEMOVE`, `WM_EXITSIZEMOVE` | Dragged at the first, no longer at the second |

What `GetDpiForWindow` answers when the scale changes was not seen: neither display had another scale.

## Decisions

### One place asks after each message, and what follows from a change starts there

`Desk::take` handles a message and then compares what Windows answers with the state that was followed last. It takes the first part that differs, follows it, and asks again, until nothing differs. Following a change can change the window itself, as when a window that was dragged too small gets its smallest size; the next question finds that too.

Reason: a message is missed only while a handler runs. A question at the end of each handler comes after every such message.

Rejected: a question of its own for each part that is found missing, as was done for the keyboard. It mends the part that failed and leaves the others. Rejected: keeping the missed messages and handling them later. The crate does not tell of them, and a crate of our own in its place would need `unsafe`, which hanji does not hold.

### The window has the keyboard when it is in front and has the focus

The question takes both: `GetForegroundWindow` names the window, and the focus of its thread is on it.

Reason: each alone answers wrongly at some moment. The focus of a thread stays on its window while Windows keeps another window in front. A window that comes to the front is in front before it has the focus: at the start of the window of the trial on the PC, Windows answered that it is in front 10 milliseconds before it answered that it has the focus. With the front alone, the input method was told that the window has the keyboard earlier than with the message of the focus, which was the moment before this change. On the PC with Windows 11 one run of 20 tests of the Korean input method then failed, because the Hangul key had not turned Hangul on, and a second run of 21 passed. Whether the earlier moment was its cause was not shown.

### The parts are followed in one order

First the mouse, then a menu, the keyboard, the scale, the size, and last the drag. What is held is let go before the app is told that the window lost the keyboard. The size is followed before the end of a drag, because the end of a drag decides from the size whether the window is too small.

### Eight messages become one that asks for a paint

The messages of the size, the keyboard, a menu, a drag and the mouse say only `TheStateChanged`. The desk asks for a paint at each of them, so that a second question comes soon after: at the end of a menu Windows still answers that the menu is open.

### The scale is taken from its message too

`WM_DPICHANGED` carries the new scale, and the desk uses it as before. The question finds a scale whose message was missed.

Reason: what Windows answers in the handler of that message was not seen, and the message is where Windows documents the new scale.

### The settings are read twice a second

`SetDoubleClickTime` sends no message, and the message of the other settings can be missed like each other one. The timer that the desk has already reads the two values of the registry and the time.

### A question that Windows refuses changes nothing

When one of the calls fails, the desk goes on with the state that it followed last, and asks again at the next message. A terminal does not end because a question was refused.

### What the question costs

The six calls together took between 0.57 and 0.60 microseconds on the PC with Windows 11, in five runs of 20,000 questions from a small program. Reading one value of the registry from PowerShell took 104 microseconds.

### The app is told the state at the first answer

The desk tells the state after each message when it differs from the one that it told last, and nothing was told before the first.

Reason: a window that starts minimised answers what the desk takes for a new window, so no part differs, and the app would be told nothing until a setting was read.

### A change that came and went within one message is not told

Reason: the app acts on the state that is so. What such a change could leave behind is Shift, Control or Alt that went up while another window had the keyboard; which of them are held is asked of Windows at the next key.

## Which test shows what

The scenario "Each part changes while a message is handled" and the one after it are shown by tests that write the answers of Windows by hand (`tests/window/state_in_windows.rs`), because no computer of the tests has a display whose scale can be changed. The others run the window program on Windows.

## Risks

- A menu that ends and another that opens with no message between them is seen as one menu. Nothing is held or typed between the two without a message, so nothing is left to let go.
- The question speaks of the thread of the window. A dialog that the window program opens on the same thread is in front of the window, and the window is then told as not active, as before.

## Scenario review

One run searched 2 requirements with 9 scenarios. It returned 8 clauses, 7 of them not shown or shown in part, and 4 behaviors.

Ended: 2026-12-29T07:22:53Z

Cut:

- Requirement "What hanji tells of its window on Windows is what Windows answers": the reading of the settings was split off into the requirement "What the person set in Windows is read again while hanji runs", because it is another behavior with another moment.
- Requirement "What hanji tells of its window on Windows is what Windows answers": the scenario "The scale changes while a message is handled" was written, because the clause on the scale had none. The review put it into the scenario "Each part changes while a message is handled".
- Requirement "What hanji tells of its window on Windows is what Windows answers": the scenario "A message that changes nothing" was written with the sentence that it shows.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| It asks after each message for the mouse, a menu, a drag and whether the window is shown | | "Each part changes while a message is handled" |
| The change came while another message was handled, for the mouse, a menu, a drag and whether the window is shown | | "Each part changes while a message is handled" |
| It does what belongs to the change, and tells the app: the start of a drag, a drag of the window itself, the window shown again | The sentence that names what the app is told | "An edge is dragged too far", "The window is moved by its title", "The window leaves the screen under a held button" |
| A window that starts minimised is told nothing | "It tells the app at its first answer" | "hanji starts minimised" |
| At least once a second | | "A time of a double click that no message told" |
| The look of the apps and the lines of a notch are read, and nothing is done with them | "A value that changed is used from then on" | "A look of the apps that no message told", "The lines of a notch that no message told" |

Asked:

- none

Dropped:

- The window loses the keyboard and gets it back within one message, and Shift went up in between: allowed by the sentence "A change that came and went while it handled one message is not told". The decision of that name gives the reason.
- hanji reads the settings once a second, where the proposal said twice: the proposal now says what the requirement says.
- What belongs to losing the keyboard with a key held, and to losing the mouse while the window stays: the requirements on the keys and on the mouse of the spec `windows` say it, and the requirement now points to them.

Not searched: the scenarios and the sentences that this table adds.
