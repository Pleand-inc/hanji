# Design

## Context

The holder keeps for each tab the session that a program in its agent terminal reported last with `hanji-holder report`. Of all tabs one at most has a session, and a tab loses it when its agent ends with 0 (the spec `tabs`). So a session leads to one agent terminal or to none. The holder also knows the status of each tab, which the spec `tabs` takes from what the agent reported.

`report` and `tell` (`crates/hanji-holder/src/agent_commands.rs`) connect to the socket for viewers with the purpose `report`, prove themselves with `HANJI_AGENT_SECRET`, and wait 8 seconds at most. `serving/reporting.rs` writes the first message and the report at once, and sends both again when the connection ends without an answer. That does no harm there: a session that is reported twice is the same session.

Input reaches a program through `Holder::take_input` (`crates/hanji-holder/src/serving/requests.rs`), which first lets a `typed` input decide the size and then puts the bytes behind what waits for the program, up to 4 MiB. What a paste is made of is in `crates/hanji-app/src/pasting.rs`, and the form of a key in `crates/hanji-app/src/keys/`. The holder knows neither. Its engine knows the modes on which both depend.

The text goes this way:

1. Another program runs `hanji-holder send-text --session <id>` with the text on the standard input.
2. The command connects with the purpose `report`, waits for the first answer, and sends `send text` with the session and the text as it read it.
3. The holder looks up the tab with that session, looks whether the session was reported since the program of its agent terminal was started, and looks at its status. It takes out what a paste does not carry, reads the modes of the agent terminal, and puts the marks, the text and Enter behind the input that waits, in one piece.
4. The holder writes its line into the log and answers `accepted`, or answers with a refusal. The command ends with 0 or 1.

## Decisions

### The entrance is a command, `hanji-holder send-text --session <id>`

The text comes on the standard input.

Reason: a program in any language can run a command, and `report` and `tell` are words of the same program. The name follows `send-text` of kitty and of WezTerm, which do the same thing. The standard input takes a text of any form and length, and does not show it in the list of the processes.

Rejected: the message of the protocol alone, for each program to write itself. Every such program would have to follow the versions of the protocol.

### The session names the agent terminal

`<id>` is the session that the agent terminal reported since the program that runs in it was started. For Claude Code it is the session of the conversation. A session that the tab only keeps from an agent before names no terminal while another program runs there.

Reason: the holder already holds it for each agent terminal, and it is what a program outside can know of a conversation. A number of a tab says nothing outside hanji.

Rejected: the number of a tab or of a terminal, and the name of a tab. A name changes with what is asked and need not be the only one of its kind.

Cost: `/clear`, an older conversation that the person opens and a new start of the agent can change the session. The program outside has to learn the new number, and a text for the old one gets `session-unknown`. That is the right answer: the conversation that the text belongs to is not in that terminal any more. After a new start each text gets that answer until the agent has reported its session, also when it goes on with the same one.

### The command asks for no secret, and no option turns it off

Reason: only the same user reaches the sockets, and a program of that user can already attach as a viewer and send input to every terminal. The command gives no new power. A secret would guard a door beside an open one, and so would an option that turns the command off.

Rejected: the secret of the agent terminal, as `report` and `tell` give it. There it says for which tab a program speaks. Here the session says it, and a program outside the tab has no secret.

### The text is a paste that Enter follows

Reason: the session is to take the text without a person at the terminal.

Rejected: the text waits in the input line for the Enter of a person. Nothing would then happen while nobody is there, which is the case that the command is for.

Cost: the session takes the text for one that a person entered, and the terminal shows no sign of where it came from. A program that wants the session to know says so in the text.

### A text is taken only while the agent has a status that is not `blocked`

The status is the one that the spec `tabs` gives the tab. A text for a tab whose status is `blocked` gets `agent-blocked`, of whatever kind the wait is. A text for a tab without a status gets `status-missing`. Nothing of a refused text is kept for a later status.

Reason: a text from outside answers no question that it was not written for, and runs nothing but a prompt of an agent. The Enter behind the text may choose the marked answer of a question, such as one for a permission. In a tab whose command is a shell, the shell may read after the agent ended, and would run the text as a command.

Rejected: refusing by the kind of the wait. The rule would hold a list of kinds, and a text could still answer a question of the agent by accident.

Rejected: keeping the text until the wait ends. That needs a place for texts that wait, their end, and their way through a handover.

Rejected: taking the text in each status, which leaves both cases open.

Rejected: tying the session to the process that reported it, so that a text is refused once the program that started that process has ended. How the holder finds that program through a hook is not known.

Cost: the program outside has to send a refused text again. An agent that reports no status gets no text, and neither does one whose engine failed until it reports again, because the spec `holder` has the status records go with the engine.

### A text behind what a person has begun is taken

The text is put behind what stands in the input line, and Enter sends both as one prompt.

Reason: the holder does not know what stands in the input line of a program. A rule that guesses it from when a viewer last typed refuses too much or too little.

Rejected: refusing the text while a viewer typed within a number of seconds. A half sentence that was left for longer is still sent.

Rejected: refusing the text from the first typed input after an Enter until the next Enter. A letter that was typed and taken back keeps texts out until somebody presses Enter.

Cost: the person finds their half sentence sent.

### Control characters are taken out, and several lines need marks

The holder takes out of the text what the spec `window` takes out of a paste. While the program has not asked for marked pastes, a text of several lines is refused.

Reason: a control character could end the marks or act as a key. Without marks each line end is an Enter, and each line could run as a command of a shell. The window asks the person in that case, and here nobody is there to ask.

Rejected: sending the lines one after the other. Rejected: joining the lines to one, which changes what the text says.

### A text from outside changes the size of no terminal

Reason: the size follows the viewer that typed last, so that a person has the terminal in the size of the window at which they sit. The text is typed by no viewer, and the sender has no window.

Rejected: sending the text as `typed` input of a viewer, as the protocol of the version 2 allows. It counts for the size when that viewer shows the terminal.

### The protocol gets the message `send text` and the version 3

The programs become 0.3.0.

Reason: the requirement "A new version of the protocol comes with a newer version of the programs" of the spec `holder` asks for a newer program with each version, so that the app brings a holder that speaks it.

Rejected: the message without a new version. A holder of 0.2.0 would close the connection with `message-malformed`, which does not say that the holder is older.

### Each refusal has its own name

`text-too-long`, `text-empty`, `session-unknown`, `not-running`, `status-missing`, `agent-blocked`, `paste-not-marked` and `input-full`. A text to which more than one applies gets the first of them.

Reason: there is no secret whose guessing an answer could help, and the program outside does something else for each. It gives a session up, tries again later, or shortens its text.

Rejected: one name for all, as `session-refused` is for a report. That name hides which of the secret and the session was wrong.

### The log names the session and the count of bytes

One line for a text that the holder took, without the text.

Reason: a person who finds a prompt that they did not enter can see that it came from outside, when, and for which session. The text stays out, as everything that passes a terminal does.

The requirement "The log holds nothing that was typed or shown" said that no entry holds the session of an agent. It now allows it in this one entry. The number of a session gives nobody a right: who reads the log is the user of the holder, whose programs reach the socket.

Rejected: the line without the session. It would not say which conversation got the text.

## Details that this design settles

The decisions above leave these open. Each follows from a requirement that stands, or is the smaller of two ways.

### The names

| Name | Why this one |
| --- | --- |
| `send text` | The message is named as the command is |
| `session-unknown` | As `terminal-unknown`, for a thing that a request names and that is not there |
| `not-running` | The name that `input refused` has for the same state |
| `status-missing` | As `command-missing`, for a thing that is needed and not there |
| `agent-blocked` | The word of the status that keeps the text out |
| `text-empty`, `text-too-long` | As `name-too-long` |
| `paste-not-marked` | The words of the requirement "A paste is marked for a program that asks for it" of the spec `window`. `lines-refused` would not say what is missing |
| `input-full` | The name that `input refused` has for the same bound |
| `text-not-read`, `holder-not-reached`, `answer-missing` | The command gives these itself, in the form of the others. They are no words of the protocol |

### The bound is 1,000,000 bytes

It is the bound of the requirement "A paste holds at most 1 MB" of the spec `window`.

Reason: the text is a paste, so one that a person may paste may be sent. The bound lies under the 1,048,576 bytes of a message, so that the text and its session go in one message, and under the 4 MiB of input that may wait for a program. The bytes are counted as they were given, as the window counts those of the clipboard.

Rejected: 4 MiB, the bound of what waits. The text would need several messages, and a sender could fill the input of a program with one text.

The command and the holder both keep the bound. The command has to, because a longer text fits into no message, and the holder has to, because any program of the user can connect. Both take it from one constant.

### Line ends at the end of the text are taken off

Reason: `echo` and most programs end their output with a line end. For a program without marks it would be a second Enter, and a text of one line would be refused as several. Enter ends the last line in any case.

Cost: a sender cannot make a prompt end with an empty line.

### A text of white space alone is empty

Reason: it asks nothing, and its Enter could still answer something that the agent shows. The spec `tabs` counts a name that shows as nothing as empty too.

### Enter has the form that the program asked for

`CSI 13u` while the kitty flag 8 is in force, and the byte 0x0D otherwise.

Reason: the spec `window` gives the key Enter to a program in this form. No release is sent, because the holder presses no key. A program that needs the release of a key to act on it would not work with a terminal that lacks the flags.

### The bound of the waiting input holds for a sent text too

A text that would go above 4 MiB gets `input-full`. Reason: the requirement "Input that a program does not read is bounded" holds for all that reaches a program. The answer to the request carries the name, since a connection with `report` shows no terminal and gets no `input refused`.

### `accepted` says that the text waits for the program

Reason: the holder sees neither when a program reads its input nor what it does with it. Waiting for the read would hold the command back for as long as an agent does not read.

### The text goes over a connection with `report`

Reason: such a connection takes no place of the 16 viewers, gets no list and no screen, and is refused to another device with `only-on-this-computer`. The first two are what a call that says one thing needs, and the third keeps a session on another computer out of this unit.

Rejected: a purpose of its own in the first message. A holder of a version before does not know it, and would close the connection in place of answering `version-not-common`. The form of the first message is the same in every version.

### The command waits for the first answer and sends the text once

`tell` and `report` send all at once and try again after each connection that ends. A text that is sent twice is asked twice, so the command sends again only when it knows that no holder took the text up: before a first answer, and after `handed-over` with a count of 0. The spec `holder` has the answers go out before that `closing`, so a count of 1 comes after an answer.

Reason: a second prompt makes an agent do the work twice, and a missing one is told to the sender by `answer-missing`, who can decide.

Rejected: a number for each text, by which the holder would know a second one. It would have to be kept through a handover and after an end of the holder, for a case that is told by a name.

### The command says its reason as the last word of its line

It ends with 1 for each reason. Reason: `tell` writes its line in this way already, and a program reads a word more safely than a sentence. Rejected: a status of its own for each reason, which would be a second list of the same names.

It ends within 10 seconds, as `tell` does, with 8 of them for the input and the holder together. The input has at most the first 5 of the 8.

### The command names the version 3 alone, and the others go on speaking 2

`send-text` names 3 as its lowest version, so a holder without the message answers `version-not-common`. The holder and the app speak 2 and 3.

Reason: no message of the version 2 changes its form, so an app of 0.2.0 on another device can go on. The list of the versions says already that each build from 0.2.0 on speaks the version 2. The holder has to refuse `send text` where 2 was agreed, which is the one condition that this costs.

Rejected: the version 3 alone, as the unit before did with 2. There the list of the tabs had got another form. Here each device that is not updated yet would lose its connection for a message that it cannot send.

The new refusals stand behind the present ones in the list of the protocol, so the numbers of those that the version 2 knows stay.

### The rules of a paste move into `hanji-protocol`

What is taken out of a paste, its line ends, its marks and its bound move from `crates/hanji-app/src/pasting.rs` into `crates/hanji-protocol`, which the app and the holder both use. The question about several lines, its sentence and the sentence about a large paste stay in the app.

Reason: the text is a paste of the same rules, and two copies would part. Rejected: the holder applies the rules to the pastes of a viewer too. That changes the message `input` and is not needed here.

### The holder cleans the text, and the command does not

The command sends the text as it read it, after it checked that it is UTF-8 and not above the bound, and that the session has the form that the spec `tabs` gives. Reason: a rule that is kept in one place cannot differ from itself, and any program of the user can send the message. A session of another form can be as long as a message, and no tab has it, so the command answers `session-unknown` itself. Before that answer it asks the rules of a paste in `hanji-protocol` whether the text holds nothing, so that an empty text gets `text-empty` whatever the session is, as the order of the refusals has it.

### Another program finds the command by `HANJI_HOLDER`

A hook in the agent terminal knows the session and has the variable `HANJI_HOLDER` with the path of the program. It can hand both to the program outside. The path stays through a new version (the requirement "The environment of a program is made by the holder"). hanji adds nothing for this.

`--folder` names another folder of the holder, as it does for `tell`. A test uses it.

## Details that the review of the scenarios settled

### A new version that does not answer is a holder that was not reached

When the first connection ended with `handed-over` and a count of 0 and no holder answers the next one in time, the command ends with `holder-not-reached`, although it had sent the text once.

Reason: the count of 0 says that the old version did not take the text up, and the new one never got it. `answer-missing` would tell the sender that the program may have the text, and keep it from sending again.

### The input has 5 seconds

The command reads its input for at most 5 seconds from its start, and then ends with `text-not-read`.

Reason: a program that sends has to know how long it may take, and an input that used up the time would leave none to the holder. The holder has at least 3 of the 8 seconds in this way. The 5 rests on no measurement.

### The holder sends nothing before the paste

The holder gives the program the paste and its Enter alone, and no key that empties the input line.

Reason: what a person has begun goes with the text as one prompt, as the decision "A text behind what a person has begun is taken" says. A key before the paste would take it away.

### A session counts once the present agent reported it

A session that was reported before the program of the agent terminal was started gets `session-unknown` until it is reported again.

Reason: a tab without a resume command keeps the session of an agent that a signal ended while its start command runs again. The new agent works on another conversation, and may report a status before its session. With a resume command nothing changes, because that command takes the session from the tab as it runs.

The holder keeps for this one mark a tab, which goes with a handover and not into the records: no program runs after a start from the records. The state of a holder of 0.2.0 has no such mark. For a tab with a resume command whose program runs, the session was reported since its start, by the same rule of the resume command. For a tab without one the holder cannot know it, so a text gets `session-unknown` until the agent reports again.

### A text that was taken goes to the program whatever the status becomes

The holder reads the status when it takes the text, and does not look again before the program reads.

Reason: a text that was taken is input that waits, and nothing of the input that waits is taken back. Holding it back at a later `blocked` would need the place for texts that wait which the decision on the status rejects. The first of the risks says what this leaves open.

## The questions of the design levels

This unit touches the levels code and architecture. It has no screen, so the levels screen, web, layout, content and catalog have no question here.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The command reads the input, checks what a message can carry, and tells the answer. The holder finds the terminal, looks at the status of its tab, cleans the text and refuses. `hanji-protocol` holds the message and the rules of a paste | `holder`: "A sent text has at most 1,000,000 bytes", "A sent text loses its control characters", "A sent text loses the line ends at its end" |
| Code | Are external values kept apart? | The input has to be UTF-8 and the session of the form of the spec `tabs`. The holder checks the text again | `holder`: "The input is not UTF-8", "The session has another form", "Another program sends a larger text" |
| Code | Does success also hold on the combined path? | The scenarios run the command against a holder with a program that writes down what it gets | `holder`: "A program outside sends a text", "The program asked for marks" |
| Architecture | Who owns the data and the rules? | The tab owns its session and its status, by the spec `tabs`. The spec `window` owns what a paste carries, and one place of the code holds it | `holder`: "A text for a session that no tab has is refused", "A text is taken only while the agent has a status that is not `blocked`" |
| Architecture | Do the dependencies point in the intended direction? | hanji knows nothing of the program that sends. That program knows one command, one option and the names of the reasons. The holder does not depend on the app | `holder`: "`hanji-holder send-text` names why a text was not sent" |
| Architecture | What is compatible? | The version 2 stays as it is. The records keep their form. The state of a handover gets one mark a tab, and a state without it is read too | `holder`: "The version 2 of the protocol is spoken beside the version 3", "The holder is of a version without texts from outside" |
| Architecture | How far does a failure reach? | A text that is refused changes nothing, also later. One whose answer is missing is told as such and not sent again | `holder`: "The agent runs after a text was refused", "The status changes after a text was refused", "A text is never sent twice for one call" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The command says of itself that it sends the text as it read it, and the holder takes out what programs outside hanji put in, such as the line end of `echo` | `holder`: "The input comes from `echo`" |

## Risks

- The status is read when the text is taken, and a text that was taken is given to the program whatever the status becomes. A question that appears before the program reads the text is then answered by its Enter. That time is longer while other input waits for the program. An agent that asks without reporting `blocked` is not protected either.
- In a tab whose command is a shell, the last status of an agent that ended can still be there while the shell reads, and a text then runs as a command. By the spec `engine`, a shell that marks its prompt with `OSC 133 ; A` leaves only `done` and `error`, and without the mark each status stays. The tabs that `claude-command` opens are not touched, because their agent terminal ends with Claude Code.
- A prompt that arrives in this way may be reported by the hook of `claude-command`, as each prompt is. The first one of a session then names the tab, by the spec `tabs`.
- The holder reads the mode of the program at the moment at which it takes the text. A program that takes its wish for marks back while the text waits gets the marks as input, as with a paste of a person.
- The text waits in the memory of the holder and goes with a handover, as all input does. It is written into no file by the requirement "What a terminal showed is not kept on disk".

## Not verified

The unit is built. Each check of the repository ran once and ended with 0 on a tree that holds this unit and, on top of it, the unit `shape-hanji-with-lines`: the tests of the workspace (3,100 passed, and 936 of `hanji-holder`), the tests of the reference engine and of the five fuzz packages, the tests of `relay`, `bundle` and `web`, the 143 Swift tests, and the lints, the formats and the type checks. On the tree of this unit alone each target was compiled, and no test was run.

The program of this unit was not installed, and no text was sent to Claude Code in a tab. The rows below are as they were written before the build.

| What is not known | What shows it |
| --- | --- |
| Whether Claude Code takes a marked paste that is followed at once by Enter as one prompt, or takes the Enter as a part of the paste or not at all | A run with Claude Code in a tab: one text of one line, one of several lines and one of 1,000,000 bytes, each while it waits for a prompt. When it needs a pause before Enter, the requirement "A sent text reaches the program as one paste with Enter after it" changes |
| What Claude Code does with a text that arrives while it works: whether it keeps it as the next prompt, takes it into its work, or drops it | The same run, with a text during a long answer and one during a command |
| Whether Claude Code reports `blocked` before it shows a question, and what the Enter of a text does in a question for a permission that has no report yet | The same run, with a text at the moment at which such a question appears |
| What Claude Code reports with `OSC 7501` when it ends, and whether the record of the tab is gone then | The same run in a tab whose command is a shell: the records of the tab after Claude Code ended by `/exit`, by Ctrl-C and by a signal |
| Whether Claude Code reports a status before the first prompt of a conversation. Without one, a text for it is refused | The same run, with a text for a conversation in which nothing was asked yet |
| Whether Claude Code reports the prompt with its hook when it came as a paste | The same run, in a tab without a name |
| Whether `send-text` of kitty and of WezTerm adds an Enter of its own | Their documentation. It was not read for this unit, and the name alone is taken from there |

## Domains read

`disciplines/design` (the levels, software design) of the notes of the team that are kept outside this repository.

## Scenario review

One run searched the 25 requirements and 88 scenarios of the delta `holder`. It returned 106 clauses, 23 of them not shown or shown in part, and 5 behaviors. The delta holds 25 requirements and 105 scenarios now.

Ended: 2026-12-25T13:17:14Z

Cut:

- "`hanji-holder send-text` sends a text to the agent of a session": split. Its scenario "The command is called without a session" showed a behavior that no sentence held. The requirement "`hanji-holder send-text` needs a session" holds the sentence and that scenario.
- "`hanji-holder send-text` names why a text was not sent": reworded. It speaks of a call with a session alone, and its sentence on the outputs names both outputs.
- "The holder ends after it got the text": reworded. It names an end without a `closing` and one with `handed-over` and a count of 1, which the clause treats alike.
- "A sent text reaches the program as one paste with Enter after it": split. The form of the paste and the form of the Enter depend on two modes. "The Enter of a sent text has the form that the program asked for" holds the second.
- "The kitty flags are those of the other screen": written. No scenario had the flag 8 on the other screen.
- "A sent text loses its control characters and the line ends at its end": split into "A sent text loses its control characters" and "A sent text loses the line ends at its end".
- "A tab and an empty line stand in the text": taken out. It joined four conditions of the two requirements, which stand in "A tab stands in the text", "An empty line stands in the text and several line ends at its end" and "A control character stands behind the line ends", each written for it.
- "Several lines for a program without marks": reworded. It names a program that never set mode 2004 and one that reset it. "The program asked for marks and took them back" is taken out for it.
- "A larger text": reworded. It names a text whose count of letters differs from its count of bytes.
- "The agent was ended by a signal", "The agent was not started since the computer was", "The agent is being started": taken out. The clause lists three states and treats them alike. "The agent does not run" and "The agent runs after a text was refused" are written for them.
- "The app attaches to a holder of the version before": written. No scenario showed the app speaking the version 2.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The input arrives in several pieces | | "The input comes in two pieces" |
| A tab of another device has the session | | "A tab of another device has the session" |
| The 10 seconds with a second connection, with a holder that does not read, and with a slow input and a slow holder | | "The second connection gets no answer", "The holder does not read the text", "The input ends late and the holder does not answer" |
| A `closing` with another name than `handed-over` after the text was sent | | "The holder closes the connection for another reason" |
| "Enter follows at once" gave no time | Enter follows the paste as the next input, and the holder waits for nothing between them | The scenarios of "Nothing comes between a sent text and its Enter" |
| Control characters for a program without marks | | "The program did not ask for marks and the text holds control characters" |
| Each kind of line end within a text, and a line end at its end alone | | "Several lines for a program without marks", "One line with a line end at its end" |
| The command itself refuses a text that is too long | | "No holder runs and the text is larger" |
| A text whose message is larger than a message may be | Such a message is answered as the requirement on a faulty message says, with `message-size` | "Another program sends a larger text" |
| Nothing is kept for a tab that is `off` | | "The agent runs after a text was refused" |
| The version 3 as the agreed one, and each other message under the version 2 | | "Both speak the version 3", "A viewer of the version before attaches", "A program of the version before reports", "The holder tells a viewer of the version before" |
| The count of bytes of a text whose letters are fewer | | "A text is taken" |
| After a handover with a count of 0 the new version does not answer, and no name fitted | `holder-not-reached` holds for the first message of a later connection too, when no holder took the text up | "The second connection gets no answer" |
| An input that ended after 2 seconds was given up after 1 | The command reads its input for at most 5 seconds from its start | "The input ends late", "The input does not end" |
| The holder sends Ctrl-U before the paste | The holder gives the program nothing before the paste, and nothing but the paste and its Enter | "A person has begun input" |
| A text for the session of the agent before reaches the agent that was started after it | A text is taken for a session only when it was reported since the program that runs was started | "The agent was started again and has not reported its session", "A holder of the version 0.2.0 handed the tabs over" |

Asked:

- none

Dropped:

- `text-not-read` for an input that did not end in time, `holder-not-reached` for no answer in time, and `answer-missing`: "The input does not end", "The holder does not answer the first message" and "The holder does not answer the text" of "`hanji-holder send-text` ends within 10 seconds", and "The holder ends after it got the text" show them.
- An entry of the log for a fault of an engine, and the log of access: sentences of the main specs that this unit does not change. "The engine of a working agent fails" of `holder` and "A device is paired, let in, attached and refused" of `remote` show them.
- The session in the entry of a sent text: "A text is taken" of "The holder writes what happened to a log" shows it.
- The version of the program in the first message: "Both speak a common version" of the main spec `holder` shows it.
- The messages that a connection takes after `report`, and `handed-over`: the scenarios of "A viewer sends these messages" show them.
- A text that was taken while the agent was `idle` reaches the program after the agent became `blocked`: the sentence "The status is read when the text is taken, and a text that was taken is given to the program whatever the status becomes" allows it, and "The agent begins to wait after a text was taken" shows it. The section Risks names the gap.

Not searched: the scenarios and the sentences that this review added, and the scenario "The command answers for a session of another form".
