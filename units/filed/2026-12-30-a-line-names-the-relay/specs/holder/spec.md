# holder

## ADDED Requirements

### Requirement: The app tells the holder which relay the last configuration of the person names

The app sends the holder of its own computer the message `relay` over the second socket. It holds the relay that the option `:relay` names in the last configuration of the person that came into force since the app was started, or that there is none. The app sends it each time such a configuration comes into force and each time it reaches that socket after that. Before a first one came into force it sends none, and the default configuration makes it send none.

#### Scenario: The app is opened

- **GIVEN** a configuration that names `relay.example.org`
- **WHEN** the app is opened
- **THEN** the holder gets a `relay` with `relay.example.org`, and none that says that there is no relay comes before it

#### Scenario: The configuration changes while the app runs

- **WHEN** a configuration of the person comes into force that names `other.example.org`, and later one that names none
- **THEN** the holder gets a `relay` with `other.example.org`, and later one that says that there is none

#### Scenario: A configuration with the same relay comes into force

- **GIVEN** an app that told the holder `relay.example.org`, and a second app of the same user that told it `other.example.org` after that
- **WHEN** a configuration of the person comes into force in the first app that has another size of the letters and still names `relay.example.org`
- **THEN** the holder gets a `relay` with `relay.example.org` once more

#### Scenario: The default configuration comes into force

- **GIVEN** an app that told the holder `relay.example.org`
- **WHEN** the person chooses 기본 설정 사용 in the menu
- **THEN** the holder gets no `relay`

#### Scenario: The app is opened with the default configuration

- **WHEN** the app is opened with `--default-configuration`, in another case with files that do not work and without a copy that works, and in a third one without a file of the configuration
- **THEN** the holder gets no `relay`

#### Scenario: The holder is reached again

- **GIVEN** an app that lost its connection to the holder of its own computer, a configuration of the person that came into force since and names `other.example.org`, and the default configuration that the person chose after that
- **WHEN** the app reaches the second socket again
- **THEN** the holder gets a `relay` with `other.example.org`

### Requirement: The message that names the relay is no act on trust

A `relay` is not signed, takes no number and asks the person nothing, and it lets no device in. The holder takes it over the second socket alone.

#### Scenario: The relay changes on a computer with a group

- **GIVEN** a computer in a personal group with one device on the list
- **WHEN** the app sends the holder a `relay` with `other.example.org`
- **THEN** the holder uses that relay, although the app asked it for no number and the `relay` carries neither a number nor a signature
- **AND** the system asks nothing, and the members of the group and the list are as they were

#### Scenario: A viewer sends it

- **WHEN** a viewer of this computer, or one on another device, sends the bytes of a `relay` as a message of the viewer protocol
- **THEN** it gets `closing` with `message-malformed`, and the holder goes on with the relay that it had

### Requirement: The holder uses the relay that it was told last

The holder uses the relay of the last `relay` that it got, whichever app sent it, and none before it ever got one.

#### Scenario: A holder was never told

- **WHEN** a holder starts in a folder without a relay, and no app is opened
- **THEN** it opens no connection to a relay, and the terminals work as before

#### Scenario: Two apps name two relays

- **GIVEN** two apps of one user with two configurations, of which the first told the holder `relay.example.org`
- **WHEN** the second one tells it `other.example.org`
- **THEN** the holder uses `other.example.org`

#### Scenario: The file changes while no app runs

- **GIVEN** a holder that was told `relay.example.org`, and no app that runs
- **WHEN** the person saves the file of lines with `set relay other.example.org`, and opens the app an hour later
- **THEN** the holder uses `relay.example.org` for that hour, and `other.example.org` once the app was opened

### Requirement: The next holder has the relay without an app

The holder writes the relay that it was told into a file in its folder, and that there is none too. The next holder reads that file, and so has the relay before an app tells it: after a login, after an end of the holder and after a handover, which carries no relay itself. When the write fails, the running holder uses the new relay all the same, and the next holder has the one that was written last until an app tells it again.

A file that is damaged, has a form that the holder does not know, or cannot be read keeps no holder from its work: the holder starts, takes viewers and runs the terminals, and has no relay until an app tells it one. It keeps that file aside as the requirement "Records that cannot be read are kept aside" says of the records of the tabs, but tells no viewer `records` for it, because that message speaks of the tabs.

#### Scenario: No app is opened after a login

- **GIVEN** a computer that is open to other devices, whose holder was told `relay.example.org`
- **WHEN** the computer starts again, its person logs in, and no app is opened
- **THEN** the holder is connected to `relay.example.org`

#### Scenario: The holder was told that there is none

- **GIVEN** a computer that is open to other devices, whose holder was told `relay.example.org` and later that there is no relay
- **WHEN** the holder ends and the next one starts without an app
- **THEN** that holder opens no connection to a relay

#### Scenario: A new version takes over

- **GIVEN** a holder that was told `relay.example.org`
- **WHEN** a new version takes over, and the app sends no `relay` after that
- **THEN** the new version uses `relay.example.org`

#### Scenario: The disk takes no write

- **GIVEN** a holder that was told `relay.example.org`, and a disk that takes no write since
- **WHEN** it is told `other.example.org`, and after that is ended with SIGKILL, or in another case a new version takes over
- **THEN** it used `other.example.org` until then, and the next holder uses `relay.example.org` each time until an app tells it again

#### Scenario: The file of the relay cannot be read

- **GIVEN** a computer that is open to other devices, and a file of the relay that is cut in the middle, in another case has the form of a later version, and in a third one may not be read by the holder
- **WHEN** a holder starts, a viewer attaches and opens a tab, and an app tells the holder `relay.example.org` after that
- **THEN** the tab works, and the holder begins no connection to a relay before it was told one and is connected to `relay.example.org` after that
- **AND** the file from before has the same bytes under another name, and the viewer gets no `records`

### Requirement: The holder refuses a relay that the configuration would refuse

The holder checks the name in a `relay` as the spec `lisp` checks the option `:relay`. A `relay` whose name does not hold is a faulty message: it closes its connection, and the holder goes on with the relay that it had.

#### Scenario: Another program sends a name with a path

- **GIVEN** a holder that was told `relay.example.org`
- **WHEN** a program of the same user sends a `relay` with `other.example.org/group` over the second socket
- **THEN** that connection is closed, and the holder is still connected to `relay.example.org`

### Requirement: The version 4 of the protocol brings the message that names the relay

The holder and the app speak the versions 2, 3 and 4 of the protocol. An app sends `relay` only to a holder whose first answer named the version 4, and the spec `remote` says what the person reads beside another one. Every other message has under the versions 2 and 3 the form that it had before the version 4.

#### Scenario: Both speak the version 4

- **WHEN** the app attaches to a holder of its own build, and a configuration of the person comes into force
- **THEN** the first answer names the version 4, and the holder gets a `relay`

#### Scenario: The holder is of the version before

- **GIVEN** a running holder that speaks the versions 2 and 3, and a new version that lies ready and fails in its trial
- **WHEN** the app is opened with a configuration that names `relay.example.org`
- **THEN** the holder gets no `relay`, its connection to the second socket stays open, and the window shows the tabs

#### Scenario: The app is of the version before

- **GIVEN** a holder of the version 4 that was told `relay.example.org`
- **WHEN** an app that speaks the versions 2 and 3 is opened, and a tab is opened in it
- **THEN** the first answer names the version 3, the window shows the tab, and the holder goes on with `relay.example.org`

#### Scenario: Programs of the version before use each socket

- **GIVEN** a holder of the version 4, and an `idle` agent in one of its tabs
- **WHEN** a viewer that speaks the versions 2 and 3 attaches and sends one of each kind from the requests on the tabs to `colours`, a process that speaks these versions connects with `report` and sends a `session`, a `tell` and a `send text`, and an app that speaks them hands over an act on trust over the second socket, each in the form from before the version 4
- **THEN** the first answers to the viewer and to the process name the version 3, the holder carries out each request and the act, and each answer has the form from before the version 4

## MODIFIED Requirements

### Requirement: A new version of the protocol comes with a newer version of the programs

The repository holds a list that names, for each version of the protocol from 2 on, the version of the programs from which on each build speaks it. A check that runs with the tests of the repository fails, and names the two versions, when the highest version of the protocol that the programs speak is not the last entry of the list, when the list leaves out a version of the protocol, when the version of the programs is older than the one of the last entry, and when an entry does not name a newer version of the programs than the entry before it. So an app that speaks a newer version of the protocol is always newer than each holder that does not speak it, and brings its own holder as the requirement `The app brings the newer holder` says.

#### Scenario: The versions as committed

- **WHEN** the check reads the repository
- **THEN** it passes: the programs have the version 0.4.0 and speak the version 4 of the protocol as their highest, whose entry names 0.4.0, the entry of the version 3 names 0.3.0, and that of the version 2 names 0.2.0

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

- **GIVEN** a running holder of the version 0.3.0 that speaks the versions 2 and 3 of the protocol, with programs in its tabs
- **WHEN** the app of the version 0.4.0, which speaks the versions 2, 3 and 4, is opened
- **THEN** the holder of 0.4.0 takes over, the window shows the tabs, and each program runs on

### Requirement: The version 2 of the protocol is spoken beside the version 3

The holder and the app speak the version 2 of the protocol beside the version 3 and the later one. Under the version 2 there is no `send text`, and every other message of the version 3 has the form that it has under the version 3.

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
