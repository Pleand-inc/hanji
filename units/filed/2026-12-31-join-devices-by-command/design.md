# Design: joining devices by command

## Context

The app does each act on trust: it asks the holder for a number, has `hanji-enclave` ask the person and sign, and hands the act over. `Others` in `crates/hanji-app/src/others.rs` holds this, driven by the presses of the window. Nothing outside the app can start it.

A new device is asked three times today: for the signature of the approval key that shows its keys to the approving device, for the act that joins, and for the act that turns 다른 기기에서 열기 on.

The statements on the code below come from reading it. What a question of the system does when a command over SSH leads to it was not tried yet on either system. The app asks it, and not the command, so the session of the shell should make no difference.

## Decisions

### The app does the work, and the command only shows it

`hanji device` connects to the open app, says what it was asked, prints the lines that come back and ends with the status that comes last. The app has the relay, the keys, the pairing and the question already.

Left out:

- The command does the act itself: it would need a second copy of the pairing, and over SSH macOS shows no question for a program outside the session of the screen.
- The way goes through the holder: the holder would pass on what it has no part in, and an app would need a message for each step in the protocol between them.
- The command starts the app when none is open: over SSH that differs between the systems, and a person has to be at the screen for the question anyway.

### The place of the app

The app opens `app.sock` on macOS and `app.pipe` on Windows in the folder of the holder, with the `Listener` of `hanji-system` that the holder uses for its own two. It gives the rights, the check of the user and the length of the path. It opens the place when it reached the holder, because the folder is there from then on. It leaves the file of the place when it ends, so that it cannot delete that of an app that was opened after it: a command finds nobody behind such a file and says that hanji is not open. The quick terminal opens none.

The messages are in `hanji-protocol`, in the module `command`, with the framing of the other messages. There is one message to the app, which holds the whole call, and three to the command: a line, a problem, and the end with its status. They carry no version. An app that does not know a call closes the connection, and the command says that it was not carried out.

The command checks how it was called by itself, so status 2 needs no app. Whether the last digit of a code fits is judged by the app, which has the text for it.

### One confirmation on a new device

- The signature of the approval key leaves the introduction. The fresh signature of the device key covers the whole card, the approval key among it. A device that names an approval key it does not hold gains nothing: each of its later acts is checked with that key.
- A new act, `join and turn on`, holds the record as `join` does. The holder joins, and opens the computer when the group is personal. It refuses the act for an organization.

The list of who opens the computer keeps the opening in a form of its own: the kind, the number, the signature and the digest of the record. The length of an entry of the list has 16 bits, and a record can be longer. A holder of an earlier version does not know the kind and passes it over, so the computer is closed there.

Left out:

- Two texts signed after one question. Windows Hello signs one text for each question.
- 참여 in the window does the new act too: the buttons of the window stay as they are.

`models/pairing.qnt` holds nothing of the approval key, and `models/group.qnt` holds no act that joins, so no model changes.

### The version 7 of the protocol

A holder of an earlier version answers the new act as one that is not signed, which would be the wrong text after a confirmation. So the app looks at the agreed version before it enters the room. By the rule of the repository a new version of the protocol comes with a newer version of the programs, 0.7.0. The version 0.6.0 was never released, and its number is not used again.

### A command in `Others`

`Others` holds one command at work with its connection and the step that it is at. After each round of the loop it looks at the state that the window would show, prints what is new, and does the next thing a person would press. The texts are those of the pages and of the notices.

Who asked for an act, the window or a command, is kept beside the act. It decides four things: whether a page is shown after it, whether its texts go to the command too, whether the question ends with "hanji 명령이 요청했어요", and what happens when it is not confirmed.

| What happens | What the app does |
| --- | --- |
| A question of a command is not confirmed, is not answered within 60 seconds, or stands when its command ends | It drops the act, so that a late confirmation does nothing, and commands rest for 5 minutes |
| A command ends before its end | Its pairing ends as with 취소. An act that the holder has goes on, and an approved device can still join |
| The person starts a pairing in the window while one of a command goes on | The one of the window begins, and the command ends |
| The person starts an act in the window while a question of a command stands | It is refused as today, until the question is answered or 60 seconds passed |
| The command comes to its question while an act of the window goes on | It waits for the end of that act |

60 seconds is the time for which a number of the holder holds. The question of macOS stays on the screen after the act was dropped, since the program that asks is not ended. The holder still makes the keys of a computer when the person confirms them after the 60 seconds, which gives no trust to anyone.

The 5 minutes are kept in memory. A program that ends the app to get around them takes the window of the person away each time. A file would not stop it either, because that program can delete it.

### `reset` asks no question of the system

It takes trust away and gives none. A program of the user can delete the files with the keys today. The option `--lose-groups` keeps a person from doing it without knowing what is lost.

### The time of day on Windows

The code of a pairing is shown with the time until which it holds, and three failed codes with the time from which there is a new one. The app reads both from `/bin/date`, which Windows does not have, so both times are empty there, and with them the text for three failed codes is missing. The commands print the same times. `hanji-system` gets a function that gives the local time: from `/bin/date` on macOS, and from `SystemTimeToTzSpecificLocalTime` through `winsafe` on Windows.

### The names of the commands

| Command | Left out |
| --- | --- |
| `hanji device create-group` | `init`, which does not say what is made |
| `hanji device add`, `hanji device join <code>` | `pair` for both, which does not say on which computer it runs |
| `hanji device access on`, `off` | `open`, which reads as opening another computer |
| `hanji device list` | |
| `hanji device reset --lose-groups` | `--force`, which does not say what is lost |

## What a person meets

- Founding a group and opening the computer are two questions. The computer that begins the group is asked for both, and once more for each device that it adds.
- Windows Hello asks besides when a computer gets its keys, once or twice.
- A device of 0.7.0 and one of an earlier version do not add each other, and the one of 0.7.0 says to compare the versions.
- After 60 seconds without an answer the question of macOS still stands, and answering it does nothing.

## Scenario review

26 requirements with 107 scenarios were searched. The run returned 100 clauses, 46 clauses that no scenario showed or that the scenarios showed in part, and 13 behaviors.

Ended: 2026-12-31T10:18:07Z

Cut:

- `device-commands`, "A command tells each step in the words of the window": split. How a command ends became "A command ends with a status that says what became of it", with the scenarios on a wrong call, a refusal of the holder and a missing relay, because the lines and the status can be broken apart.
- Nothing was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The app of another user | | "Another user has an app open" |
| An act is done as a press does it, and the command touches nothing else | | "An act is done as a press does it" |
| The rights of the place, on each system, and root | | "The place lets its user in", "Another user connects" |
| Each line at its moment, the words of the window, the standard error | | "The output is read while the command runs", "The window has a text for it" |
| The status 0 | | "The command did what it was asked" |
| The app ends while a command waits, and the command waits on or ends with 0 | "When the app ends before the command does, the command says so and ends with 1" | "The app ends while a command waits" |
| `add` ends with 0 for a device that was approved and did not join | "A command ends with 0 when it did what it was asked, and with 1 when it did not" | "The device was approved and does not join" |
| The approval is asked without a press, after what the device can open was printed | | "A new device joins", "A command adds the device" |
| A code with and without spaces | | "The forms of a code" |
| `join` on a computer without keys fails, or is said to ask once on Windows | "A computer without keys gets them first" | "A computer without keys joins" |
| `join` in a personal group enters the room of an organization's code, or can never join one | "A computer that is in a personal group enters no room, unless `--organization` says that the code is of an organization" | "A computer in a personal group joins an organization", "The code of a personal group comes with --organization" |
| `--closed` before and after the code, and its line | | "A computer joins and stays closed" |
| `--closed` on an open computer says nothing of what it turned off | "says when the joining turned that off" | "The computer was open" |
| `--closed` with the code of an organization prints something on 내 기기 | "With the code of an organization it does what the command does without the option" | "The code is of an organization" of `--closed` |
| The count of the questions for a group | | "The group is founded" |
| It is off until the person confirmed, and `off` when it is off | | "It is turned on", "It stands so already" |
| `access on` in no group makes keys, or opens a computer that nobody can reach | "On a computer that is in no group `on` turns nothing on" | "The computer is in no group" |
| `list` while it is off, and the digits of a member of an organization | | "A computer in two groups" |
| `reset --lose-groups` asks a question on macOS, or names no group | "No question of the system stands before that" | "The option is given" |
| The notices of Windows for the keys do not name the command | "What the window of Windows shows while Windows Hello asks for a command ends with the same words" | "Windows Hello asks for a command" |
| The command says that it was not confirmed | | "The command says so" |
| A question that nobody answers stands for ever, or a late answer counts | "when nobody answers it within 60 seconds" | "Nobody answers" |
| A program ends its command while the system asks, and starts it again at once | "when the command ends while it stands" | "A program ends the command and runs it again" |
| An act of the window goes on, and a press is held back by a command | "A command holds back no button of the window" | "An act of the window goes on", "The person presses another button", "The person enters a code in the window" |
| An approval that the holder took | | "The command is ended after the approval" |
| A page that is open closes or changes | | "The list of computers is open at another page" |
| One question for each press, and none after a confirmed one | | "One press and one command" |
| A signature over another channel key, and the approval key of a member | | "One signature does not hold", "A key is of another device" |
| A device of an earlier version is refused with a text that sends the person around in circles | "The text for that result says at both ends that the two computers need the same version of hanji" | "A device of an earlier version", "The other device is of an earlier version" |
| `join` prints what the screen shows, and one question at the new device | | The scenarios of `remote` on the record name both |
| Joining an organization changes nothing of 다른 기기에서 열기 | | "A computer that is open joins an organization group" |
| The act that opens is no joining that turns it off | | "A computer that is open joins by the act that opens it" |
| It opens after the act of `join`, and not before | | "The person confirms the act that joins and opens" |
| The connection for a removal while the computer is closed | | "A removal is handed over" |
| `reset` names what is lost, as the window does | | The two scenarios of `remote` on setting up again name it |
| Both or neither, when the act cannot be saved | | "The act cannot be saved" |
| What the question of the act names | | "The question names what it confirms" |
| 참여 in the window does the act of before | | "The window joins" |
| A holder of a version before gets no such act | "The app hands it to no holder with which it agreed on a version before 7" | "The holder is of a version before", "The holder speaks the versions before" |

Asked:

- none. The 13 behaviors were settled by sentences of the proposal and by limits of the code, and are listed above with the sentence that each became.

Dropped:

- "Every message that hands over an act may hold the new one": shown by "The holder takes the act".
- "Only `hanji device join` does the act": shown by "The window joins".

Not searched: the sentences and the scenarios that this review added.
