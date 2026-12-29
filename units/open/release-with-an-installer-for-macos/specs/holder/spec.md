## MODIFIED Requirements

### Requirement: A new version of the protocol comes with a newer version of the programs

The repository holds a list that names, for each version of the protocol from 2 on, the version of the programs from which on each build speaks it. A check that runs with the tests of the repository fails, and names the two versions, when the highest version of the protocol that the programs speak is not the last entry of the list, when the list leaves out a version of the protocol, when the version of the programs is older than the one of the last entry, and when an entry does not name a newer version of the programs than the entry before it. So an app that speaks a newer version of the protocol is always newer than each holder that does not speak it, and brings its own holder as the requirement `The app brings the newer holder` says.

#### Scenario: The versions as committed

- **WHEN** the check reads the repository
- **THEN** it passes: the programs have the version 0.4.1 and speak the version 4 of the protocol as their highest, whose entry names 0.4.0, the entry of the version 3 names 0.3.0, and that of the version 2 names 0.2.0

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
