# holder

## MODIFIED Requirements

### Requirement: A want of descriptors refuses one thing and ends nothing

When no descriptor is left, a start fails with `no-terminal`, each connection that comes waits, whatever it is for and however long, and the holder takes the next one when one descriptor is free again. The holder closes no connection for want of a descriptor, neither one that waits nor one that it has taken. The 10 seconds that a connection has for its first message begin when the holder takes it.

#### Scenario: A terminal is started without a descriptor left

- **GIVEN** a holder with running terminals and no descriptor left
- **WHEN** an attached viewer starts a terminal
- **THEN** it gets `no-terminal`, and the running terminals go on

#### Scenario: The limit cannot be raised

- **GIVEN** a holder that is started with a limit of 64 open files that it may not raise
- **WHEN** 80 viewers connect, so that no descriptor is left and some of them wait, and one second later 40 that were attached leave
- **THEN** the holder did not end, used less than 5 percent of one processor in that second, attaches each viewer that waited and the next one, and serves the attached ones that stayed

#### Scenario: One descriptor comes free at a time

- **GIVEN** a holder that is started with a limit of 64 open files that it may not raise, with so many attached viewers that no descriptor is left
- **WHEN** one more viewer connects and one attached viewer leaves 11 seconds later, then a connection to report comes and one attached viewer leaves, and then a connection to the socket for acts comes and one attached viewer leaves
- **THEN** each of the three connections is open and gets nothing until that viewer leaves, and is served after it
