## MODIFIED Requirements

### Requirement: A program gets nothing of the holder but its terminal

A program starts with three open descriptors, each of them its terminal, with no signal ignored or blocked, and with the limit of open files that the system gave to the holder. It has those three descriptors alone also when the holder was started with other open descriptors.

#### Scenario: A program looks at what it has

- **GIVEN** a holder with 20 terminals and 3 viewers
- **WHEN** another terminal is started with a program that lists its open descriptors, its ignored and blocked signals and its limit of open files
- **THEN** it lists the descriptors 0, 1 and 2 only, each of them its own terminal, no ignored and no blocked signal, and the limit with which the holder was started

#### Scenario: A holder that was started with other descriptors

- **GIVEN** a holder that was started with the descriptors 7 and 8 open
- **WHEN** a terminal is started with a program
- **THEN** the program has the descriptors 0, 1 and 2 only, each of them its own terminal
