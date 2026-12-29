# holder

## ADDED Requirements

### Requirement: The holder has one quick shell

The quick shell is a terminal without a command in the home folder of the user, and belongs to no tab. A holder has one at most. A viewer asks for it with `open-quick-terminal`: when none was started, or the one before ended, the holder starts one in an empty terminal, and otherwise it starts nothing. The answer is `accepted` with the terminal once the program runs, or the name of the result of a start that failed. The quick shell needs no viewer: it runs on when the last one that asked for it leaves.

#### Scenario: The first request

- **GIVEN** a holder without a quick shell, and a user with the home folder `/Users/person`
- **WHEN** a viewer sends `open-quick-terminal` with a room of 80 columns and 24 rows
- **THEN** the login shell of the user runs in `/Users/person` in a terminal of 80 columns and 24 rows, and the viewer gets `accepted` with that terminal

#### Scenario: A second request

- **GIVEN** a quick shell that runs and whose screen holds `kept`
- **WHEN** another viewer sends `open-quick-terminal` and shows the terminal that it gets
- **THEN** it gets the same terminal, whose screen holds `kept`, and no further program was started

#### Scenario: Two requests at one moment

- **GIVEN** a holder without a quick shell, and a user whose shell takes 3 seconds to read its startup files
- **WHEN** two viewers send `open-quick-terminal` at the same moment
- **THEN** both get `accepted` with the same terminal, in which one shell runs

#### Scenario: The shell ended

- **GIVEN** a quick shell that ended and whose screen holds `before`
- **WHEN** a viewer sends `open-quick-terminal`
- **THEN** a new shell runs, and the terminal holds no `before`

#### Scenario: The last viewer that asked leaves

- **GIVEN** a quick shell that runs and whose screen holds `kept`, and one viewer that asked for it
- **WHEN** that viewer closes its connection or is ended with SIGKILL, and 60 seconds later another one attaches, sends `open-quick-terminal` and shows the terminal that it gets
- **THEN** the shell of before runs in that terminal, whose screen holds `kept`

#### Scenario: The start fails

- **GIVEN** a user whose home folder may not be entered, and in another run a holder with 128 terminals
- **WHEN** a viewer sends `open-quick-terminal`
- **THEN** it gets `folder-missing` in the first and `no-terminal` in the second, and the holder has no quick shell

### Requirement: The quick shell has the environment of a drawer shell

The holder makes the environment of the quick shell as that of a drawer shell, without the two variables that an agent terminal alone has.

#### Scenario: The environment of the quick shell

- **WHEN** the quick shell prints its environment
- **THEN** it has what the shell of a drawer has, and neither `HANJI_AGENT_SECRET` nor `HANJI_HOLDER`

### Requirement: The quick shell is told to the viewers that asked for it alone

A viewer gets the messages `terminal` and `bell` of the quick shell from its first `open-quick-terminal` on. To every other viewer the holder tells nothing of it, and the list of the tabs does not hold it.

#### Scenario: One of two viewers asked

- **GIVEN** two viewers, of which one sent `open-quick-terminal`
- **WHEN** the quick shell sets a title, rings and ends
- **THEN** the first viewer gets the messages `terminal` and `bell` for it, the last with the state `ended`, and the second gets no message

#### Scenario: The list of the tabs changes

- **GIVEN** a holder without a tab, a quick shell that runs, and two viewers, of which one asked for it
- **WHEN** one of the two opens a tab
- **THEN** the `tabs` that each of them gets holds that tab alone

### Requirement: A handover carries the quick shell

A handover carries the quick shell as it carries the terminals of the tabs.

#### Scenario: A new version takes over

- **GIVEN** a quick shell that runs a program that counts upward without end
- **WHEN** a new version takes over, and a viewer attaches and sends `open-quick-terminal`
- **THEN** it gets the terminal of before, and no number of the count is missing or doubled

### Requirement: The quick shell is in no record

No record holds the quick shell, so a holder that starts after another one ended or failed has none.

#### Scenario: The holder starts again

- **GIVEN** a quick shell that runs, and a tab
- **WHEN** the computer is restarted, or the holder is killed and started again, and a viewer attaches
- **THEN** the holder has the tab and no quick shell, and no file in its folder names the quick shell

### Requirement: The version 4 of the protocol is spoken beside the version 5

The holder and the app speak the versions 2, 3, 4 and 5 of the protocol. Under the versions 2, 3 and 4 there is no `open-quick-terminal`, and the app sends none to a holder with which it agreed on one of them. Every other message, those of the second socket among them, has under the versions 4 and 5 the form that it had before the version 5.

#### Scenario: Both speak the version 5

- **WHEN** the app attaches to a holder of its own build
- **THEN** the first answer names the version 5

#### Scenario: A viewer of the version before attaches

- **GIVEN** a quick shell that runs
- **WHEN** a viewer that speaks the version 4 alone, the version 3 alone or the version 2 alone attaches, on this computer or through the carrier of the spec `remote`, opens a tab, types into it, and sends one of each other kind from the requests on the tabs to `colours`, in the form that the requirement "A viewer sends these messages" gives them
- **THEN** the first answer names that version, the tab is opened and its program gets what was typed, the holder carries out each of the others, and nothing that the viewer gets names the quick shell

#### Scenario: A program of the version before reports

- **GIVEN** an agent terminal, and a second one whose agent is `idle` and has a session
- **WHEN** a process that speaks the version 4 alone, or the version 3 alone, connects with `report` and sends a `session` and a `tell` with the secret of the first, a `send text` for the session of the second, and a `start report` with a secret that belongs to no start, in the form that the requirement "A viewer sends these messages" gives them
- **THEN** the first answer names that version, the first three get `accepted`, and the fourth gets `terminal-unknown`

#### Scenario: The holder tells a viewer of the version before

- **GIVEN** a viewer that speaks the version 4 alone, the version 3 alone or the version 2 alone, attached, and shows a tab that it opened with a drawer
- **WHEN** the program of the tab prints a line, sets a title, reports a status, rings and asks to copy a text, the viewer reads the history, sends input to a terminal whose program ended and a room of 0 columns, the records cannot be written, and a new version takes over
- **THEN** the viewer gets `tabs`, `terminal`, `bell`, `clipboard`, `screen`, `history`, `answer`, `input refused`, `size refused`, `records` and `closing`, each in the form in which a viewer under the version 5 gets it

#### Scenario: The quick shell is asked for under an older version

- **WHEN** a viewer that agreed on the version 4, on the version 3, or on the version 2, sends an `open-quick-terminal`
- **THEN** it gets `closing` with `message-malformed`, and no shell is started

#### Scenario: The app attaches to a holder of the version before

- **GIVEN** a running holder that speaks the versions 2, 3 and 4, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened, and the person opens a tab
- **THEN** the first answer names the version 4, and the window shows the tab

#### Scenario: The key is pressed beside a holder of the version before

- **GIVEN** a running holder whose highest version of the protocol is 4, 3 or 2
- **WHEN** the person presses the key of the quick terminal, and then `다시 시도`
- **THEN** the holder gets no `open-quick-terminal`

#### Scenario: The other messages keep their bytes

- **WHEN** the tests of the protocol write each message of a viewer, of the holder and of the second socket other than `open-quick-terminal` and the answer that names the quick shell, and read it back
- **THEN** each has the bytes that those tests held for it before the version 5

## MODIFIED Requirements

### Requirement: A program that outlived a failed holder is ended by the next one

A program whose holder failed loses its terminal and gets a hang-up from the system. When it still runs as the next holder starts, that holder ends it and the rest of its process group with SIGKILL before it takes a viewer, so that the agent of a tab does not run twice. The holder knows the program by its process number and the time of its start, which the holder before wrote with its records before it answered the start, and ends no program outside that group. When the program has ended and others of its group run on, the holder cannot tell that group from a later one with the same number, and ends none of them. A program whose time of start the system did not tell within 1 second is not in the records, and is not ended. A program that is started while the records cannot be saved is not in them until a write succeeds, so that the next holder does not know it before that, and does not end it. The quick shell is not in the records either, and is not ended. The holder waits 2 seconds at most for a program that SIGKILL does not end at once, such as one that waits for a file system that does not answer, and then takes viewers. Until that program has ended, a `start` for its terminal gets `already-running`.

#### Scenario: An agent ignores the hang-up

- **GIVEN** a tab whose agent ignores SIGHUP, SIGINT and SIGTERM and goes on without a terminal
- **WHEN** the holder is ended with SIGKILL, and a viewer attaches to the next one and sends `start` for the agent terminal of that tab
- **THEN** the agent of before had ended when the viewer was attached, and one agent of that tab runs

#### Scenario: The holder is killed at the answer to a start

- **GIVEN** a tab that is `ended`, and whose agent ignores SIGHUP
- **WHEN** a viewer sends `start` for its agent terminal, the holder is ended with SIGKILL as soon as `accepted` has come, and a viewer attaches to the next one
- **THEN** the agent that was started had ended when the viewer was attached

#### Scenario: A program that the agent started ignores the hang-up too

- **GIVEN** a tab whose agent ignores SIGHUP, and a `sleep 1000` that the agent started in its own process group and that ignores SIGHUP too
- **WHEN** the holder is ended with SIGKILL, and a viewer attaches to the next one
- **THEN** the agent and that `sleep` had ended when the viewer was attached

#### Scenario: Only a program that the agent started is left

- **GIVEN** a tab whose agent ends at SIGHUP, and a `sleep 1000` that the agent started in its own process group and that ignores SIGHUP
- **WHEN** the holder is ended with SIGKILL, the agent has ended, and a viewer attaches to the next holder
- **THEN** that `sleep` runs on

#### Scenario: A program that the agent started is in another process group

- **GIVEN** a tab whose agent ignores SIGHUP, and a `sleep 1000` that the agent started in another process group than its own and that ignores SIGHUP too
- **WHEN** the holder is ended with SIGKILL, and a viewer attaches to the next one
- **THEN** the agent had ended when the viewer was attached, and that `sleep` runs on

#### Scenario: An agent does not end at SIGKILL

- **GIVEN** a tab whose agent waits for a file system that does not answer, so that SIGKILL does not end it
- **WHEN** the holder is ended with SIGKILL, a viewer attaches to the next one and sends `start` for the agent terminal of that tab, and sends it once more after the file system answered and the agent ended
- **THEN** the next holder took the viewer 2 seconds after it began to end the agent, the first `start` gets `already-running` and no second agent runs, and the second one gets `accepted`

#### Scenario: Another program has the number now

- **GIVEN** a program that ended with its holder, and another program of the user that got its process number since
- **WHEN** the next holder starts
- **THEN** that other program runs on

#### Scenario: The system does not tell when a program was started

- **GIVEN** a program that ignores SIGHUP, and whose time of start the system had not told 1 second after its start
- **WHEN** the holder is ended with SIGKILL, and a viewer attaches to the next one
- **THEN** the records do not name the program, and it runs on

#### Scenario: A program is started while the records cannot be saved

- **GIVEN** a disk that takes no write, and a tab that is `ended` and whose agent ignores SIGHUP
- **WHEN** a viewer sends `start` for its agent terminal and gets `accepted` and `not-saved`, the holder is ended with SIGKILL before a write succeeded, and a viewer attaches to the next one
- **THEN** the agent that was started runs on

#### Scenario: The records are saved after the start

- **GIVEN** a disk that takes no write, and a tab that is `ended` and whose agent ignores SIGHUP
- **WHEN** a viewer sends `start` for its agent terminal and gets `accepted` and `not-saved`, the disk takes writes again and the viewer gets `saved`, the holder is ended with SIGKILL, and a viewer attaches to the next one
- **THEN** the agent that was started had ended when the viewer was attached

#### Scenario: The quick shell ignores the hang-up

- **GIVEN** a quick shell that ignores SIGHUP and goes on without a terminal
- **WHEN** the holder is ended with SIGKILL, and a viewer attaches to the next one and sends `open-quick-terminal`
- **THEN** the shell of before runs on, and the viewer gets a terminal with a new one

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
| open quick terminal | A request number and the room for the quick shell, as the requirement "The holder has one quick shell" says |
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

### Requirement: The holder sends these messages

The holder sends these messages:

| Message | Carries |
| --- | --- |
| first answer | The version that was agreed, the version of the holder and the number of this holder |
| tabs | The whole list of the tabs in their order, and for each its number, its name, its place text, its folder, its agent terminal, its drawer shell or none, whether its drawer is open, and whether the last report of its agent was seen, as the spec `tabs` says |
| terminal | A terminal, its state, its size once a program was started in it, its title, and every status record that its engine holds, in the order in which they were reported last |
| bell | A terminal |
| clipboard | A terminal that the viewer shows, and the text that its program asked to copy |
| screen | A terminal, a sequence number, the size, which of its two screens it is, the numbering of the rows and, on the main screen, the number of the first row and that of the oldest row that is kept, the cursor, the modes that a viewer needs to write input, the rows that changed, and whether more of the same screen follows |
| history | The request number, the numbering, the rows, the oldest row that is kept, and whether more rows follow |
| answer | The request number, and `accepted`, with the tab for an `open` and the terminal for an `open-quick-terminal`, or the name of the refusal, with the folder for `folder-missing`, the program for `command-missing` and the work that would stop for `needs-confirmation` |
| input refused | A terminal and the name of the refusal |
| size refused | A terminal and the name of the refusal |
| records | `saved`, `not-saved`, or `set-aside` with the name of a file |
| closing | The reason, and the count of the messages of this viewer that the holder has handled after its first message |

The state of a terminal is `not-started`, `starting`, `running`, or `ended` with a status or a signal. The conditions of a tab in the spec `tabs` are made of it.

#### Scenario: A program does what a viewer is told

- **GIVEN** a viewer that shows a terminal from whose screen no row has left
- **WHEN** its program prints a line, sets a title, reports a status and rings
- **THEN** the viewer gets `screen`, `terminal` and `bell` for that terminal, each with what the table names
- **AND** the `screen` names 0 as the number of its first row and as that of the oldest row that is kept

#### Scenario: The texts of a tab change

- **GIVEN** a viewer that does not show the terminal of a tab that a person named `로그인`
- **WHEN** a program tells the asked text `로그인 고치기` and the place text `fix-login` of that tab
- **THEN** the viewer gets `tabs`, in which the tab has the name `로그인` and the place text `fix-login`, and nothing of the message holds `로그인 고치기`

#### Scenario: A program goes to the alternate screen

- **GIVEN** a viewer that shows a terminal
- **WHEN** its program switches to the alternate screen and prints `other`
- **THEN** the `screen` with `other` says that it is the alternate one, and names the numbering of the rows and neither the number of a first row nor that of the oldest row

#### Scenario: An agent reports for itself and for a helper

- **GIVEN** an agent that reported `working` for itself, and then `blocked` with the `id` `task/1`
- **WHEN** it reports `working` for itself once more
- **THEN** the `terminal` message holds two status records, first the one with the `id` `task/1` and then the one without an `id`

#### Scenario: A refusal names what it is about

- **GIVEN** a tab whose agent is `working`
- **WHEN** a viewer opens a tab in the folder `/nowhere`, which does not exist, opens one with the command `no-such-program`, which is in no folder of the `PATH`, and closes the tab of the agent without a confirmation
- **THEN** it gets `folder-missing` with `/nowhere`, `command-missing` with `no-such-program`, and `needs-confirmation` with the work of the agent

#### Scenario: The records are set aside and saved later

- **GIVEN** a file of the records that was cut in the middle, and a holder that set it aside as it started
- **WHEN** a viewer attaches, and a write of the records fails and the next one succeeds
- **THEN** the viewer gets `records` three times: `set-aside` with the name of the file, `not-saved`, and `saved`

#### Scenario: A program asks to copy a text

- **GIVEN** two viewers, of which one shows the terminal
- **WHEN** its program asks to copy `abc`
- **THEN** the viewer that shows the terminal gets `clipboard` with `abc`, and the other gets no `clipboard`

#### Scenario: A viewer gets each of the other messages

- **GIVEN** a viewer that attached and opened a tab with a drawer
- **WHEN** it reads the history, sends input to a terminal whose program ended, sends a room of 0 columns, the records cannot be written, and a new version takes over
- **THEN** it got `first answer`, `tabs`, `answer`, `history`, `input refused`, `size refused`, `records` and `closing`, each with what the table names
- **AND** the count in the `closing` is that of all messages that the viewer sent after its first one

#### Scenario: A terminal goes through its states

- **GIVEN** a viewer that takes each message at once, and an agent terminal that is `not-started` after a restart of the holder
- **WHEN** the viewer sends `start`, and the program runs and ends with the status 3
- **THEN** the `terminal` messages it gets name `not-started`, `starting`, `running` and `ended` with 3, in this order
- **AND** when the viewer sends `start` again and the program is ended with SIGKILL from outside, the last `terminal` message names `ended` with the signal 9

#### Scenario: A terminal has a size from its first program on

- **GIVEN** an agent terminal that is `not-started` after a restart of the holder
- **WHEN** a viewer attaches and sends `start` with a room of 80 columns and 24 rows, and the program runs and ends
- **THEN** the `terminal` message with `not-started` names no size, and those with `running` and with `ended` name 80 columns and 24 rows

### Requirement: A viewer that attaches gets the present state

After the first answer a viewer gets the list of the tabs and one `terminal` message for each terminal of a tab, and after its `show` the screen of each terminal that it named.

#### Scenario: A viewer attaches and asks for nothing yet

- **GIVEN** a holder with two tabs, one of which has a drawer shell
- **WHEN** a viewer attaches and sends nothing after its first message
- **THEN** it gets the first answer, then the list with both tabs and one `terminal` message for each of the three terminals, and no screen

#### Scenario: A viewer attaches after hours of output

- **GIVEN** a program that printed for hours while no viewer was attached
- **WHEN** a viewer attaches and shows its terminal
- **THEN** it gets the present screen, with the same cells, cursor and modes that the holder has

#### Scenario: A viewer attaches while the quick shell runs

- **GIVEN** a holder with one tab without a drawer shell, and a quick shell that runs
- **WHEN** a viewer attaches and sends nothing after its first message
- **THEN** it gets the first answer, then the list with the tab and one `terminal` message, that of the agent terminal of the tab

### Requirement: A new version of the protocol comes with a newer version of the programs

The repository holds a list that names, for each version of the protocol from 2 on, the version of the programs from which on each build speaks it. A check that runs with the tests of the repository fails, and names the two versions, when the highest version of the protocol that the programs speak is not the last entry of the list, when the list leaves out a version of the protocol, when the version of the programs is older than the one of the last entry, and when an entry does not name a newer version of the programs than the entry before it. So an app that speaks a newer version of the protocol is always newer than each holder that does not speak it, and brings its own holder as the requirement `The app brings the newer holder` says.

#### Scenario: The versions as committed

- **WHEN** the check reads the repository
- **THEN** it passes: the programs have the version 0.5.0 and speak the version 5 of the protocol as their highest, whose entry names 0.5.0, the entry of the version 4 names 0.4.0, that of the version 3 names 0.3.0, and that of the version 2 names 0.2.0

#### Scenario: The protocol gets a version and the list does not

- **WHEN** the check runs with programs of the version 0.2.0 that speak the version 3 of the protocol, and the list ends with the version 2
- **THEN** it fails and names the version 3 of the protocol and 0.2.0

#### Scenario: The list gets an entry and the protocol keeps its version

- **WHEN** the check runs with programs of the version 0.3.0 that speak the version 2 of the protocol, and the list ends with the version 3, whose entry names 0.3.0
- **THEN** it fails and names the version 3 of the protocol and 0.3.0

#### Scenario: The list leaves out a version

- **WHEN** the check runs with programs of the version 0.4.0 that speak the version 4 of the protocol, and the list holds the version 2 with 0.2.0 and the version 4 with 0.4.0, or the version 3 with 0.3.0 and the version 4 with 0.4.0, or no entry
- **THEN** it fails each time and names 0.4.0, with the version 3 of the protocol for the first list and the version 2 for the two others

#### Scenario: The tests of the repository are run

- **GIVEN** a repository whose programs speak a version of the protocol that is not in the list
- **WHEN** a person runs the tests of the repository, and no other command
- **THEN** the check has run, and the tests fail with what it names

#### Scenario: The list gets an entry and the programs keep their version

- **WHEN** the check runs with programs of the version 0.2.0 that speak the version 3, and the entry of 3 names 0.2.0, or names 0.3.0
- **THEN** it fails each time and names the version 3 of the protocol and 0.2.0, for the first because 0.2.0 is not newer than the entry before, and for the second because the programs are older than their entry

#### Scenario: An entry before the last names no newer version

- **WHEN** the check runs with programs of the version 0.4.0 that speak the version 4, and the list holds the version 2 with 0.2.0, the version 3 with 0.2.0 or with 0.1.0, and the version 4 with 0.4.0
- **THEN** it fails each time and names the version 3 of the protocol and the version of its entry

#### Scenario: Both are raised

- **WHEN** the check runs with programs of the version 0.3.0 that speak the version 3, and the entry of 3 names 0.3.0
- **THEN** it passes

#### Scenario: The programs get a version and the protocol does not

- **WHEN** the check runs with programs of the version 0.2.1 that speak the version 2, whose entry names 0.2.0
- **THEN** it passes

#### Scenario: A holder from before the raised version runs

- **GIVEN** on macOS a running holder of the version 0.4.0 that speaks the versions 2, 3 and 4 of the protocol, with programs in its tabs
- **WHEN** the app of the version 0.5.0, which speaks the versions 2 to 5, is opened
- **THEN** the holder of 0.5.0 takes over, the window shows the tabs, and each program runs on

### Requirement: The version 2 of the protocol is spoken beside the version 3

The holder and the app speak the version 2 of the protocol beside the version 3 and the later ones. Under the version 2 there is no `send text`, and every other message of the version 3 has the form that it has under the version 3.

#### Scenario: Both speak the version 3

- **GIVEN** a holder that speaks the version 3 and an older or a newer one, and an `idle` agent in one of its tabs
- **WHEN** an app that speaks the versions 2 and 3 attaches to it, and a process that speaks the versions 2 and 3 connects with `report` and sends a `send text` for the session of that agent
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

### Requirement: The version 4 of the protocol brings the message that names the relay

The holder and the app speak the versions 2, 3, 4 and 5 of the protocol. An app sends `relay` only to a holder whose first answer named the version 4 or a later one, and the spec `remote` says what the person reads beside another one. Every other message has under the versions 2 and 3 the form that it had before the version 4.

#### Scenario: Both speak the version 4

- **GIVEN** a running holder that speaks the versions 2, 3 and 4, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the first answer names the version 4, and the holder gets a `relay`

#### Scenario: Both speak a later version

- **WHEN** the app attaches to a holder of its own build, and a configuration of the person comes into force
- **THEN** the first answer names the version 5, and the holder gets a `relay`

#### Scenario: The holder is of the version before

- **GIVEN** a running holder that speaks the versions 2 and 3, or the version 2 alone, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the holder gets no `relay`, its connection to the second socket stays open, and the window shows the tabs

#### Scenario: The app is of the version before

- **GIVEN** a holder of the version 5 that was told `relay.example.org`
- **WHEN** an app that speaks the versions 2 and 3 is opened, and a tab is opened in it
- **THEN** the first answer names the version 3, the window shows the tab, and the holder goes on with `relay.example.org`

#### Scenario: Programs of the version before use each socket

- **GIVEN** a holder of the version 5, and an `idle` agent in one of its tabs
- **WHEN** a viewer that speaks the versions 2 and 3 attaches and sends one of each kind from the requests on the tabs to `colours`, a process that speaks these versions connects with `report` and sends a `session`, a `tell` and a `send text`, and an app that speaks them hands over an act on trust over the second socket, each in the form from before the version 4
- **THEN** the first answers to the viewer and to the process name the version 3, the holder carries out each request and the act, and each answer has the form from before the version 4
