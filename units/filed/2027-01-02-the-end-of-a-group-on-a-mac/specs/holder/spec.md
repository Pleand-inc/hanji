## MODIFIED Requirements

### Requirement: A program that outlived a failed holder is ended by the next one

A program whose holder failed loses its terminal and gets a hang-up from the system. When it still runs as the next holder starts, that holder ends it and the rest of its process group with SIGKILL before it takes a viewer, so that the agent of a tab does not run twice. They have ended when the system lists no process with the number of the program and none of that group any more. A group whose processes the system still lists and that takes no signal, as macOS answers while they are ending, has not ended. The holder knows the program by its process number and the time of its start, which the holder before wrote with its records before it answered the start, and ends no program outside that group. When the program has ended and others of its group run on, the holder cannot tell that group from a later one with the same number, and ends none of them. A program whose time of start the system did not tell within 1 second is not in the records, and is not ended. A program that is started while the records cannot be saved is not in them until a write succeeds, so that the next holder does not know it before that, and does not end it. The quick shell is not in the records either, and is not ended. The holder waits 2 seconds at most, once for all of them, for programs and groups that SIGKILL does not end at once, such as those with a process that waits for a file system that does not answer, and then takes viewers. Until a program has ended, a `start` for its terminal gets `already-running`. What is left of its group holds no `start` back.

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

#### Scenario: The end of a process of the group is never taken

- **GIVEN** five tabs whose agents ignore SIGHUP, and in the process group of each agent a process whose parent is in another group and never takes its end
- **WHEN** the holder is ended with SIGKILL, and a viewer attaches to the next one and sends `start` for the agent terminal of each tab
- **THEN** the next holder took the viewer 2 seconds after it began to end the agents, and not 2 seconds for each, and each `start` gets `accepted`

#### Scenario: A process of the group is ending

- **GIVEN** a process that leads a group of its own, was ended with SIGKILL, and is still listed by the system because its parent has not taken its end
- **WHEN** the holder asks whether that group has ended, and asks again after the parent took the end
- **THEN** it has not ended the first time, and has ended the second time
