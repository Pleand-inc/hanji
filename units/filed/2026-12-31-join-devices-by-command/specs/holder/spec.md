## MODIFIED Requirements

### Requirement: A new version of the protocol comes with a newer version of the programs

The repository holds a list that names, for each version of the protocol from 2 on, the version of the programs from which on each build speaks it. A check that runs with the tests of the repository fails, and names the two versions, when the highest version of the protocol that the programs speak is not the last entry of the list, when the list leaves out a version of the protocol, when the version of the programs is older than the one of the last entry, and when an entry does not name a newer version of the programs than the entry before it. So an app that speaks a newer version of the protocol is always newer than each holder that does not speak it, and brings its own holder as the requirement `The app brings the newer holder` says.

#### Scenario: The versions as committed

- **WHEN** the check reads the repository
- **THEN** it passes: the programs have the version 0.7.0 and speak the version 7 of the protocol as their highest, whose entry names 0.7.0, the entry of the version 6 names 0.6.0, that of the version 5 names 0.5.0, that of the version 4 names 0.4.0, that of the version 3 names 0.3.0, and that of the version 2 names 0.2.0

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
- **WHEN** the app of the version 0.7.0, which speaks the versions 2 to 7, is opened
- **THEN** the holder of 0.7.0 takes over, the window shows the tabs, and each program runs on

### Requirement: The version 4 of the protocol brings the message that names the relay

The holder and the app speak each version of the protocol from 2 to 7. An app sends `relay` only to a holder whose first answer named the version 4 or a later one, and the spec `remote` says what the person reads beside another one. Every other message has under the versions 2 and 3 the form that it had before the version 4.

#### Scenario: Both speak the version 4

- **GIVEN** a running holder that speaks the versions 2, 3 and 4, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the first answer names the version 4, and the holder gets a `relay`

#### Scenario: Both speak a later version

- **WHEN** the app attaches to a holder of its own build, and a configuration of the person comes into force
- **THEN** the first answer names the version 7, and the holder gets a `relay`

#### Scenario: The holder is of the version before

- **GIVEN** a running holder that speaks the versions 2 and 3, or the version 2 alone, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the holder gets no `relay`, its connection to the second socket stays open, and the window shows the tabs

#### Scenario: The app is of the version before

- **GIVEN** a holder of the version 7 that was told `relay.example.org`
- **WHEN** an app that speaks the versions 2 and 3 is opened, and a tab is opened in it
- **THEN** the first answer names the version 3, the window shows the tab, and the holder goes on with `relay.example.org`

#### Scenario: Programs of the version before use each socket

- **GIVEN** a holder of the version 7, and an `idle` agent in one of its tabs
- **WHEN** a viewer that speaks the versions 2 and 3 attaches and sends one of each kind from the requests on the tabs to `colours`, a process that speaks these versions connects with `report` and sends a `session`, a `tell` and a `send text`, and an app that speaks them hands over an act on trust over the second socket, each in the form from before the version 4
- **THEN** the first answers to the viewer and to the process name the version 3, the holder carries out each request and the act, and each answer has the form from before the version 4

### Requirement: The version 4 of the protocol is spoken beside the version 5

The holder and the app speak each version of the protocol from 2 to 7. Under the versions 2, 3 and 4 there is no `open-quick-terminal`, and the app sends none to a holder with which it agreed on one of them. Every other message, those of the second socket among them, has under the versions 4 and 5 the form that it had before the version 5.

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

### Requirement: The version 5 of the protocol is spoken beside the version 6

The holder and the app speak each version of the protocol from 2 to 7. Under the versions 2 to 5 there is no `terminal in a distribution`: a viewer that agreed on one of them gets a `terminal` for each terminal, and nothing that it gets names a distribution. Every other message, those of the second socket among them, has under the versions 5 and 6 the form that it had before the version 6.

#### Scenario: Both speak the version 6

- **GIVEN** a running holder that speaks the versions 2 to 6, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened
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

## ADDED Requirements

### Requirement: The version 6 of the protocol is spoken beside the version 7

The version 7 brings the act that joins a personal group and turns 다른 기기에서 열기 on at once. The app hands it to no holder with which it agreed on a version before 7. Every message has under the versions 6 and 7 the form that it had before the version 7.

#### Scenario: Both speak the version 7

- **WHEN** the app attaches to a holder of its own build
- **THEN** the first answer names the version 7

#### Scenario: The holder speaks the versions before

- **GIVEN** a running holder that speaks the versions 2 to 6, and a new version that lies ready and fails in its trial
- **WHEN** `hanji device join` runs with the code of a personal group
- **THEN** the holder gets no act that joins and opens, and the command prints the text for a holder of a version before

#### Scenario: A viewer of the version before attaches

- **WHEN** a viewer that speaks the version 6 alone attaches, on this computer or through the carrier of the spec `remote`, opens a tab and types into it
- **THEN** the first answer names the version 6, the tab is opened, and its program gets what was typed

#### Scenario: The messages keep their bytes

- **WHEN** the tests of the protocol write each message of a viewer, of the holder and of the second socket, and read it back
- **THEN** each has the bytes that those tests held for it before the version 7
