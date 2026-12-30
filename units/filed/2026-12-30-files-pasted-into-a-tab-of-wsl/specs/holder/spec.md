# holder

## ADDED Requirements

### Requirement: A terminal in a distribution is told with the name of the distribution

A viewer that agreed on the version 6 of the protocol gets `terminal in a distribution` in place of `terminal` for a terminal that has a distribution of WSL, each time that a requirement of this spec has the holder send it a `terminal`. The spec `windows` says which terminal has one while its program runs. A terminal whose program does not run has none, and on macOS no terminal has one.

#### Scenario: The program of a distribution runs and ends

- **GIVEN** a holder on Windows that started again, with a tab whose command is `wsl.exe` with `-d` and `dev`, and a viewer that attached
- **WHEN** the viewer starts the agent of the tab and shows it in a room of another size, and the program sets a title, reports a status and ends
- **THEN** each message for that terminal with the state `running`, those with the size, the title and the status among them, is a `terminal in a distribution` with `dev`, and each with the state `not-started`, `starting` or `ended` is a `terminal`

#### Scenario: A viewer attaches while the program runs

- **GIVEN** a holder on Windows with a tab whose agent terminal has the distribution `dev`, and whose drawer has a shell
- **WHEN** a viewer attaches and sends nothing after its first message
- **THEN** it gets a `terminal in a distribution` with `dev` for the agent terminal, and a `terminal` for the drawer shell

#### Scenario: A terminal on macOS

- **WHEN** a viewer on macOS opens a tab whose command is a program with the name `wsl.exe`, and that program runs and ends
- **THEN** each message for that terminal is a `terminal`

### Requirement: The version 5 of the protocol is spoken beside the version 6

The holder and the app speak the versions 2, 3, 4, 5 and 6 of the protocol. Under the versions 2 to 5 there is no `terminal in a distribution`: a viewer that agreed on one of them gets a `terminal` for each terminal, and nothing that it gets names a distribution. Every other message, those of the second socket among them, has under the versions 5 and 6 the form that it had before the version 6.

#### Scenario: Both speak the version 6

- **WHEN** the app attaches to a holder of its own build
- **THEN** the first answer names the version 6

#### Scenario: A viewer of the version before is told of a terminal in a distribution

- **GIVEN** a holder on Windows with a tab whose agent terminal has the distribution `dev`
- **WHEN** a viewer that speaks the version 5 alone, the version 4 alone, the version 3 alone or the version 2 alone attaches, and the program sets a title and ends
- **THEN** the first answer names that version, and the viewer gets a `terminal` for that terminal with the state `running`, one with the title and one with the state `ended`, and no `terminal in a distribution`

#### Scenario: A viewer of the version before attaches

- **WHEN** a viewer that speaks the version 5 alone attaches, on this computer or through the carrier of the spec `remote`, opens a tab, types into it, and sends one of each other kind from the requests on the tabs to `colours` and an `open-quick-terminal`, in the form that the requirement "A viewer sends these messages" gives them
- **THEN** the first answer names the version 5, the tab is opened and its program gets what was typed, the holder carries out each of the others, and the viewer gets the terminal of the quick shell

#### Scenario: A program of the version before reports

- **GIVEN** an agent terminal, and a second one whose agent is `idle` and has a session
- **WHEN** a process that speaks the version 5 alone connects with `report` and sends a `session` and a `tell` with the secret of the first, a `send text` for the session of the second, and a `start report` with a secret that belongs to no start, in the form that the requirement "A viewer sends these messages" gives them
- **THEN** the first answer names the version 5, the first three get `accepted`, and the fourth gets `terminal-unknown`

#### Scenario: The holder tells a viewer of the version before

- **GIVEN** a viewer that speaks the version 5 alone, attached, and shows a tab that it opened with a drawer
- **WHEN** the program of the tab prints a line, sets a title, reports a status, rings and asks to copy a text, the viewer reads the history, sends input to a terminal whose program ended and a room of 0 columns, the records cannot be written, and a new version takes over
- **THEN** the viewer gets `tabs`, `terminal`, `bell`, `clipboard`, `screen`, `history`, `answer`, `input refused`, `size refused`, `records` and `closing`, each in the form in which a viewer under the version 6 gets it

#### Scenario: The app attaches to a holder of the version before

- **GIVEN** a running holder that speaks the versions 2 to 5, in other cases the versions 2 to 4, the versions 2 and 3, or the version 2 alone, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened, and the person opens a tab
- **THEN** the first answer names the highest version of that holder, and the window shows the tab

#### Scenario: The other messages keep their bytes

- **WHEN** the tests of the protocol write each message of a viewer, of the holder and of the second socket other than `terminal in a distribution`, and read it back
- **THEN** each has the bytes that those tests held for it before the version 6

## MODIFIED Requirements

### Requirement: The holder sends these messages

The holder sends these messages:

| Message | Carries |
| --- | --- |
| first answer | The version that was agreed, the version of the holder and the number of this holder |
| tabs | The whole list of the tabs in their order, and for each its number, its name, its place text, its folder, its agent terminal, its drawer shell or none, whether its drawer is open, and whether the last report of its agent was seen, as the spec `tabs` says |
| terminal | A terminal, its state, its size once a program was started in it, its title, and every status record that its engine holds, in the order in which they were reported last |
| terminal in a distribution | What `terminal` carries, and the name of the distribution of WSL in which the program of the terminal runs |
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

#### Scenario: A program in a distribution does what a viewer is told

- **GIVEN** a viewer on Windows that shows a terminal of 80 columns and 24 rows, whose program runs in the distribution `dev`
- **WHEN** the program sets a title and reports `working`
- **THEN** the last `terminal in a distribution` for that terminal names the state `running`, 80 columns and 24 rows, the title, a status record with `working`, and `dev`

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

### Requirement: A new version of the protocol comes with a newer version of the programs

The repository holds a list that names, for each version of the protocol from 2 on, the version of the programs from which on each build speaks it. A check that runs with the tests of the repository fails, and names the two versions, when the highest version of the protocol that the programs speak is not the last entry of the list, when the list leaves out a version of the protocol, when the version of the programs is older than the one of the last entry, and when an entry does not name a newer version of the programs than the entry before it. So an app that speaks a newer version of the protocol is always newer than each holder that does not speak it, and brings its own holder as the requirement `The app brings the newer holder` says.

#### Scenario: The versions as committed

- **WHEN** the check reads the repository
- **THEN** it passes: the programs have the version 0.6.0 and speak the version 6 of the protocol as their highest, whose entry names 0.6.0, the entry of the version 5 names 0.5.0, that of the version 4 names 0.4.0, that of the version 3 names 0.3.0, and that of the version 2 names 0.2.0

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

- **GIVEN** on macOS a running holder of the version 0.5.0 that speaks the versions 2 to 5 of the protocol, with programs in its tabs
- **WHEN** the app of the version 0.6.0, which speaks the versions 2 to 6, is opened
- **THEN** the holder of 0.6.0 takes over, the window shows the tabs, and each program runs on

### Requirement: The version 4 of the protocol brings the message that names the relay

The holder and the app speak the versions 2, 3, 4, 5 and 6 of the protocol. An app sends `relay` only to a holder whose first answer named the version 4 or a later one, and the spec `remote` says what the person reads beside another one. Every other message has under the versions 2 and 3 the form that it had before the version 4.

#### Scenario: Both speak the version 4

- **GIVEN** a running holder that speaks the versions 2, 3 and 4, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the first answer names the version 4, and the holder gets a `relay`

#### Scenario: Both speak a later version

- **WHEN** the app attaches to a holder of its own build, and a configuration of the person comes into force
- **THEN** the first answer names the version 6, and the holder gets a `relay`

#### Scenario: The holder is of the version before

- **GIVEN** a running holder that speaks the versions 2 and 3, or the version 2 alone, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the holder gets no `relay`, its connection to the second socket stays open, and the window shows the tabs

#### Scenario: The app is of the version before

- **GIVEN** a holder of the version 6 that was told `relay.example.org`
- **WHEN** an app that speaks the versions 2 and 3 is opened, and a tab is opened in it
- **THEN** the first answer names the version 3, the window shows the tab, and the holder goes on with `relay.example.org`

#### Scenario: Programs of the version before use each socket

- **GIVEN** a holder of the version 6, and an `idle` agent in one of its tabs
- **WHEN** a viewer that speaks the versions 2 and 3 attaches and sends one of each kind from the requests on the tabs to `colours`, a process that speaks these versions connects with `report` and sends a `session`, a `tell` and a `send text`, and an app that speaks them hands over an act on trust over the second socket, each in the form from before the version 4
- **THEN** the first answers to the viewer and to the process name the version 3, the holder carries out each request and the act, and each answer has the form from before the version 4

### Requirement: The version 4 of the protocol is spoken beside the version 5

The holder and the app speak the versions 2, 3, 4, 5 and 6 of the protocol. Under the versions 2, 3 and 4 there is no `open-quick-terminal`, and the app sends none to a holder with which it agreed on one of them. Every other message, those of the second socket among them, has under the versions 4 and 5 the form that it had before the version 5.

#### Scenario: Both speak the version 5

- **GIVEN** a running holder that speaks the versions 2 to 5, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened, and the person presses the key of the quick terminal
- **THEN** the first answer names the version 5, and the holder gets an `open-quick-terminal`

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
