## ADDED Requirements

### Requirement: `hanji-holder send-text` sends a text to the agent of a session

`hanji-holder send-text --session <id>` reads a text in UTF-8 from its standard input until its end, and sends it to the holder of the computer for the agent terminal of the tab that has the session `<id>`, as the spec `tabs` keeps it. It asks for no secret. It ends with 0 when the holder took the text, which says that the text waits for the program or was given to it, and not that the agent read it.

#### Scenario: A program outside sends a text

- **GIVEN** two tabs whose agents are `idle` and reported the sessions `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` and `c2b9e0d4-31a7-4f58-8c16-7de05a94b3f1`, and no attached viewer
- **WHEN** a program of the user that no terminal of hanji started runs the command with `--session 5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` and the input `버튼을 왼쪽으로 옮겨 줘`, without `HANJI_AGENT_SECRET` in its environment
- **THEN** the command ends with 0, the program of the first agent terminal gets the text, and that of the second gets nothing

#### Scenario: The tab has an open drawer

- **GIVEN** a tab with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` whose agent is `idle` and whose drawer is open and has the keyboard
- **WHEN** a text is sent for that session
- **THEN** the program of the agent terminal gets it, and the shell of the drawer gets nothing

#### Scenario: The agent does not read yet

- **GIVEN** a tab with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` whose agent is `idle` and whose program reads nothing for 20 seconds
- **WHEN** a text is sent for that session
- **THEN** the command ends with 0 before the program reads, and the program gets the text once it reads

#### Scenario: The input comes in two pieces

- **GIVEN** a tab with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` whose agent is `idle` and whose program set mode 2004
- **WHEN** the command runs for that session, and its input is `버튼을`, 1 second later ` 옮겨 줘`, and then its end
- **THEN** the command ends with 0, and the program gets `버튼을 옮겨 줘` as one paste with one Enter

#### Scenario: A tab of another device has the session

- **GIVEN** the app of this computer, which shows a tab of another device whose agent is `idle` and reported the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98`, and no tab of this computer with that session
- **WHEN** the command runs on this computer for that session
- **THEN** it ends with 1 and `session-unknown`, and the program on the other device gets nothing

### Requirement: `hanji-holder send-text` needs a session

Without `--session`, or without a word after it, the command ends with 1 and a line in its standard error output that names `--session`, and sends nothing.

#### Scenario: The command is called without a session

- **WHEN** the command runs with an input and without `--session`, and once more with `--session` as its last word
- **THEN** it ends with 1 each time with a line in the standard error output that names `--session`, and no program gets the text

### Requirement: `hanji-holder send-text` names why a text was not sent

When the command was called with a session and the text was not taken, it ends with 1 and writes one line to its standard error output, whose last word is the name of the reason. That is the name of the refusal when the holder refused the text, the name in the `closing` when the holder closed the connection for another reason than a handover, and otherwise one of these:

| Name | Reason |
| --- | --- |
| `text-not-read` | The input is not UTF-8, or it did not end in time. No holder got the text |
| `holder-not-reached` | No holder answered the first message of a connection in time, be it the first connection or a later one, and no holder took the text up |
| `answer-missing` | The text went to a holder, whole or in part, and neither an answer came nor a `handed-over` with a count of 0. The program may have got the text |

Such a call writes nothing else, neither to its standard error output nor to its standard output, whether the text was taken or not.

#### Scenario: The holder refuses the text

- **WHEN** a text is sent for a session that no tab has
- **THEN** the command ends with 1, its standard output is empty, and the last word of the one line in its standard error output is `session-unknown`

#### Scenario: The text is taken

- **WHEN** a text is sent for the session of an agent that is `idle`
- **THEN** the command ends with 0, and its standard output and its standard error output are empty

#### Scenario: No holder runs

- **WHEN** the command runs while no holder runs
- **THEN** it ends with 1 and `holder-not-reached`

#### Scenario: The input is not UTF-8

- **WHEN** the command runs with the bytes `61 FF 62` as its input
- **THEN** it ends with 1 and `text-not-read`, and no program gets a byte

#### Scenario: The holder is of a version without texts from outside

- **GIVEN** a holder that speaks the version 2 of the protocol alone, and a tab with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98`
- **WHEN** a text is sent for that session
- **THEN** the command ends with 1 and `version-not-common`, and the program gets nothing

### Requirement: `hanji-holder send-text` ends within 10 seconds

The command ends within 10 seconds, also when its input does not end and when the holder takes its connection and does not answer. It reads its input for at most 5 seconds from its start, and a holder that took its connection has until 8 seconds from that start to answer.

#### Scenario: The input does not end

- **WHEN** the command runs with an input that stays open after `a`, and once more with one that ends 6 seconds after the start of the command
- **THEN** it ends with 1 and `text-not-read` within 10 seconds each time, and no program gets a byte

#### Scenario: The input ends late

- **GIVEN** a process in the place of the holder that answers the first message at once and the text with `accepted` 2 seconds after it got it
- **WHEN** the command runs with an input that ends 4 seconds after the start of the command
- **THEN** the process got the whole text, and the command ends with 0

#### Scenario: The input ends late and the holder does not answer

- **GIVEN** a process in the place of the holder that answers the first message and then sends nothing
- **WHEN** the command runs with an input that ends 4 seconds after the start of the command
- **THEN** it ends with 1 and `answer-missing`, no earlier than 8 and no later than 10 seconds after its start

#### Scenario: The holder does not answer the first message

- **GIVEN** a process in the place of the holder that takes each connection and sends nothing
- **WHEN** the command runs with a text
- **THEN** it ends with 1 and `holder-not-reached` within 10 seconds, and the process got no `send text`

#### Scenario: The holder does not answer the text

- **GIVEN** a process in the place of the holder that answers the first message and then sends nothing
- **WHEN** the command runs with a text
- **THEN** it ends with 1 and `answer-missing` within 10 seconds

#### Scenario: The holder does not read the text

- **GIVEN** a process in the place of the holder that answers the first message and reads nothing after it
- **WHEN** the command runs with 1,000,000 letters `a`
- **THEN** it ends with 1 and `answer-missing` within 10 seconds

#### Scenario: The second connection gets no answer

- **GIVEN** a process in the place of the holder that ends the first connection, in one run without a byte and in another with `handed-over` and a count of 0 after it answered the first message and got the text, and that takes each further connection and sends nothing
- **WHEN** the command runs with a text
- **THEN** it ends with 1 and `holder-not-reached` within 10 seconds, each time

### Requirement: A text is never sent twice for one call

The command sends its text after the first answer of the holder. It connects again and sends the text once more only when the holder did not take the text up: when a connection ended before a first answer came, and when it ended with `handed-over` and a count of 0 messages. When a connection ends in any other way after the text was sent and before its answer, the command does not send the text again.

#### Scenario: A new version takes over before the text is taken up

- **GIVEN** a tab with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` whose agent is `idle`, and a handover that begins after the command got its first answer and before the holder takes up the text
- **WHEN** the new version has taken over
- **THEN** the program gets the text once, and the command ends with 0

#### Scenario: The connection is closed before the first answer

- **GIVEN** a process in the place of the holder that closes the first connection without a byte, and answers the first message and the text on the second one with `accepted`
- **WHEN** the command runs with a text
- **THEN** the process got one `send text`, and the command ends with 0

#### Scenario: The holder ends after it got the text

- **GIVEN** a process in the place of the holder that answers the first message, reads the `send text`, closes the connection without an answer, in one run without a `closing` and in another with `handed-over` and a count of 1, and takes further connections
- **WHEN** the command runs with a text
- **THEN** the process gets no second `send text`, and the command ends with 1 and `answer-missing`, each time

#### Scenario: The holder closes the connection for another reason

- **GIVEN** a process in the place of the holder that answers the first message, reads the `send text`, ends the connection with a `closing` that names `message-malformed` and a count of 0, and takes further connections
- **WHEN** the command runs with a text
- **THEN** the process gets no second `send text`, and the command ends with 1 and `message-malformed`

### Requirement: A sent text reaches the program as one paste with Enter after it

The program gets the text as the spec `window` gives it a paste: while its mode 2004 is set, between `CSI 200 ~` and `CSI 201 ~` with each line end as one line feed, and otherwise as it is. Enter follows the paste as the next input, and the holder waits for nothing between them. For a sent text the holder gives the program nothing before the paste, and nothing but the paste and its Enter, also when a viewer typed input before it that no Enter followed.

#### Scenario: The program asked for marks

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** the text `버튼을 옮겨 줘` is sent for its session
- **THEN** the program gets `CSI 200 ~`, the text, `CSI 201 ~` and the byte 0x0D, and nothing more

#### Scenario: The program did not ask for marks

- **GIVEN** an `idle` agent whose program did not set mode 2004
- **WHEN** the text `버튼을 옮겨 줘` is sent for its session
- **THEN** the program gets the text and the byte 0x0D, and nothing more

#### Scenario: A text of several lines with each kind of line end

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** a text is sent that holds `a`, CR and LF, `b`, LF, `c`, CR and `d`
- **THEN** the program gets `a`, `b`, `c` and `d` with one line feed between each two of them, between the marks, and then the byte 0x0D

#### Scenario: A person has begun input

- **GIVEN** an `idle` agent whose program set mode 2004, and a viewer that typed `테스트를` into its terminal and no Enter
- **WHEN** the text `버튼을 옮겨 줘` is sent for its session
- **THEN** the program gets, after the typed letters, `CSI 200 ~`, the text, `CSI 201 ~` and the byte 0x0D, and nothing more

### Requirement: The Enter of a sent text has the form that the program asked for

The Enter behind a sent text is `CSI 13u` while the kitty flag 8 is in force on the screen in use, and the byte 0x0D otherwise. No release of it is sent.

#### Scenario: The program wants every key as a sequence

- **GIVEN** an `idle` agent whose program set mode 2004 and the kitty flags 10
- **WHEN** a text is sent for its session
- **THEN** the program gets the text between the marks and then `CSI 13u`, and nothing for a release

#### Scenario: The kitty flags are those that tell keys apart

- **GIVEN** an `idle` agent whose program set mode 2004 and the kitty flags 1
- **WHEN** a text is sent for its session
- **THEN** the program gets the text between the marks and then the byte 0x0D

#### Scenario: The kitty flags are those of the other screen

- **GIVEN** an `idle` agent whose program set mode 2004 and the kitty flags 8 on the main screen, and then entered the alternate screen
- **WHEN** a text is sent for its session
- **THEN** the program gets the text between the marks and then the byte 0x0D

### Requirement: Nothing comes between a sent text and its Enter

The marks, the text and its Enter reach the program in one piece. No input of a viewer, no reply of the engine and no other sent text comes between them.

#### Scenario: A viewer types and the engine replies meanwhile

- **GIVEN** an `idle` agent whose program set mode 2004, asks for the place of the cursor again and again, and reads its input 100 bytes at a time with a pause
- **WHEN** a text of 300,000 bytes is sent for its session while a viewer types into the terminal
- **THEN** the program gets nothing of the viewer and no reply between `CSI 200 ~` and the byte 0x0D that follows `CSI 201 ~`

#### Scenario: Two programs send at once

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** two processes each send a text of 300,000 equal letters for its session at once
- **THEN** the program gets the one text with its marks and its Enter, and then the other with its own

### Requirement: A sent text loses its control characters

The holder takes out of a sent text the control characters that the spec `window` takes out of a paste. A tab stays.

#### Scenario: The text holds the end of the marks

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** a text is sent that holds `a`, `CSI 201 ~`, U+009B, U+007F, U+0003 and `b`
- **THEN** the program gets one `CSI 201 ~`, before the Enter that the holder adds, and `b` stands before it
- **AND** it gets none of the bytes 0x03 and 0x7F, and no U+009B

#### Scenario: A tab stands in the text

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** a text is sent that holds `a`, a tab and `b`
- **THEN** the program gets `a`, the tab and `b` between the marks

#### Scenario: The program did not ask for marks and the text holds control characters

- **GIVEN** an `idle` agent whose program did not set mode 2004
- **WHEN** a text is sent that holds `a`, U+0003, U+001B, U+007F, U+009B, a tab and `b`
- **THEN** the program gets `a`, the tab, `b` and the byte 0x0D, and nothing more

### Requirement: A sent text loses the line ends at its end

The holder takes off a sent text each line end that stands at its end once the control characters are out of it. A line end within the text stays.

#### Scenario: The input comes from `echo`

- **GIVEN** an `idle` agent whose program did not set mode 2004
- **WHEN** the command runs with the output of `echo '버튼을 옮겨 줘'` as its input
- **THEN** the command ends with 0, and the program gets the text and one byte 0x0D

#### Scenario: An empty line stands in the text and several line ends at its end

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** a text is sent that holds `a`, two line feeds, `b`, a line feed, CR and LF, and CR
- **THEN** the program gets `a`, two line feeds and `b` between the marks

#### Scenario: A control character stands behind the line ends

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** a text is sent that holds `a`, two line feeds and U+0000
- **THEN** the program gets `a` between the marks

### Requirement: Several lines are sent only to a program that asks for marks

While mode 2004 of the program is not set, a sent text with a line end in it, after those at its end were taken off, is refused whole with `paste-not-marked`.

#### Scenario: Several lines for a program without marks

- **GIVEN** an `idle` agent whose program did not set mode 2004, and one whose program set it and then reset it
- **WHEN** three texts of the lines `ls` and `pwd` are sent for the session of each, with a line feed, with CR and with CR and LF between the lines
- **THEN** the answer is `paste-not-marked` each time, and neither program gets anything

#### Scenario: One line with a line end at its end

- **GIVEN** an `idle` agent whose program did not set mode 2004
- **WHEN** three texts are sent for its session, `ls` with a line feed, with CR and with CR and LF at its end
- **THEN** each text is taken, and the program gets `ls` and one byte 0x0D for each

### Requirement: A sent text has at most 1,000,000 bytes

A text of more than 1,000,000 bytes of UTF-8, counted as it was given to the command, is refused whole with `text-too-long`. The command refuses it itself, and the holder refuses one that another program sends to it. A text that makes its message longer than a message may be gets no refusal: its connection is closed with `message-size`, as the requirement "A faulty message ends its viewer alone" says.

#### Scenario: The largest text

- **GIVEN** an `idle` agent whose program set mode 2004
- **WHEN** a text of 1,000,000 letters `a` is sent for its session
- **THEN** the command ends with 0, and the program gets the whole text

#### Scenario: A larger text

- **WHEN** the command runs with 1,000,001 letters `a`, with 3 MiB of them, and with 333,334 letters `한`, which are 1,000,002 bytes
- **THEN** it ends with 1 and `text-too-long` each time, and the program gets nothing

#### Scenario: Only a line end is too much

- **WHEN** the command runs with 1,000,000 letters `a` and a line feed after them
- **THEN** it ends with 1 and `text-too-long`

#### Scenario: No holder runs and the text is larger

- **WHEN** the command runs with 1,000,001 letters `a` while no holder runs
- **THEN** it ends with 1 and `text-too-long`

#### Scenario: Another program sends a larger text

- **WHEN** a process connects with `report` and sends a `send text` with 1,000,001 letters `a`, and another one a `send text` with 1,048,577 letters `a`
- **THEN** the first gets `text-too-long` with the number of its request, the second gets `closing` with `message-size`, and the program gets nothing of either

### Requirement: A sent text that holds nothing is refused

A text of which nothing but white space is left, after its control characters were taken out, is refused with `text-empty`.

#### Scenario: Texts that hold nothing

- **WHEN** the command runs with, one at a time, no input, a line feed, three spaces and a tab, and U+0003 and U+001B
- **THEN** it ends with 1 and `text-empty` each time, and the program gets no byte, not even an Enter

### Requirement: A text for a session that no tab has is refused

A sent text for a session that no tab has now is refused with `session-unknown`. A session that has not the form that the spec `tabs` gives belongs to no tab. While a program runs in the agent terminal of a tab, a text is taken for the session of that tab only when the session was reported since that program was started, and is refused with `session-unknown` otherwise.

#### Scenario: No tab ever had the session

- **WHEN** a text is sent for the session `0e6d3b18-94fc-4a25-b7d1-68c2f5a0e937`, which no agent reported
- **THEN** the answer is `session-unknown`

#### Scenario: The person began another conversation

- **GIVEN** a tab whose agent is `idle` and reported `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` and then, after `/clear`, `c2b9e0d4-31a7-4f58-8c16-7de05a94b3f1`
- **WHEN** a text is sent for each of the two sessions
- **THEN** the first gets `session-unknown`, and the program gets the second alone

#### Scenario: The conversation went to another tab

- **GIVEN** a tab whose agent is `idle` and reported `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98`, and a second tab whose agent is `idle` and reported the same session after it
- **WHEN** a text is sent for that session
- **THEN** the program of the second tab gets it, and that of the first gets nothing

#### Scenario: The agent was started again and has not reported its session

- **GIVEN** a tab without a resume command whose agent reported the session `s1`, was ended by a signal and was started again with Enter, and whose new agent reported `idle` and no session
- **WHEN** a text is sent for `s1`, the new agent then reports `s1`, and another text is sent for it
- **THEN** the first gets `session-unknown`, and the program gets the second alone

#### Scenario: A holder of the version 0.2.0 handed the tabs over

- **GIVEN** two tabs whose agents run, are `idle` and reported a session each under a holder of the version 0.2.0, the first with a resume command and the second without one, and a holder of this version that took over from it
- **WHEN** a text is sent for the session of each, the agent of the second tab then reports its session, and another text is sent for it
- **THEN** the program of the first tab gets its text, the first text for the second tab gets `session-unknown`, and the program of the second tab gets the second text alone

#### Scenario: The session has another form

- **WHEN** the command runs with a text and `--session --continue`, with an empty session, and with one of 200,000 letters
- **THEN** it ends with 1 and `session-unknown` each time

### Requirement: A text for an agent that does not run is refused

A sent text for a session whose agent terminal is `not-started`, `starting` or `ended` is refused with `not-running`. Nothing of it is kept for a later start, and no program is started for it.

#### Scenario: The agent does not run

- **GIVEN** three tabs that have a session, one whose agent was ended by a signal, one that is `off`, and one whose resume command is `starting`
- **WHEN** a text is sent for the session of each
- **THEN** the answer is `not-running` each time, and no program was started for the first two

#### Scenario: The agent runs after a text was refused

- **GIVEN** three tabs that have a session, one whose agent was ended by a signal, one that is `off`, and one whose resume command is `starting`
- **WHEN** a text is sent for the session of each, the person then starts the first agent with Enter and the second by showing its tab, and the three agents run
- **THEN** none of the three programs gets anything of the texts

### Requirement: A text is taken only while the agent has a status that is not `blocked`

A sent text is taken only while the tab of its session has a status, as the spec `tabs` gives it, and that status is not `blocked`. A text for a tab without a status is refused with `status-missing`, and one for a tab whose status is `blocked` with `agent-blocked`, whatever the kind of the wait. Nothing of a refused text is kept for a later status. The status is read when the text is taken, and a text that was taken is given to the program whatever the status becomes.

#### Scenario: The agent waits for the person

- **GIVEN** four agents whose main records are `blocked`, with the kinds `permission`, `question` and `auth` and without a kind
- **WHEN** a text is sent for the session of each
- **THEN** the answer is `agent-blocked` each time, and no program gets anything

#### Scenario: A helper of the agent waits

- **GIVEN** an agent whose main record is `working`, and whose record with the `id` `task/1` is `blocked`
- **WHEN** a text is sent for its session
- **THEN** the answer is `agent-blocked`, and the program gets nothing

#### Scenario: The agent has no status

- **GIVEN** an agent that runs and reported a session and no status
- **WHEN** a text is sent for its session
- **THEN** the answer is `status-missing`, and the program gets nothing

#### Scenario: The agent has another status

- **GIVEN** four agents that run and have the statuses `idle`, `working`, `done` and `error`
- **WHEN** a text is sent for the session of each
- **THEN** each text is taken, and each program gets its own

#### Scenario: The status changes after a text was refused

- **GIVEN** an agent that is `blocked`, and one without a status
- **WHEN** a text is sent for the session of each, and both agents then report `idle`
- **THEN** neither program gets anything of the texts

#### Scenario: The agent begins to wait after a text was taken

- **GIVEN** an `idle` agent whose program reads nothing
- **WHEN** a text is sent for its session and taken, the agent then reports `blocked`, and its program begins to read
- **THEN** the program gets the text and its Enter

### Requirement: A sent text gets the first refusal that applies

A sent text to which more than one refusal applies gets the first of these: `text-too-long`, `text-empty`, `session-unknown`, `not-running`, `status-missing`, `agent-blocked`, `paste-not-marked`, `input-full`.

#### Scenario: More than one refusal applies

- **GIVEN** a tab with the session `s1` whose agent was ended by a signal, and three tabs with the sessions `s2`, `s3` and `s4` whose programs run, did not set mode 2004 and have 4 MiB of input waiting, the first without a status, the second `blocked` and the third `idle`
- **WHEN** a process sends 1,000,001 spaces for the session `s5`, which no tab has, one space for `s5`, and `a` and `b` in two lines for each of `s1`, `s2`, `s3` and `s4`
- **THEN** it gets `text-too-long`, `text-empty`, `not-running`, `status-missing`, `agent-blocked` and `paste-not-marked`, in this order

#### Scenario: The command answers for a session of another form

- **WHEN** the command runs with `--session --continue` and 1,000,001 spaces, with one space, and with `a`
- **THEN** it ends with 1 and `text-too-long`, with 1 and `text-empty`, and with 1 and `session-unknown`, in this order

### Requirement: A sent text changes the size of no terminal

A sent text is typed by no viewer. The terminal keeps its size, and the viewer that decided the size before goes on deciding it.

#### Scenario: Two viewers show the terminal

- **GIVEN** a viewer with room for 200 columns and 50 rows that typed last into the terminal of an `idle` agent, and one with room for 100 columns and 30 rows that shows it too
- **WHEN** a text is sent for the session of that agent, and the first viewer then sends a `size` of 120 columns and 40 rows
- **THEN** the program gets no signal of a changed size at the text, and the terminal has 120 columns and 40 rows after the `size`

#### Scenario: Nobody shows the terminal

- **GIVEN** an `idle` agent whose terminal has 80 columns and 24 rows and is shown by no viewer
- **WHEN** a text is sent for its session
- **THEN** the terminal has 80 columns and 24 rows, and the program gets no signal

### Requirement: The version 2 of the protocol is spoken beside the version 3

The holder and the app speak the versions 2 and 3 of the protocol. Under the version 2 there is no `send text`, and every other message has the form that it has under the version 3.

#### Scenario: Both speak the version 3

- **GIVEN** a holder that speaks the versions 2 and 3, and an `idle` agent in one of its tabs
- **WHEN** the app attaches to it, and a process that speaks the versions 2 and 3 connects with `report` and sends a `send text` for the session of that agent
- **THEN** the first answer to each names the version 3, and the `send text` gets `accepted`

#### Scenario: A viewer of the version before attaches

- **WHEN** a viewer that speaks the version 2 alone attaches, on this computer or through the carrier of the spec `remote`, and sends one of each kind from the requests on the tabs to `colours`, in the form that the requirement "A viewer sends these messages" gives them
- **THEN** the first answer names the version 2, the holder carries out each of them, and the viewer gets the list with the tab that it opened and `accepted` for the opening

#### Scenario: A program of the version before reports

- **WHEN** a process that speaks the version 2 alone connects with `report` and sends a `session` and a `tell` with the secret of an agent terminal, and a `start report` with a secret that belongs to no start, in the form that the requirement "A viewer sends these messages" gives them
- **THEN** the first answer names the version 2, the first two get `accepted`, and the third gets `terminal-unknown`

#### Scenario: The holder tells a viewer of the version before

- **GIVEN** a viewer that speaks the version 2 alone, attached, and shows a tab that it opened with a drawer
- **WHEN** the program of the tab prints a line, sets a title, reports a status, rings and asks to copy a text, the viewer reads the history, sends input to a terminal whose program ended and a room of 0 columns, the records cannot be written, and a new version takes over
- **THEN** the viewer gets `tabs`, `terminal`, `bell`, `clipboard`, `screen`, `history`, `answer`, `input refused`, `size refused`, `records` and `closing`, each in the form in which a viewer under the version 3 gets it

#### Scenario: The app attaches to a holder of the version before

- **GIVEN** a running holder that speaks the version 2 alone, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened, and the person opens a tab
- **THEN** the first answer names the version 2, and the window shows the tab

#### Scenario: A text is sent under the version 2

- **WHEN** a process sends a first message with `report` and the version 2 alone, and then a `send text` for the session of an agent that runs
- **THEN** it gets `closing` with `message-malformed`, and the program gets nothing

## MODIFIED Requirements

### Requirement: The holder writes what happened to a log

The holder writes what happened to a log in the log folder of the user. An entry holds a time and the kind of the event: a start and an end of the holder with its version, the start and the end of a program with its process number and its status, a viewer that attached or left, a request that failed with the error of the system, a limit that was reached, a fault of an engine, each step of a handover, and a sent text that the holder took, with its session and the count of the bytes of the text that the program gets, without the marks and the Enter. A sent text that was refused gets no such entry. What happens to trust and to channels is in the log of access of the spec `remote`.

#### Scenario: Each kind of event happens

- **WHEN** a holder starts, a program is started and ends, a viewer attaches and leaves, a request fails with an error of the system, a limit is reached, a new version takes over, and the holder ends
- **THEN** the log at `~/Library/Logs/hanji/holder.log` has an entry for each with its time and its kind
- **AND** the entries hold the version of the holder, the process number and the status of the program, the error of the system, and each step of the handover

#### Scenario: A text is taken

- **GIVEN** an `idle` agent with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` whose program set mode 2004
- **WHEN** a text of 12 letters `a`, U+0003 and a line feed is sent for that session, and then the text `한글`
- **THEN** the log has one entry for each, with its time, its kind and that session, the first with the count 12 and the second with the count 6

#### Scenario: A text is refused

- **WHEN** a text is sent for the session `0e6d3b18-94fc-4a25-b7d1-68c2f5a0e937`, which no tab has
- **THEN** the log has no entry of a text that was taken, and nothing in it holds that session

### Requirement: The log holds nothing that was typed or shown

An entry of the log holds no output, no input, no title, no command, no folder and no environment of a program, no name of a tab, no prompt, no asked text, no place text and no sent text. The session of an agent stands in the entry of a sent text that the holder took for it, and in no other entry.

#### Scenario: A secret passes through a terminal

- **GIVEN** a tab whose command, folder name, environment, title, output, typed input, given name and session each hold the word `s3cr3t-7f`
- **WHEN** the terminal is started, used and closed
- **THEN** no log file holds that word

#### Scenario: A start with a secret in it fails

- **GIVEN** a folder that does not exist and a program that does not exist, each with the word `s3cr3t-7f` in its name
- **WHEN** a terminal is started in that folder, and another one with that program
- **THEN** the log has an entry for `folder-missing` and one for `command-missing`, and no log file holds that word

#### Scenario: A secret stands in a prompt and in the told texts

- **WHEN** an agent reports a prompt and a folder that each hold the word `s3cr3t-7f`, a program tells an asked text and a place text that each hold it, and each of the two is sent once more with a secret that no agent terminal has
- **THEN** no log file holds that word

#### Scenario: A secret stands in a sent text

- **WHEN** a text with the word `s3cr3t-7f` is sent for the session of an `idle` agent, and once more for a session that no tab has
- **THEN** the first is taken and the second is refused, and no log file holds that word

### Requirement: A viewer sends these messages

A viewer sends these messages:

| Message | Carries |
| --- | --- |
| first message | The name hanji, the versions, the version of the program, and `attach`, `take-over` or `report` |
| a request on the tabs | A request number and one of the changes `open`, `close`, `move`, `name`, `open-drawer` and `close-drawer`, with what the requirement on them names |
| start | A request number, a terminal whose program is not running, and the room for it. It starts the agent of a tab whose agent ended or was not started, and a drawer shell that ended |
| show | A request number, and for each terminal that the viewer shows from now on the room it has and the last sequence number it has |
| looking | The tab that the viewer shows, or none, and whether its window is in front |
| size | A terminal and the room that the viewer now has for it |
| input | A terminal, whether it is `typed` or a `report`, and the bytes |
| taken | A terminal and the sequence number up to which the viewer has taken its screen |
| read history | A request number, a terminal, the numbering of its rows, the first row and a count of rows |
| colours | The colours that a program gets when it asks for them |
| session | A request number, the secret of an agent terminal and the session, and with a prompt that prompt and the folder of the agent, as the spec `tabs` says |
| tell | A request number, the secret of an agent terminal, and the asked text, the place text, both or neither, as the spec `tabs` says |
| send text | A request number, a session and a text for the program of the agent terminal that has that session |
| start report | A request number, the secret of a start, and that its program runs or why it does not. hanji itself sends it while it starts a program |

The room for a terminal is its columns, its rows, and the width and the height of a cell in pixels. Input is `typed` when it comes from a key, a press of the mouse, a turn of the wheel or a paste, and a `report` when it tells of a motion of the mouse, a release or the focus. A sequence number also names the engine that gave it, since a terminal gets a new engine when it is started again and after a fault.

#### Scenario: Each message is sent

- **WHEN** a viewer attaches with its first message and sends one of each kind from the requests on the tabs to `colours`, with the fields that the table names
- **THEN** the holder carries out each of them, and the viewer stays attached

#### Scenario: A program reports

- **WHEN** a terminal is started, and its program connects with `report` and sends a `session` with the secret of that terminal
- **THEN** hanji has sent one `start report` for the start and the terminal is `running`, and the `session` gets `accepted`

#### Scenario: A program reports a prompt and tells the texts of its tab

- **WHEN** the program of an agent terminal connects with `report` and sends a `session` with a prompt and a folder, and then a `tell` with an asked text and a place text, each with the secret of that terminal
- **THEN** each gets `accepted`, and the tab has the two told texts

#### Scenario: A telling names one text or none

- **WHEN** the program of an agent terminal connects with `report` and sends a `tell` with an asked text alone, one with a place text alone and one with neither, each with the secret of that terminal
- **THEN** each gets `accepted` with its number, the first changes the asked text alone, the second the place text alone, and the third no text

#### Scenario: A program outside sends two texts over one connection

- **GIVEN** an `idle` agent with the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98`
- **WHEN** a process that no terminal of hanji started connects with `report` and sends a `send text` with that session and `a`, and one with that session and `b`
- **THEN** each gets `accepted` with its number, and the program gets `a` with its Enter and then `b` with its own

#### Scenario: hanji reports why a program does not run

- **WHEN** a viewer opens a tab with the command `no-such-program`, whose program is in no folder of the `PATH`
- **THEN** hanji has sent one `start report` for the start that names `command-missing`, and the viewer gets `command-missing` for its request

#### Scenario: A new version is asked to take over

- **GIVEN** a new version that lies ready
- **WHEN** a process connects and sends a first message with the name hanji, its versions and `take-over`
- **THEN** the new version takes over, and the process gets `closing` with `handed-over`

#### Scenario: A terminal gets another engine

- **GIVEN** a viewer that shows a terminal and has its screen up to a sequence number
- **WHEN** the engine of the terminal fails, or the program ends and is started again
- **THEN** the sequence number of the next `screen` names another engine than the one before

#### Scenario: Each terminal without a program is started

- **GIVEN** an agent terminal that is `ended`, one that is `not-started`, and a drawer shell that is `ended`
- **WHEN** a viewer sends `start` for each of the three
- **THEN** each of them has the state `running`

#### Scenario: A program asks for the size of its cells

- **GIVEN** a viewer that shows a terminal with a room of 80 columns and 24 rows, whose cells are 8 pixels wide and 16 high
- **WHEN** the program asks the system for the size of its terminal
- **THEN** it gets 80 columns, 24 rows, 640 pixels and 384 pixels

#### Scenario: The app says where input comes from

- **GIVEN** a program that asked for each motion of the mouse and for the focus
- **WHEN** the person presses a key, turns the wheel, presses a button of the mouse and pastes a text, and then moves the mouse, lets go of its button and leaves the window
- **THEN** the app sends the input of the first four as `typed`, and that of the last three as a `report`

### Requirement: A connection takes the messages of its purpose alone

After `report` a connection takes `session`, `tell`, `send text` and `start report` alone, and after `attach` none of the four. After `take-over` it takes no message: its first message is the request for the handover, and the holder ends the connection with a `closing` that names `handed-over`, or why the old version goes on. A message of another purpose is a faulty one: nothing of it is carried out, and its connection is closed with `message-malformed`.

#### Scenario: A message of the other purpose is sent

- **WHEN** a viewer that attached sends a `session` with the secret of an agent terminal, another one a `tell` with that secret, a third one a `start report` with the secret of a start, and a process that connected to report sends an `input`
- **THEN** no session, no text of a tab and no start changes, no byte of the input reaches a program, and each of the four gets `closing` with `message-malformed`

#### Scenario: An attached viewer sends a text for a session

- **WHEN** a viewer that attached sends a `send text` for the session of an agent that runs
- **THEN** it gets `closing` with `message-malformed`, and the program gets nothing

#### Scenario: A handover is refused

- **GIVEN** a process that connected with `take-over` and whose state the new version cannot read
- **WHEN** the handover ends
- **THEN** the process gets `closing` with `state-not-read`, and the old version goes on

#### Scenario: A message comes after the request for a handover

- **GIVEN** a process that connected with `take-over`, and a new version whose trial goes on
- **WHEN** the process sends an `input`, a `close` or a `show`
- **THEN** it gets `closing` with `message-malformed`, and no program, tab or screen is touched by it

### Requirement: Input that a program does not read is bounded

At most 4 MiB of input wait for one program, the replies of its engine and the sent texts with their marks and their Enter among them. An `input` that would go above it is refused whole, and its viewer gets `input refused` with `input-full`. A `send text` that would go above it is refused whole with the answer `input-full`. A reply that would go above it is dropped and logged. The other terminals take their input meanwhile. The byte of Ctrl-C that is sent while input waits for a program waits behind that input, so that it does not end a program that never reads. Closing the tab ends such a program. Input that waits when its program ends goes with that program, and no program that is started in the terminal later reads it.

#### Scenario: A program does not read

- **GIVEN** a program that never reads its input, with 4 MiB waiting for it
- **WHEN** a viewer sends 10 bytes more to it and 10 bytes to another terminal
- **THEN** it gets `input-full` for the first, no part of those 10 bytes waits, and the other program reads its 10

#### Scenario: A text is sent to a program that does not read

- **GIVEN** an `idle` agent whose program set mode 2004 and never reads its input, with 4 MiB less 20 bytes waiting for it
- **WHEN** a text of 8 letters is sent for its session, and then one of 7 letters
- **THEN** the first gets `input-full` and no part of it waits, and the second, which has 20 bytes with its marks and its Enter, gets `accepted`

#### Scenario: The engine replies to a program that does not read

- **GIVEN** a program that never reads its input, with 4 MiB waiting for it
- **WHEN** the program asks for the place of the cursor
- **THEN** the same 4 MiB wait and nothing of the reply, and the log has an entry with `input-full`

#### Scenario: Ctrl-C is sent behind input that waits

- **GIVEN** a tab whose agent is `sleep 1000`, and for which 1 MiB of lines of 80 letters waits
- **WHEN** a viewer sends the byte of Ctrl-C to it, and closes the tab 1 second later
- **THEN** `sleep` ran until the close, and has ended after it

#### Scenario: The program ends while input waits

- **GIVEN** a program that never reads its input, and 1 MiB of the letter `a` that waits for it
- **WHEN** the program ends, a viewer sends `start` for the terminal and then `b` as input, and the program that was started writes what it reads to a file
- **THEN** the file holds `b` alone

### Requirement: A new version of the protocol comes with a newer version of the programs

The repository holds a list that names, for each version of the protocol from 2 on, the version of the programs from which on each build speaks it. A check that runs with the tests of the repository fails, and names the two versions, when the highest version of the protocol that the programs speak is not the last entry of the list, when the list leaves out a version of the protocol, when the version of the programs is older than the one of the last entry, and when an entry does not name a newer version of the programs than the entry before it. So an app that speaks a newer version of the protocol is always newer than each holder that does not speak it, and brings its own holder as the requirement `The app brings the newer holder` says.

#### Scenario: The versions as committed

- **WHEN** the check reads the repository
- **THEN** it passes: the programs have the version 0.3.0 and speak the version 3 of the protocol as their highest, whose entry names 0.3.0, and the entry of the version 2 names 0.2.0

#### Scenario: The protocol gets a version and the list does not

- **WHEN** the check runs with programs of the version 0.2.0 that speak the version 3 of the protocol, and the list ends with the version 2
- **THEN** it fails and names the version 3 of the protocol and 0.2.0

#### Scenario: The list gets an entry and the protocol keeps its version

- **WHEN** the check runs with programs of the version 0.3.0 that speak the version 2 of the protocol, and the list ends with the version 3, whose entry names 0.3.0
- **THEN** it fails and names the version 3 of the protocol and 0.3.0

#### Scenario: The list leaves out a version

- **WHEN** the check runs with programs of the version 0.4.0 that speak the version 4 of the protocol, and the list holds the version 2 with 0.2.0 and the version 4 with 0.4.0
- **THEN** it fails and names the version 3 of the protocol and 0.4.0

#### Scenario: The tests of the repository are run

- **GIVEN** a repository whose programs speak a version of the protocol that is not in the list
- **WHEN** a person runs the tests of the repository, and no other command
- **THEN** the check has run, and the tests fail with what it names

#### Scenario: The list gets an entry and the programs keep their version

- **WHEN** the check runs with programs of the version 0.2.0 that speak the version 3, and the entry of 3 names 0.2.0, or names 0.3.0
- **THEN** it fails each time and names the version 3 of the protocol and 0.2.0, for the first because 0.2.0 is not newer than the entry before, and for the second because the programs are older than their entry

#### Scenario: Both are raised

- **WHEN** the check runs with programs of the version 0.3.0 that speak the version 3, and the entry of 3 names 0.3.0
- **THEN** it passes

#### Scenario: The programs get a version and the protocol does not

- **WHEN** the check runs with programs of the version 0.2.1 that speak the version 2, whose entry names 0.2.0
- **THEN** it passes

#### Scenario: A holder from before the raised version runs

- **GIVEN** a running holder of the version 0.2.0 that speaks the version 2 of the protocol alone, with programs in its tabs
- **WHEN** the app of the version 0.3.0, which speaks the versions 2 and 3, is opened
- **THEN** the holder of 0.3.0 takes over, the window shows the tabs, and each program runs on
