# Design: notifications on Windows

## Context

The spec `attention` says when a tab calls and what the person then gets. `hanji-app` holds that in `attention.rs`, which is the same code on each system: it orders the window program to tell what the system allows, to give and to take away a notification and to mark the icon, and it reads three answers, what is allowed, that a notification was given and that one was clicked. The window program of macOS follows the orders with the notification center and the Dock.

The window program of Windows (`crates/hanji-window`) reads the same orders and does nothing for the five of them. Since it never tells what is allowed, each call waits for that answer, and no notification is ever ordered.

A trial on a PC with Windows 11 settled what Windows asks of a program that is not installed. Windows PowerShell gave a notification under an identity that nothing named: the call did not fail, the notification center held the notification, and no banner came to the screen. After the value `DisplayName` was written under `HKCU\Software\Classes\AppUserModelId\<identity>`, the setting of the identity read `Enabled` and the banner came with that name and three lines. A second notification with the same tag and group took the place of the first, and a removal by tag and group left none. After the first notification Windows kept a key of its own for the identity under `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings`.

## Decisions

### The window program gives the notifications, with the crate `windows`

The notifications of Windows are calls of the Windows Runtime: `ToastNotificationManager`, `ToastNotification` and `XmlDocument`. The crate `windows` 0.101.0 has them as safe functions, and it is of the release of `windows-core` that the window program already depends on. The window program takes the features `UI_Notifications` and `Data_Xml_Dom`.

Reason: the window program is the program of hanji that owns the window and the button on the taskbar, as the one of macOS owns the Dock, and `hanji-app` stays the same on each system.

Rejected: the crate `tauri-winrt-notification`, which the domain names as the one that another terminal uses. Its sources were not read for this unit, and the crate `windows` gives each call that the unit needs.

### The identity is `kr.co.salesmaker.hanji`, and the name is written when the app first asks

The identity under which Windows knows hanji is the identifier of the bundle of macOS. The window program writes `DisplayName` with `hanji` under the key of the identity each time it is asked what the system allows, before it reads the setting.

Reason: without the name no banner comes, as the trial showed, and hanji for Windows is a folder of programs without an installer that could write a shortcut. The app asks what is allowed only when a tab calls, so a person who turned the calling off gets no key.

Rejected: a shortcut in the Start menu that carries the identity. It is the work of an installer, which hanji has none of yet, and it can carry the same identity when it comes. Rejected: writing the name when the window program starts. It writes a key for a person who never gets a notification.

Cost: the key and the one that Windows keeps stay when the folder of hanji is deleted.

### A notification is three lines of text without a sound, and its number is its tag in the group of its run

The content is a `ToastGeneric` with one `text` a line and `<audio silent="true"/>`. The title, the subtitle and the text are written as text of XML: `&`, `<`, `>`, `"` and `'` as their entities, and a character that is no part of a document of XML 1.0 left out. The tag of the notification is its number, and its group is the name of the run that gave it: the notifier takes that name as a value, and the window program gives the number of its process. A notification with a number that the run gave before takes its place, one is taken away by its number, and two window programs that give the same number do not take each other’s place.

The notification is shown, and not only put into the notification center, each time: the spec `attention` has a tab that calls again with another status call on the screen, and has the banner come while hanji is in front.

Rejected: building the document with the calls of the DOM. The text is then made by Windows alone, and no test on another system reads it.

### The calls of the notifications run on a thread of their own

The notifier is a thread that the window program starts with its window. It takes errands over a channel, makes the calls, and writes the three answers into the line to `hanji-app` that the window program already has. The thread of the window makes no call of the notifications.

Reason: the calls go to another process and can wait. The window draws and reads keys on its thread.

The handler of a click runs on a thread of Windows. It writes the number of the notification into the same line. The notifier keeps each notification that it gave until it is taken away, since the handler lives with the notification.

### The window comes to the front on the order to show it

`hanji-app` answers a click with the order to show the window. The window program follows that order by restoring a window that is minimised and asking Windows for the front. It did the first before this unit and not the second.

Reason: the order is what the app gives for a click on each system, so the window program needs no rule of its own for a click.

Risk: Windows gives the front to a program only under conditions, one of which is that it got the last input (the domain, from the page of `SetForegroundWindow`). Whether a click on a notification counts as that input for the program that gave it is not known, and no run showed it yet.

### The mark is a disc that the window program draws, as an overlay of the button on the taskbar

The badge with a number of Windows needs a package identity, which a folder of programs has none of. The overlay icon of the taskbar needs none. The window program draws the disc itself: a circle of `#c42b1c` that touches the four edges of a square, with the digit in white from a font of 3 by 5 dots that the code holds. A count above 9 is drawn as `9` with a small `+`. It writes the pictures of 16 and of 32 pixels into one icon file in the folder for temporary files, has Windows load the file at the size of a small icon, sets it with `ITaskbarList3::SetOverlayIcon` of `winsafe`, and deletes the file.

The window program keeps the last count, and sets its disc again when the window gets the message that Windows registers under the name `TaskbarButtonCreated`. The page of `SetOverlayIcon` says that an overlay is not restored when Explorer started anew, and that a program waits for that message and sets it again. A button that is made while no tab calls gets no call: it has no disc to take away.

The calls of the taskbar run on a thread of their own, which takes the counts over a channel in their order. The thread of the window sends a count and goes on.

Reason for the thread: the calls go to Explorer, which is another process and can wait, as the calls of the notifications do. The window draws and reads keys on its thread.

What the runs on the computer of GitHub showed, counted over the jobs that ran the tests of the three programs on 2026-12-28: a test of the three programs waited in vain in 5 of 8 jobs with the calls on the thread of the window (runs 52315733507, 52318886144, 52322250566 and 52326937967; in four of them a test that presses the mouse or turns the wheel, in one the test of the first picture), in 2 of 26 jobs with the calls on a thread of their own (runs 52326937967, 52326895745, 52328173984 and 52329717163), and in 2 of 9 jobs with the code of `develop`, which has no notifications (runs 52320745623 and 52329717163). So those tests fail now and then without this change, and they failed more often while the thread of the window called the taskbar at each start. Why a press or a turn of the wheel is lost was not found: a picture of the screen for each second of a failed test shows the window in front and nothing over it.

Reason for the file: `winsafe` 0.0.29 makes an icon from a file and from a resource of the program. A search of its sources found no function that makes one from bytes in memory, and the code for Windows holds no `unsafe`.

Reason for the colour: the mark of macOS is red with a white number, and white on `#c42b1c` has a contrast of 5.66 to 1, which was computed. The tokens of the spec `design-tokens` are the colours of the nodes of the window, and the taskbar is not one.

Reason for `9+`: a small icon is 16 points wide, and two digits of 3 by 5 dots do not fill it so that they are read.

Rejected: a flash of the button (`FlashWindowEx`). It tells that something asks and not how many.

### What Windows allows is two answers

A setting that says that the notifications are turned off is told as nothing, and `Enabled` as notifications and marks. Windows has no question to the person and no setting for the disc of its own, so the answers "not decided" and "notifications without marks" are never given, and `hanji-app` never orders the question.

No setting is told as notifications and marks too. On the computer of GitHub, `Setting` of an identity under which nothing was shown failed with `Element not found`, before and after the name was written and 3 seconds later, and gave `Enabled` after the first `Show` (run 52318886144). `hanji-app` gives a notification only after an answer that allows it, so an answer of nothing for no setting would keep the first notification from ever being shown.

Cost: a computer whose Windows has no notifications at all is told as one that allows them. The notification is then not taken, the app is told so, and `hanji-app` writes its line.

Rejected: a disc for a person who turned the notifications of hanji off in the settings of Windows. On macOS such a person gets no mark either, and `hanji-app` holds that rule once.

### The notifications are taken away at the start and at the end

The notifier clears the history of the identity when it starts, and takes away the group of its run when the window program ends. Two windows of hanji with two folders share the identity: the start of the second takes the notifications of the first away, and the end of one leaves those of the other.

Reason for the start: a run that was killed left notifications whose handler is gone, and nothing tells them from those of a run that still lives.

Rejected: clearing the history of the identity at the end too. It takes away the notifications of a window program that still runs, whose tabs still call.

### The tests below the program use identities of their own

The notifier takes its identity as a value. The tests of the notifier on Windows give it an identity that ends with the name of the test, and delete the keys of that identity when they end. The tests of the program start the real window program, which has the identity of hanji.

Cost: a run of the tests of the program on a PC where hanji is in use takes the notifications of hanji away, and leaves its key as the program itself would.

## The questions of the design levels

This unit touches the levels code, architecture and content. It changes no picture of the window.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The text of a notification, the picture of a disc and the messages to the app are functions without a call of Windows. The notifier makes the calls of the notifications, and the desk those of the taskbar and of the window | `windows`: "A name with characters of markup", "The picture of each count up to nine", "The file of a disc" |
| Code | Are external values kept apart? | The title, the subtitle and the text come from a program in a tab. They are written as text of XML, and what XML cannot hold is left out | `windows`: "A name with characters of markup", "A character that XML cannot hold" |
| Code | Does success also hold on the combined path? | The tests of the program start the real window program with the app of a test, and it answers the orders | `windows`: "The window program is asked", "A mark and then a question" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns when a tab calls, the numbers and the count. The window program owns how Windows is told. Windows owns what the person allows | `windows`: "The notifications of hanji are enabled", "The notifications are turned off" |
| Architecture | What is compatible? | The orders and the answers are those of the window program of macOS, byte for byte. No message is new | `windows`: "The window program is asked" |
| Architecture | How far does a failure reach? | A notification that Windows refuses is told to the app as not given. A name that cannot be written is told as nothing allowed. A taskbar that takes no disc changes nothing else | `windows`: "Windows refuses the notification", "The name cannot be written", "A mark and then a question" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The notifier gives what was ordered and adds nothing | `windows`: "A tab with a place text" |
| Content | Which words does the person read? | The lines of a notification are the words that the app orders, which the specs `tabs` and `attention` give. The one new text is the description of the disc, `알림 <count>개`, which uses the word of the row `알림` of the settings | `windows`: "More than nine" |

## Risks

- No run showed that a click reaches the program, and that the window then comes to the front. The look on a PC with Windows 11 shows both.
- The handler of a click works while the window program runs. A notification that is clicked later is taken away at the end of the program, so none should be left.
- A person who uses small buttons on the taskbar sees no overlay, as the page of `SetOverlayIcon` says.
- Whether Windows takes a notification out of the notification center by itself, and after how long, was not read: the page of `ToastNotification.ExpirationTime` does not say it. A tab that calls for longer than that keeps its row and its disc.
- Whether Windows shows the banner again for a notification that takes the place of one with the same tag was not read. The look shows it.
- No test makes the taskbar refuse a disc. On the computer of GitHub the call for a window that does not exist ended without a failure (run 52318886144), so what the window program does after a failure is a reading of `desk.rs`: it drops the failure.

## Not verified

| What is not known | What shows it |
| --- | --- |
| That the calls of the crate `windows` behave as those of Windows PowerShell did in the trial | The tests of the notifier on Windows, and the look |
| That a click on a notification in the notification center, after its banner went, reaches the program | The look |
| That the disc is read at the scales 100, 125 and 150 percent | The look, at the scale of that PC |
| What a screen reader says for the disc, and that the disc carries its description | A run with Narrator |
| That the disc comes back after Explorer started anew | A look in which Explorer is started anew, which was not made: it would close what the person of that PC has open |
| What a person sees of this change: the banner, also while hanji is in front, the banner again when a tab that calls asks for another thing, the banner gone when its notification is taken away, the disc on the button and the disc again after the message of a made button, and a click that brings the window to the front with the keyboard at the agent terminal | The look on a PC with Windows 11. That PC did not answer on the network when the unit was filed, so no look was made of the code of this change. The tests show what Windows holds and what the app is told |
| That a notification which is taken away before Windows holds it is gone. On a computer that had just started, what Windows holds followed a call late (run 52326937967) | Not shown by a test: the tests wait until Windows holds a notification before they take it away |

## Domains read

`domains/windows-app-windows` of Home: `beside-the-window.md`, on the identity of a program, the notifications and the marks on the taskbar.

## Scenario review

A first run searched the 9 requirements and 27 scenarios of the delta `windows`. It returned 30 clauses, of which 2 were shown by no scenario and 8 in part, and 9 behaviors that every scenario of their requirement passed. The verdicts of the run are from a reading: it ran nothing.

Ended: 2026-12-28T14:11:33Z

A second run searched the 2 requirements that the first run on Windows changed, with their 12 scenarios: "What Windows allows is notifications and marks, or nothing" and "The button on the taskbar shows the count of the tabs that call". It returned 11 clauses, of which 1 was shown by no scenario and 1 in part, and 1 behavior. Its verdicts are from a reading too.

Ended: 2026-12-28T15:09:28Z

Cut:

- Split: "The button on the taskbar shows the count of the tabs that call" stated two behaviors, what the order to mark does and what the disc looks like. The second is now "The disc of a count is a red circle with the count in white", with the scenarios of the pictures and of the file.
- Split: "A click on a notification of Windows shows the window" stated two behaviors. They are now "A click on a notification of Windows is told to the app" and "The window of Windows comes to the front on the order to show it".
- Written: the scenario "The description of a count", for the clause on the description that the scenario "More than nine" had shown beside the pictures.
- Written: the scenario "The person clicks a notification", for the requirement on the click.
- Nothing was taken out. The delta modifies no requirement of the main spec.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "each as it was ordered": the characters of markup were named for the title alone | | "Lines with characters of markup" names the three lines |
| "A character that a document of XML 1.0 cannot hold is left out of its line": the title alone | | "Characters that XML cannot hold" names the three lines |
| A notification goes into the notification center only, and nothing is on the screen | The spec `attention`, "hanji is in front": the notification is shown as a banner while the app is in front | The sentence on the banner, and "hanji is in front" |
| "removes the one with that number from the screen": no scenario named a banner on the screen | | "A banner that is on the screen" |
| A notification with a number that Windows holds changes its lines, and nothing is on the screen again | The spec `attention`, "A tab has one notification at a time": a new notification takes the place of the one before | "Windows shows its banner again", and "A tab that calls asks for another thing" |
| The window program writes the name when it starts, before a tab called | The proposal: "when a tab calls for the first time" | "It does not write the name before the app asks", and "Nothing was asked yet" |
| "nothing ... when Windows gives no setting", and that no such answer is "not decided" | | "Windows gives no setting" |
| "The description of the disc is `알림 <count>개`": no scenario said that the disc carries it | | The THEN of "Two tabs call" |
| "A taskbar that takes no disc ends nothing" | | The sentence now names a window without a button, and "A window without a button" shows it |
| A mark that is ordered before the window has its button is lost | The proposal: "The button of hanji on the taskbar shows the count of the tabs that call" | The sentence on the button that was made, "The button is made anew" and "The message of a button that was made" |
| "with the count in white for a count from 1 to 9": a disc with the digit of another count passed | | The font and the places of the requirement, and "The picture of each count up to nine" |
| "with `9+` for each greater count": no scenario named `9+` or its circle | | "More than nine" |
| A notification that is closed, or that leaves the screen, is told as a click | The proposal names a click alone, and the spec `attention` shows the tab for a click | The sentence on a notification that is closed, and "The banner leaves the screen by itself" |
| The window is above the others, and the keys go to the program that had the keyboard | The proposal: "shows the tab with the keyboard in its agent terminal" | "so that the keys that the person then types reach hanji", and the line that is typed in "Another program is in front" |
| A window as large as the screen comes to the front at its smaller size | The request of the work: the three systems support the same features, and the order to show the window changes no size on macOS, which is a reading of `Desk.swift` and no run | "A window that was not minimised keeps its size and its place", and "The window fills the screen" |
| "When the window program starts, it takes away": the scenario had a notifier do so | | "A window program that was killed left a notification" |
| A second hanji that ends takes away the notifications of one that still runs | The proposal: "it is taken away when the call ends" | "it takes away each notification that it gave, and leaves those of another window program of hanji", and "One of two ends" |
| Second run: "the window program sets the disc of the last count again": the scenario ended in what the app is told | | "The button is made anew" has the disc as its THEN again, and the look shows it. What a test of the program shows is "A mark after a button that was made" |
| Second run: "whether the taskbar took the disc or not": no scenario names a taskbar that did not take it | | The words are out of the requirement, since no test makes the taskbar refuse. The risks of the design hold what the code does then, as a reading |

Asked:

- none

Dropped:

- The disc stays when the person turns the notifications of hanji off while it is there. The spec `attention` allows it: a permission that is taken away "holds from the next call on". The proposal now says so too.
- A notification of a call that lasts for days expires and leaves the notification center. The proposal now names it under "What stays out", in a line that was written after the search: what Windows does by itself there was not read.
- A second hanji that starts takes away the notifications of one that runs. The requirement asks for it, and the proposal names it under "What it costs", in a line that was written after the search.
- Second run: a person who turned the notifications off before the first notification of hanji was shown gets the disc of the first call. The requirement allows it: no setting is told as notifications and marks. The proposal names it under "What it costs", in a line that was written after that search. What Windows gives for the setting in that state was not read.

Not searched: the scenarios "hanji is in front", "A tab that calls asks for another thing", "A banner that is on the screen", "Nothing was asked yet", "Windows gives no setting", "The button is made anew", "The message of a button that was made", "A window without a button", "The banner leaves the screen by itself", "The window fills the screen", "A window program that was killed left a notification" and "One of two ends", the sentences of the table above, the font and the places of the digits in the requirement on the disc, and the scenario "A mark after a button that was made".
