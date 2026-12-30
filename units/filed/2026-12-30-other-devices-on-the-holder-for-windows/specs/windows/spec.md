## ADDED Requirements

### Requirement: The holder on Windows does its part for other devices

A holder on Windows that is given the program of the keys of the computer and the name of a relay does what the spec `remote` says of the holder: of whom it trusts, of the acts on trust that it takes, of its connection to the relay, of the channels, and of the log of access. What that spec says of a new version that takes the devices along does not hold on Windows, where a holder hands nothing to a newer one. Where that spec has the holder ask a Secure Enclave, the holder on Windows asks the program that it was given, and serves every viewer while it waits for the answer. An answer that needs no person counts as failed after 10 seconds.

#### Scenario: Another device works in a terminal

- **GIVEN** a holder on Windows with keys and a relay, whose computer is open to other devices, and a device that its person approved
- **WHEN** that device opens a channel, opens a tab, and types a line in it
- **THEN** the program of the tab runs on the computer with Windows, and the device and the window of the computer both show what it answered

#### Scenario: The person changes whom the computer trusts

- **GIVEN** the same holder
- **WHEN** the person founds a group, approves a device, and takes a device off the list, each with an act that the program of the keys signed
- **THEN** the holder takes each act once, tells the app what holds then, and writes a line for each into the log of access
- **AND** it refuses the same act with the signature of another key

#### Scenario: A device that nobody approved

- **GIVEN** the same holder
- **WHEN** a device that its person did not approve asks for a channel
- **THEN** no channel opens, and the log of access holds a line about it with the identity of the device and the reason

#### Scenario: The device is removed

- **GIVEN** an open channel of an approved device
- **WHEN** the person removes that device
- **THEN** its channel ends within 1 second, and it opens no other one

#### Scenario: The connection to the relay is cut

- **GIVEN** a device that shows a terminal over a channel
- **WHEN** the connection between the holder and the relay is cut, the program of the terminal prints 10,000 lines, and the device comes back
- **THEN** the program ran on, and the device shows the screen that the window of the computer shows, with the same lines above it

#### Scenario: The network of the computer changes

- **GIVEN** a holder that made its last attempt to reach the relay more than 10 seconds ago and waits for the next one
- **WHEN** Windows tells that the network of the computer changed
- **THEN** the attempt starts at once

#### Scenario: A device on a slow line

- **GIVEN** a device that acknowledges 10 KiB a second and shows a terminal that prints 50 MiB
- **WHEN** the window of the computer shows the same terminal
- **THEN** the terminal and the window go on at their speed, and the device shows the present screen within 30 seconds after the output ended

#### Scenario: The program of the keys does not answer

- **WHEN** the holder asks the program of the keys for a signature that needs no person, and the program goes on without an answer
- **THEN** the terminals and the viewers go on meanwhile, and after 10 seconds the holder ends the program and counts the request as failed

#### Scenario: A second holder is started beside an open channel

- **GIVEN** a device that shows a terminal over a channel
- **WHEN** another holder is started for the same folder
- **THEN** it ends with 1 and says that a holder runs, and the device goes on typing into the terminal over the same channel

### Requirement: The holder that a person starts on Windows has no keys and no relay

`hanji-holder.exe` is given no program of the keys and no name of a relay. It makes no keys when it is asked to, says so, and serves its window all the same.

#### Scenario: The computer is asked to set up its keys

- **WHEN** `hanji-holder.exe` runs, and a program of the user asks it over the pipe for acts on trust to make the keys of the computer
- **THEN** it answers that they were not made, its folder holds no keys, and its terminals go on

### Requirement: Acts on trust come over a pipe of their own on Windows

Each holder on Windows listens on a second named pipe for the acts on trust, and takes them from there alone. The name of that pipe is made anew at each start and written to the file `trust.pipe` of the folder of the holder. The pipe lets in whom the pipe of the viewers lets in, and nobody else.

#### Scenario: Who may connect to the pipe for acts

- **WHEN** the rights of the second pipe of a running holder are read, and a client opens it by the name of the computer, as `\\<computer>\pipe\<name>`
- **THEN** the rights name the user of the holder and the system with every right, and name nobody else, and the client is refused

#### Scenario: An act over the pipe for acts

- **GIVEN** a holder with keys
- **WHEN** a program of the user opens the pipe that `trust.pipe` names, and sends a signed act
- **THEN** the holder takes the act and answers over that pipe

#### Scenario: An act over the pipe of the viewers

- **WHEN** a viewer sends the bytes of an act on trust over the pipe of the viewers, or a viewer from another device sends them over its channel
- **THEN** it gets `closing` with `message-malformed`, and what the holder trusts is as it was

#### Scenario: The name of the pipe for acts

- **WHEN** a holder is started for a folder, ended, and started again
- **THEN** `trust.pipe` holds another name than before, and neither name is that of the pipe of the viewers

### Requirement: The holder asks Windows to stay awake while another device is attached

While at least one viewer from another device is attached, and at no other time but the one that the next requirement names, the holder asks Windows not to go to sleep for want of use, on the battery of the computer too. The screen may go off. When the last such viewer is gone, or the holder ends in whatever way, it asks no longer. When Windows refuses the request, the holder logs `not-kept-awake` once, serves the viewer all the same, and asks again. A computer with Modern Standby that runs on its battery may sleep all the same: Windows ends such a request 5 minutes after the time at which the computer would have gone to sleep.

#### Scenario: Devices on a computer on its battery

- **GIVEN** a computer with Windows on its battery
- **WHEN** two viewers from other devices attach, and leave one after the other
- **THEN** the holder asks Windows to stay awake until the second one left, and asks it no longer within 1 second after that

#### Scenario: Only this computer is attached

- **GIVEN** 다른 기기에서 열기 is off
- **WHEN** the window of the computer is attached, and `powercfg /requests` is read
- **THEN** it does not name the holder

#### Scenario: The screen of the computer

- **WHEN** a viewer from another device is attached, and `powercfg /requests` is read
- **THEN** it names the holder among what keeps the system awake, and not among what keeps the display on

#### Scenario: Windows refuses

- **WHEN** Windows refuses the request twice and then takes it
- **THEN** the log of the holder holds `not-kept-awake` once, and the computer is kept awake from then on

### Requirement: The holder asks Windows on a power adapter to stay awake while the computer is open to other devices

While 다른 기기에서 열기 is on and the computer runs on its power adapter, the holder asks Windows not to go to sleep for want of use, whether or not a device is attached. The screen may go off. A computer without a battery counts as one on its adapter. On the battery Windows sleeps as it is set when no device is attached. The holder follows a change from the one to the other within 10 seconds. When 다른 기기에서 열기 is turned off, or the holder ends in whatever way, it asks no longer. A refusal of Windows is treated as while a device is attached.

#### Scenario: The person opens the computer and closes it again

- **GIVEN** a computer with Windows on its power adapter
- **WHEN** the person turns 다른 기기에서 열기 on, a device attaches, and the person turns it off
- **THEN** `powercfg /requests` names the holder among what keeps the system awake, before the device attached too, and not among what keeps the display on
- **AND** it names the holder no longer 1 second after it was turned off

#### Scenario: The power adapter is pulled out

- **GIVEN** the same computer with 다른 기기에서 열기 on
- **WHEN** it runs on its battery for 10 seconds
- **THEN** the holder asks Windows to stay awake no longer, and asks it again within 10 seconds after the adapter is back

#### Scenario: The holder is killed

- **GIVEN** the same computer with 다른 기기에서 열기 on
- **WHEN** the process of the holder is ended from outside
- **THEN** `powercfg /requests` names it no longer
