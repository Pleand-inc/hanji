# holder

## Purpose

The holder is the process without a window that owns the terminals of one user on one computer: each pseudo-terminal, its program, its size, and one engine with its screen and its history. Viewers attach to it, show its terminals and leave, and the programs go on. This spec says how the holder lives and ends, how a program is started and ended, what the viewer protocol carries, over which socket acts on trust come in, what each limit does, how a new version of the holder takes over while the programs run, and what is left after the holder or the computer ended.

Which terminals form a tab, when the program of a tab is started and by which rules a change of the tabs is refused is in the spec `tabs`. What the bytes of a program do to a screen, what a status record is and how rows are numbered is in the spec `engine`. The way from another device, and what an act on trust is, is in the spec `remote`. A name in code type, such as `folder-missing`, is a result that the holder gives, and the text that a person reads for it is in the specs `tabs`, `window` and `remote`.

## Requirements

### Requirement: One holder runs for a user on a computer

A holder that starts while another holder of the same user runs ends with the status 0 and leaves the socket, the records and the terminals of the running one as they are. Of two that are started at the same moment, one runs on and the other ends so.

#### Scenario: A second holder is started

- **GIVEN** a holder with one terminal and one attached viewer
- **WHEN** a second holder of the same user is started
- **THEN** the second one ends with the status 0
- **AND** the viewer stays attached, and a new viewer reaches the first holder
- **AND** the program of the terminal runs on, and the files of the records have the bytes that they had before

#### Scenario: Two holders are started at the same moment

- **GIVEN** no holder runs
- **WHEN** two holders of the same user are started at the same moment, 100 times
- **THEN** each time one of them runs on and the other ends with the status 0, and a viewer reaches the one that runs on

### Requirement: The socket file of an ended holder stops nothing

A holder that starts while no other holder of the user runs takes the path of a socket file that an ended holder left.

#### Scenario: The holder before was killed and its socket file is left

- **GIVEN** the files of both sockets of a holder that was ended with SIGKILL
- **WHEN** a holder is started
- **THEN** it takes the paths of both files, a viewer attaches to it over the one, and it answers an act on trust over the other

### Requirement: The holder outlives the app

The holder is started by the system for the login session of the user, and not as a child of the app. The end of the app, in whatever way, ends neither the holder nor a program.

#### Scenario: The app ends

- **GIVEN** a holder that was started when the app was opened, and a terminal whose program prints a number each second
- **WHEN** the user quits the app, or the app is ended with SIGKILL, and the app is opened again after 60 seconds
- **THEN** the holder and the program have the same process numbers as before, and the screen shows the numbers that the program printed while no app was open

#### Scenario: The system has the holder as a job of its own

- **WHEN** the app is opened on a computer without a holder
- **THEN** `launchctl print gui/<number of the user>` lists the running holder with its process number, and the app is not its parent

### Requirement: The holder runs from the login on

After the app was opened once on a computer, the holder starts at each login of the user, before and without the app.

#### Scenario: The user logs in and does not open the app

- **GIVEN** a computer on which the app was opened once
- **WHEN** the computer is restarted, or the user logs out without a restart, and the user logs in
- **THEN** a viewer can attach to the holder within 30 seconds of the login, and no window of hanji is open

### Requirement: An app without a holder has one started

An app that finds no holder has the system start one, and attaches to it. When none has answered the first message of the app 5 seconds later, the app gets the result `holder-not-started`. A holder that runs and does not answer is left as it is, with the programs that it holds, and each try of the app ends with that result. Before the start the app asks the program at the place of the holder for its version. One that tells the version of the app or a later one stays. In the place of one that tells an older version, or none within these 5 seconds, the app puts its own.

#### Scenario: The app is opened for the first time

- **GIVEN** a computer on which no holder was ever started
- **WHEN** the app is opened
- **THEN** a holder runs that the system lists as a job of its own, and the app is attached to it within 5 seconds

#### Scenario: The holder ends as soon as it starts

- **GIVEN** no program at the place of the holder, and an app whose own holder, which the app puts there, ends at once
- **WHEN** the app is opened
- **THEN** the app gets `holder-not-started` 5 seconds later

#### Scenario: A holder takes the connection and does not answer

- **GIVEN** a holder that takes a connection and sends no answer to its first message
- **WHEN** the app is opened
- **THEN** the app gets `holder-not-started` 5 seconds later

#### Scenario: A holder with running agents does not answer

- **GIVEN** a holder with two running agents that takes a connection and sends no answer to its first message
- **WHEN** the app is opened, and the person tries again after the first try ended
- **THEN** the app gets `holder-not-started` 5 seconds after each try began, and the holder and the two agents run on with the same process numbers

#### Scenario: The program in place does not tell its version

- **GIVEN** no holder runs, and a program at the place of the holder that does not answer when it is asked for its version
- **WHEN** the app is opened, and the person tries again after the first try ended
- **THEN** the app gets `holder-not-started` 5 seconds after it was opened, its own holder is in that place, and the second try attaches to it

#### Scenario: The program in place is as new as the app or newer

- **GIVEN** no holder runs, and a program at the place of the holder that tells the version 1.1
- **WHEN** an app that carries 1.1, or one that carries 1.0, is opened
- **THEN** that program is still in its place, and the system is asked to start it

#### Scenario: The program in place is older than the app

- **GIVEN** no holder runs, and a program at the place of the holder that tells the version 1.0
- **WHEN** an app that carries 1.1 is opened
- **THEN** the holder of the version 1.1 is in that place, and the system is asked to start it

### Requirement: A holder that the user switched off stays off

When the user turned the holder off in the Login Items of the system and no holder runs, the app gets the result `holder-switched-off`. It does not turn the switch on and does not start a holder in another way. When a holder still runs with the switch off, the app attaches to it, and the switch stays off.

#### Scenario: The switch is off

- **GIVEN** the item of the holder is turned off in Login Items, and no holder runs
- **WHEN** the app is opened
- **THEN** the app gets `holder-switched-off`, no holder runs, and the item is still off

#### Scenario: A holder runs while the switch is off

- **GIVEN** the item of the holder is turned off in Login Items, and a holder runs with a tab whose agent printed `ready`
- **WHEN** the app is opened
- **THEN** the app is attached to that holder and shows `ready`, it gets no `holder-switched-off`, and the item is still off

### Requirement: A holder that failed is started again

A holder that ended with a status other than 0, or by a signal, is started again by the system without the app.

#### Scenario: The holder is killed

- **GIVEN** a running holder, and no app that is open
- **WHEN** the holder is ended with SIGKILL, or ends with the status 1
- **THEN** a viewer can attach to a new holder within 20 seconds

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

### Requirement: The holder ends its programs when the system ends it

On SIGTERM, which the system sends at a logout and at a shutdown, the holder writes its records, closes each terminal as the requirement on closing says, and ends with the status 0 within 8 seconds.

#### Scenario: The programs end at the hang-up

- **GIVEN** a holder with two terminals whose programs end at a hang-up
- **WHEN** the holder gets SIGTERM
- **THEN** both programs have ended, and the holder ends with 0

#### Scenario: A program ignores the hang-up

- **GIVEN** a terminal whose program ignores SIGHUP
- **WHEN** the holder gets SIGTERM
- **THEN** that program is ended with SIGKILL, and the holder has ended with 0 within 8 seconds of the signal

#### Scenario: A change was not written yet

- **WHEN** an agent sets a title that becomes the name of its tab, and the holder gets SIGTERM 100 ms later
- **THEN** the next holder has the tab with that name

### Requirement: An end that the system causes is told from one that the person causes

The holder keeps the time at which it was told to end and the time at which each program ended, so that the records hold for each tab the session that the spec `tabs` gives it for an agent that ended shortly before. The end of a program after the holder was told to end changes no record.

#### Scenario: An agent ends at the hang-up of the holder

- **GIVEN** a tab with the session `s1` whose agent ends with the status 0 at a hang-up
- **WHEN** the holder gets SIGTERM, and a holder is started again
- **THEN** the tab has the session `s1`

#### Scenario: The agent ended shortly before the signal

- **GIVEN** a tab with the session `s1`
- **WHEN** its agent ends with 0, and the holder gets SIGTERM 2 seconds later
- **THEN** the tab has the session `s1` in the next holder

#### Scenario: The agent ended long before the signal

- **GIVEN** a tab with the session `s1`
- **WHEN** its agent ends with 0, and the holder gets SIGTERM 10 seconds later
- **THEN** the tab has no session in the next holder

#### Scenario: Programs end in different ways after the signal

- **GIVEN** three tabs with a session each, whose agents end at a hang-up with 0, with 1 and by the signal itself, and a drawer shell in the first
- **WHEN** the holder gets SIGTERM, and a holder is started again
- **THEN** it has the three tabs with the order, the names, the folders, the commands and the sessions that they had before the signal

### Requirement: The Mac stays awake while another device is attached

While at least one viewer from another device is attached, the holder runs the program `/usr/bin/caffeinate -i` of the system, so that the Mac does not go to sleep for want of use, on its battery too. Its screen may sleep. When the last such viewer is gone, or the holder ends in whatever way, that program ends too. A viewer is gone also when its channel counts as cut by the spec `remote`. When the program cannot be run, the holder logs `caffeinate-not-started` and serves the viewer all the same. What a closed lid does is in the spec `remote`.

#### Scenario: Two devices attach

- **WHEN** a viewer from another device attaches, and then a second one
- **THEN** one `caffeinate -i` runs, and `pmset -g assertions` names it as what prevents the sleep of an idle system, and nothing of hanji as what keeps the screen on

#### Scenario: The last device leaves

- **GIVEN** two viewers from other devices and one of this computer
- **WHEN** the first of the two leaves, and then the second
- **THEN** `caffeinate -i` runs on after the first, and has ended within 1 second after the second

#### Scenario: The last device vanishes

- **GIVEN** one viewer from another device
- **WHEN** that device loses its power without closing its connection, and its channel counts as cut by the spec `remote`
- **THEN** the viewer is not attached any more, and `caffeinate -i` has ended within 1 second

#### Scenario: Only this computer is attached

- **WHEN** a viewer of this computer attaches and no other device is attached
- **THEN** the holder runs no `caffeinate -i`

#### Scenario: The holder is killed while a device is attached

- **GIVEN** a viewer from another device
- **WHEN** the holder is ended with SIGKILL
- **THEN** each `caffeinate` that it ran has ended within 1 second

#### Scenario: The program cannot be run

- **GIVEN** a holder that cannot run `caffeinate`
- **WHEN** a viewer from another device attaches
- **THEN** it is attached and served, and the log holds `caffeinate-not-started`

### Requirement: A Mac on its power adapter stays awake while it is open to other devices

While 다른 기기에서 열기 is on, which the spec `remote` describes, the holder runs the program `/usr/bin/caffeinate -s` of the system, whether or not a device is attached. The Mac then does not go to sleep for want of use while it runs on its power adapter. On its battery it sleeps as the system says when no device is attached, and is not reached then. The program ends when 다른 기기에서 열기 is turned off, and when the holder ends in whatever way. When it cannot be run, the holder logs `caffeinate-not-started` and goes on.

#### Scenario: Nobody uses the Mac on its power adapter

- **GIVEN** a Mac on its power adapter on which 다른 기기에서 열기 is on, and no device is attached
- **WHEN** nobody uses the Mac for longer than the time after which it goes to sleep
- **THEN** it is awake, and another device can attach

#### Scenario: Nobody uses the Mac on its battery

- **GIVEN** a Mac on its battery on which 다른 기기에서 열기 is on, and no device is attached
- **WHEN** nobody uses the Mac for longer than the time after which it goes to sleep
- **THEN** it sleeps

#### Scenario: The person turns it off

- **GIVEN** a Mac on which 다른 기기에서 열기 is on
- **WHEN** the person turns it off
- **THEN** the holder runs no `caffeinate` 1 second later

### Requirement: One wait does not hold up the others

The holder goes on serving each terminal and each viewer while a folder, a disk, a lookup of a user or a connection to another computer does not answer.

#### Scenario: Something that the holder asks does not answer

- **GIVEN** a terminal that prints a number each second and a viewer that shows it
- **WHEN** a second viewer asks for a terminal in a folder whose file system does not answer, a write of the records does not return, or the lookup of a user or a connection to another computer does not answer
- **THEN** the first viewer goes on getting each number, and a key that is typed in it still reaches the program
- **AND** the second viewer gets the screen of a terminal that it shows, and an answer to a request to read the history

### Requirement: A fault in one engine keeps its program

When the engine of a terminal fails in a way that it does not name as a result, the holder drops that engine, gives the terminal a new one with an empty screen, and has the program draw itself again. For that it tells the program a cell that is one pixel wider or narrower, so a program that compares the columns and the rows alone may draw nothing until its next output. The program goes on, and no other terminal is touched. The history, the title and the status records of the engine that failed are gone, and with them the output that the holder read together with the bytes at which it failed. Each viewer is told the title and the records that the terminal has now, and the log has an entry for the fault. When the new engine fails within 10 seconds too, the terminal gets a further one, and the program is not made to draw itself again. An engine that does not return from a call has not failed: the spec `engine` promises that each call returns, and the holder watches none.

#### Scenario: Each drawing of a program makes the engine fail

- **GIVEN** an engine built to fail at one chosen byte sequence, and a program that prints that sequence each time it draws itself
- **WHEN** the program draws itself
- **THEN** it gets one signal of a changed size and no second one, and runs on

#### Scenario: The new engine fails some seconds later

- **GIVEN** an engine built to fail at one chosen byte sequence, and a program that printed that sequence and got a signal of a changed size
- **WHEN** the program prints that sequence again 9 seconds after the first fault, prints `next` after it, and prints that sequence once more 11 seconds after the second fault
- **THEN** it gets no signal at the second fault, `next` is on its screen, and it gets one signal of a changed size at the third

#### Scenario: The engine of a working agent fails

- **GIVEN** an agent that set a title and reported `working`
- **WHEN** its engine fails
- **THEN** each viewer gets a `terminal` message without a title and without a record, and the log has an entry for the fault

#### Scenario: The program compares the columns and the rows alone

- **GIVEN** a terminal of 80 columns and 24 rows whose cells are 8 pixels wide and 16 high, and a program that draws itself only when its columns or its rows have changed
- **WHEN** its engine fails
- **THEN** the program finds 80 columns, 24 rows, a height of 384 pixels, and a width of 720 or of 560 pixels
- **AND** the screen is empty until the program prints `next`, and then shows `next`

#### Scenario: The engine of one of two terminals fails

- **GIVEN** two terminals, and an engine built to fail at one chosen byte sequence
- **WHEN** the program of the first terminal prints that sequence
- **THEN** the first program runs on with the same process number, and gets a signal of a changed size
- **AND** its screen and its history hold nothing from before the fault, and output that it prints afterwards is on its screen
- **AND** the screen and the history of the second terminal are as they were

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

### Requirement: The log is read by its user alone

Only the user of the holder may read the log, and root, to whom the system refuses no file.

#### Scenario: Another user opens the log

- **WHEN** a process of another user than root opens each file of the log
- **THEN** the system refuses it

### Requirement: The holder keeps a log of two files

When the file of the log reaches 1 MiB, it becomes the older file in place of the one before, and a new one is begun.

#### Scenario: The log is full

- **GIVEN** a log file of 1 MiB and an older one
- **WHEN** the next entry is written
- **THEN** two files are there, the older one holds what the full one held, and together they hold 2 MiB at most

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

### Requirement: A message that nobody reads does not end the holder

A log whose folder cannot be made or whose file cannot be opened, a write of the log that fails, and a standard output or standard error that is closed, end neither the holder nor a program. The holder drops the entry, counts it, and writes the count with the next entry that succeeds.

#### Scenario: The readers of the standard streams are gone

- **GIVEN** a holder whose standard output and standard error are pipes with closed reading ends
- **WHEN** a request fails and is logged
- **THEN** the holder and each program run on, and the entry is in the log file

#### Scenario: The log cannot be opened at the start

- **GIVEN** a log folder that is not there and cannot be made, or a log file that the holder may not open
- **WHEN** the holder starts
- **THEN** a viewer attaches and a terminal starts, and the first entry after the log can be opened says how many were dropped

#### Scenario: The disk of the log is full

- **GIVEN** a log folder that takes no more bytes
- **WHEN** three events happen and the folder takes bytes again before a fourth
- **THEN** the holder and each program ran through all of them, and the entry of the fourth says that three were dropped

### Requirement: The sockets are in a folder that only the user may enter

The holder has two sockets, one for viewers and one for acts on trust, in a folder that only its owner may enter. When others may enter a folder of the user, the holder takes that from them before it makes a socket. When the folder belongs to another user or is a symbolic link, the holder makes no socket, logs `folder-not-owned` and ends with a status other than 0.

#### Scenario: The folder can be entered by others

- **GIVEN** the folder of the sockets belongs to the user and has the mode 0755
- **WHEN** the holder starts
- **THEN** the folder has the mode 0700 before a socket is there

#### Scenario: The folder belongs to another user

- **GIVEN** the folder of the sockets belongs to another user, or is a symbolic link
- **WHEN** the holder starts
- **THEN** it makes no socket, logs `folder-not-owned` and ends with a status other than 0

### Requirement: Only the same user reaches the sockets

The holder reads the user of each process that connects to one of its sockets, and closes the connection of another user, root included, without sending a byte.

#### Scenario: Another user connects

- **GIVEN** the two sockets with modes that were opened so that another user can connect
- **WHEN** a process of that user, and one of root, connects to each and sends a first message to the one and an act on trust to the other
- **THEN** each connection is closed, neither process received a byte, and the holder carried out nothing

### Requirement: A path that is too long for a socket is named

When the path of a socket has more than 103 bytes, the holder logs `socket-path-too-long` with the length and ends with a status other than 0.

#### Scenario: The home folder has a long path

- **GIVEN** a home folder with which the longer of the two paths has 104 bytes
- **WHEN** the holder starts
- **THEN** it logs `socket-path-too-long` with 104, ends with a status other than 0, and makes no file at a shortened path

### Requirement: Acts on trust come over a socket of their own

The app hands the acts on trust of the spec `remote` to the holder over the second socket, and the holder takes them from there alone. The carrier of the spec `remote` leads to the viewer protocol, which has no message for an act. What the app is told over the second socket, such as which devices are attached, is in the requirement "The app learns of trust and of channels from the holder of its own computer" of the spec `remote`.

#### Scenario: The app hands over an act

- **WHEN** the app hands over an act whose check holds
- **THEN** it gets `accepted`, and the act is in force

#### Scenario: A viewer sends an act

- **WHEN** a viewer of this computer, or one from another device, sends the bytes of an act as a message of the viewer protocol
- **THEN** it gets `closing` with `message-malformed`, and what the holder trusts is as it was

#### Scenario: Another device begins with what the second socket takes

- **WHEN** another device sends the request for the number of an act, or an act, as the first bytes in its channel
- **THEN** it gets no number and no answer to the act, its connection is closed as one that does not name hanji, and what the holder trusts is as it was

### Requirement: An act that was accepted is on disk

The holder answers an act with `accepted` after its change is on disk, so that it holds also after a loss of power. When the change cannot be written, or the write has not returned after 1 second, an act that gives trust, such as letting a device in or turning 다른 기기에서 열기 on, gets `act-refused` with the reason `not saved` and is not in force, in this holder and in one that starts after this one was killed while the write was under way. When that write returns later, the disk holds what was in force before the act. An act that takes trust away is in force in the running holder at once all the same: it is answered `accepted` with `not-saved`, the channels that it ends are closed, and the holder tries the write again every 10 seconds, as for the records of the tabs. Until a write has succeeded, such an act holds in the running holder alone: when that holder ends before that, the next one has the trust from before the act.

#### Scenario: A device is let in while the disk is full

- **GIVEN** a disk that takes no write
- **WHEN** the app hands over a signed act that lets a device in
- **THEN** it gets `act-refused` with `not saved`, and a channel of that device is refused

#### Scenario: The holder is killed after it refused an act

- **GIVEN** a disk whose write does not return
- **WHEN** the app hands over a signed act that lets a device in, gets `act-refused` with `not saved`, and the holder is ended with SIGKILL before the write returns
- **THEN** the next holder does not let the device in

#### Scenario: The write of a refused act returns late

- **GIVEN** a disk whose write returns after 3 seconds
- **WHEN** the app hands over a signed act that lets a device in, gets `act-refused` with `not saved` after 1 second, and the holder is ended with SIGKILL 10 seconds after the act
- **THEN** the next holder does not let the device in

#### Scenario: 다른 기기에서 열기 is turned on while the disk does not take the change

- **GIVEN** a computer on which 다른 기기에서 열기 is off, and a disk that takes no write, or one on which a write does not return
- **WHEN** the app hands over a signed act that turns 다른 기기에서 열기 on
- **THEN** it gets `act-refused` with `not saved`, at once from the first disk and 1 second later from the second, and 다른 기기에서 열기 is still off

#### Scenario: A device is taken off the list while the disk is full

- **GIVEN** a disk that takes no write, and a device on the list with an open channel
- **WHEN** the app hands over a signed act that takes the device off the list
- **THEN** it gets `accepted` with `not-saved`, the channel is closed and a new one of that device is refused, and within 10 seconds after the disk takes writes the change is on disk

#### Scenario: 다른 기기에서 열기 is turned off while a write does not return

- **GIVEN** a computer on which 다른 기기에서 열기 is on, a device with an open channel, and a disk on which a write does not return
- **WHEN** the app hands over an act that turns 다른 기기에서 열기 off
- **THEN** it gets `accepted` with `not-saved` 1 second later, the channel is closed, and a new one of that device is refused

#### Scenario: The holder ends before a removal is on disk

- **GIVEN** a disk that takes no write, and a device whose removal from the list was answered with `accepted` and `not-saved`
- **WHEN** the holder is ended with SIGKILL before a write succeeded, and the next one starts
- **THEN** the next holder has the device on the list and lets it in

#### Scenario: The holder is killed after it accepted an act

- **GIVEN** a device that the holder lets in
- **WHEN** the app hands over the act that takes it off the list, and the holder is ended with SIGKILL, or the computer loses its power, as soon as `accepted` has come
- **THEN** the next holder does not let the device in

### Requirement: An act that fails its check changes nothing

The holder checks each act as the spec `remote` says, whichever program of the user handed it over. One that fails gets `act-refused` with the reason that the spec `remote` names. What the holder trusts, the channels, the terminals and the viewers stay as they were, and the connection takes the next act.

#### Scenario: Another program of the user hands over an act

- **GIVEN** a program of the same user, and an act that was not signed by the key that the spec `remote` asks for
- **WHEN** it hands the act over, and then one whose check holds
- **THEN** it gets `act-refused` with the reason for the first and `accepted` for the second, and the first changed nothing

### Requirement: The holder takes a signed act once

Before an act is signed, the app asks the holder over the second socket for a number, and the signature covers it, as the spec `remote` says. The holder takes a number once, with the first act that is signed for it, and for 60 seconds after it gave it. It refuses with `act-refused` a signed act whose number it did not give, gave more than 60 seconds ago or already took. A connection holds one number that was not taken: a second request on it puts the new number in the place of the first, which is then refused. A number is taken on the connection that asked for it alone, and ends with that connection. A number that was given before a handover is refused after it.

#### Scenario: The act comes over another connection

- **GIVEN** a number that was asked for on one connection
- **WHEN** the act that is signed for it is handed over on another connection, while the first one is open or after it was closed
- **THEN** it gets `act-refused`, and what the holder trusts is as it was

#### Scenario: A second number is asked on one connection

- **WHEN** the app asks for a number, asks for another on the same connection, and hands over an act that is signed for the first
- **THEN** it gets `act-refused`, and an act that is signed for the second is taken

#### Scenario: A handover comes between the number and the act

- **GIVEN** a number that the holder gave 5 seconds ago
- **WHEN** a new version takes over, and the app hands over an act that is signed for that number
- **THEN** it gets `act-refused`, and what the holder trusts is as it was

#### Scenario: An act is handed over again

- **GIVEN** a signed act that let a device in and was accepted, after which the person took the device off the list
- **WHEN** a program of the user hands over the same bytes again within 60 seconds
- **THEN** it gets `act-refused`, and the device is not let in

#### Scenario: The person confirms late

- **WHEN** the app hands over an act that is signed for a number that it got 61 seconds before
- **THEN** it gets `act-refused`, and what the holder trusts is as it was

#### Scenario: The number is not of this holder

- **WHEN** a program hands over an act that is signed for a number that no holder gave, and one for a number that the holder before the present one gave
- **THEN** it gets `act-refused` for each

### Requirement: A number for an act is given once

A number that a holder of this computer gave for an act is not given again, also not by a later holder.

#### Scenario: Many numbers are asked for

- **WHEN** 5,000 numbers are asked for, the holder ends, and 5,000 more are asked for from the next one
- **THEN** no two of the 10,000 are the same

### Requirement: A faulty act closes its connection

An act, and the request for its number, has the form and the largest size of a message of the viewer protocol. A faulty one closes its connection, and no part of it is carried out.

#### Scenario: An act is too long or cut off

- **WHEN** a program sends the length 4,294,967,295 to the socket for acts, another one an act whose body ends in the middle of a field, and a third one a request for a number that holds bytes after its last field
- **THEN** the three connections are closed, no number was given, and what the holder trusts is as it was
- **AND** the memory of the holder did not grow by the length that was named

### Requirement: The socket for acts takes eight connections

At most 8 connections to the socket for acts are open, and a further one is closed. They take no place of a viewer. One that says nothing stays open, since the app waits on it for what the spec `remote` has it told.

#### Scenario: The app hands over nothing for long

- **GIVEN** a connection of the app to the socket for acts on which nothing was sent for 10 minutes
- **WHEN** another device attaches
- **THEN** the app is told of it over that connection

#### Scenario: A ninth connection

- **GIVEN** 8 connections to the socket for acts, and 15 attached viewers
- **WHEN** another process connects to that socket, and a viewer to the other one
- **THEN** the ninth connection is closed, the 8 stay, and the viewer is attached

### Requirement: The first messages agree on a version

The first message of a viewer names hanji, the lowest and the highest version of the protocol that the viewer speaks, the version of its program, and what it is there for: to attach, to hand the holder over to a new version, or to report the session of an agent. The holder answers with the highest version that both speak, its own version and its number. When no version is common, the viewer gets `version-not-common` with the versions that the holder speaks and the version of the holder, and is closed. The form of the first message and of its answer is the same in every version of the protocol, and so is that of the `closing` that ends a connection with `take-over`. Such a connection needs no common version and never gets `version-not-common`.

#### Scenario: A handover is asked for without a common version

- **GIVEN** a holder that speaks the versions 2 to 3, and a new version that lies ready
- **WHEN** an app that speaks version 4 only sends a first message with `take-over`
- **THEN** the new version takes over, and each program runs on

#### Scenario: Each purpose is named

- **WHEN** one process sends a first message with `attach`, another one with `report`, and a third one with `take-over` while no new version lies ready
- **THEN** the first gets the list of the tabs, the second can report a session, and the third gets `new-version-missing`

#### Scenario: Both speak a common version

- **GIVEN** a holder that speaks the versions 2 to 3
- **WHEN** a viewer attaches with a first message that names hanji, the versions 1 to 2, the version of its program and `attach`
- **THEN** the holder answers with 2, its own version and its number, and every later message has the form of version 2

#### Scenario: No version is common

- **GIVEN** a holder that speaks the versions 2 to 3
- **WHEN** a viewer that speaks version 1 only attaches
- **THEN** it gets `version-not-common` with the versions 2 to 3 and the version of the holder, and is closed
- **AND** the terminals and the other viewers are as they were

### Requirement: A holder has a number of its own

The number of a holder is drawn anew at each start of a holder and stays the same through a handover.

#### Scenario: Another holder is started

- **WHEN** a viewer attaches, the holder ends, and the viewer attaches to the next one
- **THEN** the two first answers hold two numbers

#### Scenario: A new version takes over

- **WHEN** a viewer attaches, a new version takes over, and the viewer attaches again
- **THEN** both first answers hold the same number

### Requirement: A connection that does not name hanji is closed

The holder closes a connection whose first bytes do not name hanji, without sending a byte, and one from which no first message came within 10 seconds.

#### Scenario: The first message is something else

- **WHEN** a process of the same user connects and sends bytes that do not name hanji
- **THEN** its connection is closed, and it received 0 bytes

#### Scenario: No first message comes

- **WHEN** a process connects and sends nothing for 10 seconds, and another one sends the start of a first message, a byte each second
- **THEN** the connection of each is closed 10 seconds after it was made

### Requirement: A message is a length, a kind and a body

A message is 4 bytes with the length of what follows, lowest byte first, then 1 byte with its kind, then its body. The length counts the kind and the body, and is 1 to 1,048,576. The protocol asks of what carries it only that the bytes arrive complete and in order.

#### Scenario: A message arrives in pieces

- **WHEN** a viewer sends one message a byte at a time, and between the bytes another viewer sends a request
- **THEN** both messages are handled, each as if it had come at once

#### Scenario: The holder gets the end of one message and the start of the next at once

- **WHEN** the bytes of three messages arrive in one piece
- **THEN** the three are handled in the order in which they were sent

#### Scenario: The bytes of a message are read

- **WHEN** a message whose body has 2 bytes is sent
- **THEN** the bytes on the socket are `03 00 00 00`, one byte with its kind, and the 2 bytes of the body

#### Scenario: The length is at one of its ends

- **WHEN** a viewer sends an input message with the length 1,048,576, and another one a message with the length 1
- **THEN** each byte of the input reaches the program, and the other message is read as a kind without a body, so that neither gets `message-size`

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

### Requirement: A faulty message ends its viewer alone

A length of 0 or above 1,048,576 closes the viewer with `message-size`, before room is made for the body. An unknown kind, a body that does not have the form of its kind, and an `open` whose start command or resume command has more than 1,024 arguments close it with `message-malformed`. No part of the faulty message is carried out, and the other viewers and the terminals are not touched.

#### Scenario: The length is outside the limits

- **WHEN** a viewer sends the length 4,294,967,295, and another one the length 0
- **THEN** each gets `closing` with `message-size` and is closed
- **AND** the memory of the holder did not grow by the length that was named

#### Scenario: The kind is unknown

- **WHEN** a viewer sends a message of a kind that the agreed version does not have
- **THEN** it gets `closing` with `message-malformed`, and another viewer goes on getting its output

#### Scenario: The body does not have the form of its kind

- **WHEN** a viewer sends an input message whose body ends in the middle of a field, or holds bytes after its last field
- **THEN** it gets `closing` with `message-malformed`, and no byte of it reached a program

#### Scenario: A command has too many arguments

- **WHEN** a viewer sends an `open` whose start command has 1,025 arguments, another one an `open` whose resume command has 1,025, and a third one an `open` whose two commands have 1,024 each
- **THEN** the first two get `closing` with `message-malformed` and no tab is opened for them, and the third gets `accepted` with its tab

### Requirement: Each request gets one answer

The holder takes up the requests of a viewer in the order in which they came, and answers each one once, with its number. A request for a terminal that does not exist gets `terminal-unknown`, and so does a `start report` with a secret that belongs to no start that goes on. A `size` is no request: for a terminal that its viewer does not show it changes nothing and gets no message.

#### Scenario: Requests follow each other

- **WHEN** a viewer names the same tab `a`, `b` and `c` in three requests without waiting for an answer
- **THEN** it gets one answer with the number of each, and the tab has the name `c`

#### Scenario: A request names a terminal that does not exist

- **WHEN** a viewer sends a request for a terminal that was closed
- **THEN** it gets `terminal-unknown` with the number of its request, and stays attached

#### Scenario: A report names no start that goes on

- **GIVEN** a process that connected with `report`
- **WHEN** it sends a `start report` with the secret `made up`, and one with the secret of a start whose program runs already
- **THEN** it gets `terminal-unknown` for each, with the number of its request, and no terminal changes its state

#### Scenario: A size is sent for a terminal that is not shown

- **GIVEN** a terminal of 80 columns and 24 rows, and a viewer that does not show it
- **WHEN** the viewer sends a `size` of 100 columns and 30 rows for it, and then names a tab `a`
- **THEN** the next messages that it gets are the list with the name `a` and the answer to that request, and the terminal has 80 columns and 24 rows

### Requirement: A change is sent before the answer to its request

A change that a request made is sent to its viewer before the answer.

#### Scenario: A request is accepted

- **WHEN** a viewer names a tab
- **THEN** it gets the list with the new name, and after it the answer `accepted` with the number of its request

### Requirement: A start holds up no other request

A request that starts a program is answered when the program runs or its start failed, and the requests after it do not wait for that.

#### Scenario: A request follows a start that takes long

- **GIVEN** a user whose shell takes 3 seconds to read its startup files
- **WHEN** a viewer opens a tab and then names another one
- **THEN** it gets the answer for the name first, and the answer for the opening when the program runs

#### Scenario: A request follows a start that fails late

- **GIVEN** the same user, and a command whose program is in no folder of its `PATH`
- **WHEN** a viewer opens a tab with that command and then names another one
- **THEN** it gets the answer for the name first, and `command-missing` for the opening once the shell has read its startup files

### Requirement: Each change of the tabs has a request

A viewer asks for a change of the tabs with one of these:

| Request | Carries |
| --- | --- |
| `open` | The folder, the start command, the resume command or none, the room for the agent terminal, and whether a tab is wanted only when there is none |
| `close` | The tab, and whether a person confirmed it |
| `move` | The tab and its place, counted from 1 |
| `name` | The tab and its name |
| `open-drawer` | The tab and the room for its drawer |
| `close-drawer` | The tab |

What each of them does to the tabs, and when it is refused with which name, is in the spec `tabs`.

#### Scenario: Each request is made

- **WHEN** a viewer opens a tab, names it, moves it, opens its drawer, closes its drawer and closes the tab
- **THEN** it gets `accepted` for each of the six, and before each answer a list with that change

#### Scenario: An opening carries a resume command

- **WHEN** a viewer opens a tab with the start command `agent` and the resume command `agent --resume {session}`, the agent reports the session `s1` and ends with the status 1, and the viewer sends `start` for its terminal
- **THEN** `agent --resume s1` runs in the tab

#### Scenario: A tab is wanted only when there is none

- **GIVEN** a holder without a tab
- **WHEN** a viewer sends twice an `open` that says that a tab is wanted only when there is none, and then one that does not say so
- **THEN** the first two get `accepted` with the same tab, the third gets `accepted` with another one, and there are two tabs

#### Scenario: A person confirmed a close

- **GIVEN** a tab whose agent is `working`
- **WHEN** a viewer sends a `close` for it that says that a person confirmed it
- **THEN** it gets `accepted`, and the tab is gone from the list

#### Scenario: A tab is moved to the first place

- **GIVEN** the tabs `a`, `b` and `c`, in this order
- **WHEN** a viewer sends `move` for `c` with the place 1
- **THEN** the order is `c`, `a`, `b`

#### Scenario: The rules of the tabs refuse a request

- **WHEN** a viewer names a tab that was closed
- **THEN** it gets `no-such-tab` with the number of its request, and stays attached

### Requirement: An opening is answered with its tab

The answer to an accepted `open` names the tab that was opened. When a tab was wanted only if there is none, the answer names the first tab that is there, and while another viewer's opening goes on, both get the answer of that opening.

#### Scenario: A tab is opened

- **WHEN** a viewer opens a tab
- **THEN** the answer names the tab that is new in the list

#### Scenario: A tab is there

- **GIVEN** a holder with two tabs
- **WHEN** a viewer sends `open` for a tab that is wanted only when there is none
- **THEN** the answer names the first of the two, and no program is started

#### Scenario: Two viewers ask for the first tab at the same time

- **GIVEN** a holder without a tab
- **WHEN** two viewers send such an `open` at the same time, and its program can be started
- **THEN** both answers name the same tab, there is one tab, and one program was started

#### Scenario: The opening that both wait for fails

- **GIVEN** a holder without a tab
- **WHEN** two viewers send such an `open` at the same time with a folder that does not exist
- **THEN** both get `folder-missing`, and there is no tab

### Requirement: A tab keeps its number

A tab has a number that no other tab of this computer had before it. It keeps the number through a handover and after a restart of the holder, so that a viewer finds the tab that it showed last.

#### Scenario: The holder is started again

- **GIVEN** the tabs with the numbers 4 and 7, of which 7 is closed
- **WHEN** the holder ends and another one starts, or a new version takes over, and a viewer opens a tab
- **THEN** the first tab still has the number 4, and the new one has neither 4 nor 7

#### Scenario: The holder begins without its records

- **GIVEN** the tabs with the numbers 4 and 7, and records that were damaged after the holder ended
- **WHEN** the next holder sets the records aside, and a viewer opens a tab
- **THEN** the new tab has neither 4 nor 7

### Requirement: A close that would stop work says which

The refusal `needs-confirmation` names what would stop: the work of the agent, a command in the drawer, or both. A command runs in the drawer when, at the time of the request, another process group than that of the shell is in the foreground of its terminal.

#### Scenario: A command runs in the drawer

- **GIVEN** a tab whose agent is `idle` and whose drawer shell runs `sleep 100`
- **WHEN** a viewer sends `close` without a confirmation
- **THEN** it gets `needs-confirmation` with the command in the drawer alone

#### Scenario: The agent works

- **GIVEN** a tab whose agent is `working` and whose drawer shell is at its prompt
- **WHEN** a viewer sends `close` without a confirmation
- **THEN** it gets `needs-confirmation` with the work of the agent alone

#### Scenario: Both would stop

- **GIVEN** a tab whose agent is `working` and whose drawer shell runs `sleep 100`
- **WHEN** a viewer sends `close` without a confirmation
- **THEN** it gets `needs-confirmation` with both

#### Scenario: A program runs behind the prompt

- **GIVEN** a tab whose agent is `idle` and whose drawer shell is at its prompt with `sleep 100 &` started
- **WHEN** a viewer sends `close` without a confirmation
- **THEN** it gets `accepted`

### Requirement: The holder knows which tab a person looks at

A viewer sends `looking` when it attached and when the tab that it shows, or whether its window is in front, changes. The holder measures the time of the spec `tabs` from the last `looking` of each viewer. A viewer that left looks at no tab. A viewer on another device whose channel is found cut, as the spec `remote` says, has looked at nothing since the last frame that came from its device: a `done` that was reported after that frame, and that counted as seen through the `looking` of that viewer alone, counts as not seen from then on. A window counts as not in front while the screen is locked or sleeps, or while another person is signed in.

#### Scenario: The app tells what is looked at

- **WHEN** the app attaches, shows another tab, its window goes behind that of another app and comes to the front again
- **THEN** it sends a `looking` at each of the four, with the tab that it shows then and whether its window is in front

#### Scenario: An agent is done while the person is away from the screen

- **GIVEN** the app with its window in front, and a tab that it shows
- **WHEN** the person locks the screen, the screen goes to sleep, or another person signs in, and then the agent of the tab reports `done`
- **THEN** the list still gives the report as not seen 10 seconds later, and gives it as seen after the time of the spec `tabs` once the person is back

#### Scenario: Another viewer goes from tab to tab

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** a viewer sends `looking` with that tab in front, and a second viewer sends one with another tab every 300 ms
- **THEN** the list gives the report as seen after the time of the spec `tabs`

#### Scenario: The viewer leaves before the time is over

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** a viewer sends `looking` with that tab and its window in front, and is killed half a second later
- **THEN** the list still gives the report as not seen 10 seconds later

#### Scenario: The device of a viewer loses its net while it looks

- **GIVEN** a viewer on another device that sent `looking` with a tab in front 10 seconds ago, and an agent of that tab that is `working`
- **WHEN** the device loses its net, the agent reports `done` 10 seconds after the last frame that came from the device, and the holder finds the channel cut 45 seconds after that frame
- **THEN** the list gives the report as not seen from then on

#### Scenario: Somebody else looked at the tab of a device that lost its net

- **GIVEN** the viewer and the agent of the scenario before, and a viewer on this computer that sent `looking` with the same tab in front
- **WHEN** the device loses its net, the agent reports `done` 10 seconds after the last frame that came from the device, and the holder finds the channel cut 45 seconds after that frame
- **THEN** the list still gives the report as seen

#### Scenario: The window goes behind another

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** a viewer sends `looking` with that tab in front, and half a second later with the window not in front
- **THEN** the list still gives the report as not seen 10 seconds later

#### Scenario: The viewer goes on looking

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** a viewer sends `looking` with that tab in front, and nothing more
- **THEN** every viewer gets a list with the report as seen after the time of the spec `tabs`

### Requirement: A viewer gets every status record

The holder sends the status records of a terminal as its engine holds them, and chooses none of them. Which record a tab shows is in the spec `tabs`.

#### Scenario: A helper of an agent waits

- **GIVEN** an agent whose main record is `working`
- **WHEN** it reports `OSC 7501 ; state=blocked:kind=permission:id=task/1 ST`
- **THEN** each viewer gets a `terminal` message with both records, the second with the kind `permission` and the `id` `task/1`

### Requirement: A report of a session that the rules refuse gets one name

A `session` that the spec `tabs` refuses, for its secret or for its session, gets `session-refused`. The answer does not say which of the two it was.

#### Scenario: A wrong secret and a wrong session

- **WHEN** a process sends a `session` with a secret that no agent terminal has, and one with a right secret and the session `--continue`
- **THEN** it gets `session-refused` for each, and nothing that tells the two apart

### Requirement: Every viewer is told of a change

A change of the tabs, of the state, the size or the title of a terminal, or of its status records goes to every attached viewer, also for a terminal that the viewer does not show. So does a bell.

#### Scenario: A program rings in a tab that is not shown

- **GIVEN** a viewer that does not show a terminal
- **WHEN** the program of that terminal rings
- **THEN** the viewer gets a `bell` for it

#### Scenario: Another viewer opens a tab

- **GIVEN** two attached viewers
- **WHEN** one of them opens a tab and shows it, and its program sets a title, reports a status, gets another size and ends
- **THEN** both get the list with that tab, and each of these changes of its terminal

### Requirement: Of changes that wait a viewer gets the last one

When several changes of one thing, or several bells of one terminal, wait for a viewer, it gets the last one.

#### Scenario: A program rings and changes its title without end

- **GIVEN** a viewer that reads nothing
- **WHEN** a program sends 100,000 bells and 100,000 titles, and the viewer then reads on
- **THEN** it gets one bell and the last title of that terminal

### Requirement: What a viewer asks goes before what a program prints

In each round the holder takes the messages of the viewers before the output of the terminals, and reads 64 KiB at most from one viewer and 64 KiB at most from one terminal.

#### Scenario: A key stops a program that prints without end

- **GIVEN** ten terminals whose programs print without end, and a viewer that shows two of them
- **WHEN** the viewer sends the byte of Ctrl-C to one of them
- **THEN** that program gets its interrupt and ends, while the other nine still print

#### Scenario: Another viewer sends without end

- **GIVEN** a viewer that sends input to one terminal without end
- **WHEN** a second viewer types a key in another terminal
- **THEN** the key reaches its program while the first viewer still sends

#### Scenario: A message and output wait at the same time

- **GIVEN** a holder that is held up while a viewer sends `colours` with the background `#ffffff` in place of `#102030`, and a program asks for the background
- **WHEN** the holder goes on
- **THEN** the program gets `#ffffff`

#### Scenario: Much waits on each side

- **GIVEN** a holder that is held up while two viewers send 1 MiB of input each, and two programs print as much as their terminals take
- **WHEN** the holder goes on
- **THEN** it reads at most 64 KiB from a viewer or a terminal before it turns to the next one

### Requirement: Answers and changes are sent before screens

To a viewer the holder sends answers and changes before screens, and begins no screen while one of them is ready to be sent. An answer that waits until its change is on disk is not ready, and holds no screen back. After a change of a terminal was sent, a further one that its program makes, such as another title, waits behind the next screen when one is due, so that no program holds back the screens with its changes.

#### Scenario: A program changes its title without end

- **GIVEN** a viewer on a slow connection that shows two terminals, both of which print without end
- **WHEN** the program of one of them also sets a new title without end
- **THEN** the viewer goes on getting screens of both, and titles of the one

#### Scenario: An answer waits behind a large screen

- **GIVEN** a viewer to which the first of several messages of a large screen is being sent
- **WHEN** the viewer asks for a tab to be named, and another viewer moves a tab
- **THEN** it gets the answer and the list with both changes before the next message of that screen

#### Scenario: An answer waits for the disk

- **GIVEN** a disk on which a write does not return, and a viewer that shows a terminal
- **WHEN** the viewer asks for a tab to be named, and the program of the terminal prints `ready` less than 1 second later
- **THEN** the viewer gets a screen with `ready` before the answer

### Requirement: A viewer that falls behind gets the present screen

The holder sends a viewer a new screen of a terminal only while fewer than two earlier ones wait for its `taken`. Each screen holds the rows that changed since the last one that was sent, as they are at that moment, so the states in between are not sent later.

#### Scenario: A viewer stops taking and goes on

- **GIVEN** a viewer that shows a terminal and has sent `taken` for each screen so far
- **WHEN** it stops sending `taken`, the program prints 200 MB of output, and the viewer then sends `taken` again
- **THEN** it got two screens in that time, and after its `taken` the present one, with no row more than the terminal has
- **AND** its rows are then the same as the rows in the holder

#### Scenario: One of two viewers falls behind

- **GIVEN** two viewers that show the same terminal
- **WHEN** one of them stops sending `taken`
- **THEN** the other goes on getting each change, and the program does not stop

#### Scenario: The output ends

- **WHEN** a program prints, stops, and the viewer takes what it gets
- **THEN** the last screen that the viewer gets is the present one, without a further change of the terminal

### Requirement: A picture that a program does not finish is shown after a second

A program can hold its screen back until a picture is complete, as the spec `engine` says. When it has not completed the picture 1 second after it began to hold it back, the holder ends the hold, and the viewers get the present screen.

#### Scenario: A program stops in the middle of a picture

- **GIVEN** a viewer that shows a terminal
- **WHEN** its program sends `CSI ? 2026 h`, writes `half` and hangs
- **THEN** the viewer gets a screen with `half` 1 second later

#### Scenario: The picture is completed

- **WHEN** a program sends `CSI ? 2026 h`, writes a picture in two parts 200 ms apart and sends `CSI ? 2026 l`
- **THEN** no screen that the viewer gets holds the first part without the second

### Requirement: A large screen or history goes in parts

A message with a screen or with history holds rows up to 64 KiB, and one row that is larger goes alone. The viewer is told that more follows, and the parts of one screen have one sequence number. When a row with the addresses of its links would pass the largest size of a message, the links that do not fit go without their address, and the text of the row goes whole.

#### Scenario: One row is larger than a message

- **GIVEN** a screen with a row of 1,000 cells, each with 16 code points and with a link of its own whose address has 1,040 bytes
- **WHEN** a viewer begins to show the terminal
- **THEN** it gets the whole text of that row in a message of at most 1,048,576 bytes, and the links that did not fit are without an address

#### Scenario: A screen has more than one part

- **GIVEN** a screen whose rows take 200 KiB
- **WHEN** a viewer begins to show the terminal
- **THEN** it gets at least four messages with the same sequence number, and only the last one says that nothing follows

#### Scenario: A history has more than one part

- **GIVEN** 1,000 rows of the history that take 200 KiB
- **WHEN** a viewer reads them with one request
- **THEN** it gets at least four messages with the number of its request, and only the last one says that nothing follows

#### Scenario: One row is larger than a part

- **GIVEN** a screen with a row that takes 70 KiB between two short ones
- **WHEN** a viewer begins to show the terminal
- **THEN** it gets that row whole in a message that holds no other row
- **AND** when the three rows have left the screen and it reads them from the history, it gets the row in the same way

### Requirement: What waits for a viewer is bounded

No more than 2 MiB wait in the holder for one viewer, whatever the viewer does. What does not fit is made once there is room, from the state of that moment, so that no change, no answer, no `input refused` and no `size refused` is dropped. Of the texts that the program of one terminal asked to copy meanwhile, the viewer gets the last one. When the rows got other numbers after a part of an answer of history was sent, the answer ends with `history-changed` and the present numbering. A screen of which a part was sent ends then, and the present screen is sent whole. As long as the rows keep their numbers, the parts of one screen may come from the reads of two moments, and each part names the rows that it holds.

#### Scenario: The rows get other numbers while a part waits

- **GIVEN** a viewer that reads nothing, for which a part of a screen and a part of an answer of history wait
- **WHEN** another viewer makes the terminal narrower, and the first one reads on
- **THEN** its request gets `history-changed` with the present numbering, the screen that it began to get ends, it gets the screen that the other viewer has, and at no time more than 2 MiB waited for it

#### Scenario: A viewer reads nothing

- **GIVEN** a viewer that shows 8 terminals whose programs print without end
- **WHEN** it sends 128 requests to read 1,000 rows of the history, and reads nothing for 50 seconds
- **THEN** at most 2 MiB wait for it, and the programs did not stop

#### Scenario: The tabs change while nothing more fits

- **GIVEN** a viewer for which 2 MiB wait
- **WHEN** another viewer opens a tab, the program of a terminal ends, and the viewer then reads on
- **THEN** it gets the list with that tab, that terminal as `ended`, and the answer to each of its requests

#### Scenario: Input and a room are refused while nothing more fits

- **GIVEN** a viewer for which 2 MiB wait, and a program that never reads its input, with 4 MiB waiting for it
- **WHEN** the viewer sends three messages of 10 bytes to that program and a `size` of 1,001 columns for a terminal that it shows, and then reads on
- **THEN** it gets three `input refused` with `input-full` and one `size refused`

#### Scenario: A program copies two texts while nothing more fits

- **GIVEN** a viewer that shows a terminal, and for which 2 MiB wait
- **WHEN** the program of the terminal asks to copy `one` and then `two`, and the viewer then reads on
- **THEN** it gets one `clipboard`, with `two`

### Requirement: A viewer has 128 requests without an answer at most

A viewer with more than 128 requests without an answer is closed with `too-many-requests`.

#### Scenario: A viewer asks without reading

- **WHEN** a viewer sends 129 requests to read history and reads no answer
- **THEN** it is closed with `too-many-requests`, and the other viewers stay

#### Scenario: A viewer asks for as much as it may

- **WHEN** a viewer sends 128 requests to read history before it reads an answer, and then reads
- **THEN** it gets 128 answers, and stays attached

### Requirement: A viewer that takes nothing for 60 seconds is closed

When bytes wait for a viewer and it takes none of them for 60 seconds, in which the computer was awake, the holder closes it with `viewer-silent`.

#### Scenario: A viewer hangs

- **GIVEN** a viewer that is stopped with SIGSTOP while bytes wait for it
- **WHEN** 60 seconds pass
- **THEN** the holder has closed it with `viewer-silent`, which the log names too, and its place counts as free

#### Scenario: The computer sleeps in between

- **GIVEN** a viewer that has taken none of the bytes that wait for it for 30 seconds
- **WHEN** the computer sleeps for 10 minutes, and the viewer takes them 10 seconds after it woke
- **THEN** the viewer is still attached

#### Scenario: Nothing waits for a viewer

- **WHEN** no change happens for 10 minutes and a viewer sends nothing
- **THEN** it is still attached

### Requirement: Sixteen viewers attach at once

At most 16 viewers are attached. The next one gets `too-many-viewers` and is closed. A connection with `take-over` counts as no attached viewer and never gets `too-many-viewers`.

#### Scenario: A handover is asked for beside sixteen viewers

- **GIVEN** 16 attached viewers, and a new version that lies ready
- **WHEN** an app sends a first message with `take-over`
- **THEN** the new version takes over

#### Scenario: A seventeenth viewer connects

- **GIVEN** 16 attached viewers
- **WHEN** another process of the same user connects
- **THEN** it gets `too-many-viewers` and its connection is closed, and the 16 stay attached

#### Scenario: A viewer leaves

- **GIVEN** 16 attached viewers
- **WHEN** one of them ends and another process connects
- **THEN** that process can attach

### Requirement: Sixty-four connections are open beside the viewers

Beside the attached viewers the holder holds at most 64 connections that are not attached, and closes a further one. It closes a connection to report from which no message came for 10 seconds. A report of hanji itself is not lost when its connection was closed for the number: the program that makes it connects again, for 10 seconds at most.

#### Scenario: Connections to report say nothing more

- **GIVEN** 64 connections that named `report` and sent nothing after it
- **WHEN** 10 seconds pass, and a viewer connects
- **THEN** the 64 are closed, and the viewer is attached

#### Scenario: More programs start at once than connections are open

- **GIVEN** 64 tabs whose agent terminal and drawer shell do not run
- **WHEN** a viewer sends `start` for all 128 terminals at once
- **THEN** each of the 128 programs runs, and each request gets `accepted`

#### Scenario: An agent reports its session while 16 viewers are attached

- **GIVEN** 16 attached viewers
- **WHEN** a process connects to report a session with the right secret
- **THEN** it gets `accepted`

#### Scenario: Processes connect and say nothing

- **GIVEN** 64 connections without a first message
- **WHEN** another process connects within their 10 seconds
- **THEN** its connection is closed, and the attached viewers are served as before

### Requirement: A viewer shows the terminals that it named last

The message `show` names the terminals that a viewer shows from then on, in place of the ones before. A `show` that names a terminal which does not exist is refused whole with `terminal-unknown`, and the viewer goes on showing what it showed.

#### Scenario: The user changes the tab

- **GIVEN** a viewer that shows the terminal A
- **WHEN** it sends `show` with the terminal B, and the programs of both then print a line
- **THEN** it gets the present screen of B and after it one with the new line of B, and no further screen of A

#### Scenario: One of the terminals is gone

- **GIVEN** a viewer that shows the terminal A
- **WHEN** it sends `show` with the terminal B and with one that was closed
- **THEN** it gets `terminal-unknown`, and goes on getting screens of A and none of B

### Requirement: A viewer shows eight terminals at most

A `show` holds 8 terminals at most, and one with more is refused with `too-many-shown`.

#### Scenario: A viewer asks for nine

- **WHEN** a viewer sends `show` with 8 terminals, and then one with 9
- **THEN** it gets the screens of the 8, `too-many-shown` for the 9, and goes on showing the 8

### Requirement: The end of a viewer touches no program

When a viewer leaves, is closed or is killed, each program runs on and gets no signal and no byte because of it. The signal of a changed size is the one exception: a program gets it when another viewer decides the size from then on, as the requirement on the size says.

#### Scenario: Another viewer stays

- **GIVEN** two viewers with rooms of different sizes that show a terminal, whose program writes each signal and each input that it gets to a file
- **WHEN** the viewer that decides the size is ended with SIGKILL
- **THEN** the program runs on, and its file has one new entry, the signal of a changed size

#### Scenario: The last viewer ends

- **GIVEN** one viewer that shows a terminal, whose program writes each signal and each input that it gets to a file
- **WHEN** the viewer closes its connection, is closed by the holder, or is ended with SIGKILL
- **THEN** the program runs on, and its file has no new entry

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

### Requirement: A viewer that comes back gets what changed

A viewer that attaches again to the same holder names the last sequence number that it has for a terminal, and gets the rows that changed after it, with the present cursor, modes and size, also when no row changed. With the number of another holder or of an earlier engine of the terminal, or without a sequence number, it gets the whole screen.

#### Scenario: No row changed in the meantime

- **GIVEN** a viewer that has the screen of a terminal up to the sequence number 500
- **WHEN** its connection breaks, the program moves the cursor and asks for the marking of a paste, and the viewer attaches again and shows the terminal since 500
- **THEN** it gets a screen without a row, with the new place of the cursor and with that mode

#### Scenario: The viewer names no sequence number

- **WHEN** a viewer that showed a terminal before attaches again and shows it without a sequence number
- **THEN** it gets every row of the screen

#### Scenario: Two rows changed in the meantime

- **GIVEN** a viewer that has the screen of a terminal up to the sequence number 500
- **WHEN** its connection breaks, two rows change, and it attaches again and shows the terminal since 500
- **THEN** it gets those two rows, and its screen is then the same as the one in the holder

#### Scenario: The sequence number is of another engine

- **GIVEN** a viewer that has the screen of a terminal up to the sequence number 500
- **WHEN** its connection breaks, the program is started again in the same holder or in the next one and prints until the number of the terminal is above 500, and the viewer attaches again and shows it since 500
- **THEN** it gets the whole screen, and no row of the program before is left in it

### Requirement: A screen says which rows of the terminal it shows

Each `screen` carries the numbering of the rows and, on the main screen, the number of the first row and that of the oldest row that is kept, as the engine gave them with the read that the first part of the screen was made from. A viewer thereby knows a row of the main screen again after it moved on the screen or into the history, and knows which rows are no longer kept. The rows of the alternate screen have no numbers, as the spec `engine` says.

#### Scenario: A row leaves the screen

- **GIVEN** a viewer that shows a terminal with a word in the first row, which has the number 120
- **WHEN** the program writes ten more lines, and the viewer reads one row of the history from 120 on with the numbering of the last screen
- **THEN** the last screen names 130 as its first row, and the answer holds the row with the word

#### Scenario: The program prints while screens are made

- **GIVEN** a program that prints the numbers from 0 upward without end, one a line, in a terminal whose first row has the number 0
- **WHEN** a viewer takes 1,000 screens of it
- **THEN** in each of them the first row holds the number that the screen names for it

#### Scenario: The program prints while its first rows are dropped

- **GIVEN** the program of the scenario before, whose history is full, so that each new row takes the place of an old one
- **WHEN** a viewer takes 1,000 screens of it, the program ends, and the viewer reads one row of the history from the oldest row that the last screen names
- **THEN** all screens carry the same numbering, and none names a lower number for the oldest row than the screen before it
- **AND** the answer holds the row with the number that was asked for as its text

#### Scenario: The first rows are no longer kept

- **GIVEN** a terminal of 24 rows whose program printed so many lines that the oldest row of its history is 5,000
- **WHEN** a viewer shows the terminal
- **THEN** the screen names 5,000 as the number of the oldest row that is kept

#### Scenario: The numbering changes

- **WHEN** the terminal gets other columns
- **THEN** the next screen carries another numbering than the one before

#### Scenario: The program enters the alternate screen

- **WHEN** the program of the terminal switches to the alternate screen
- **THEN** the next screen says that it is the alternate one, and carries the numbering and no number of a row

### Requirement: A viewer reads the history by rows

A request to read history names the numbering, the first row and a count of 1 to 1,000 rows. Another count gets `count-refused`. The answer holds the rows that are kept in that range, and the number of the oldest row that is kept. When the terminal has another numbering by then, as after a change of the columns, the answer is `history-changed` with the present one. What begins a numbering is in the spec `engine`.

#### Scenario: A part of the range is no longer kept

- **GIVEN** a history whose oldest row is 5,000
- **WHEN** a viewer asks for 100 rows from the row 4,950
- **THEN** it gets the 50 rows from 5,000 on, and 5,000 as the oldest

#### Scenario: The columns changed

- **GIVEN** a viewer that learned the rows of a terminal at 80 columns
- **WHEN** the terminal gets 100 columns and the viewer asks with the earlier numbers
- **THEN** it gets `history-changed` with the numbering that the screens of 100 columns carry, and no row

#### Scenario: The count is outside the range

- **WHEN** a viewer asks for 0 or for 1,001 rows
- **THEN** it gets `count-refused`

#### Scenario: The count is at an end of the range

- **GIVEN** a history of 2,000 rows
- **WHEN** a viewer asks for 1 row and for 1,000 rows from the oldest on
- **THEN** it gets 1 row and 1,000 rows

### Requirement: A drawer shell is the login shell of the user

A terminal without a command runs the shell that the user database names for the user, as an interactive login shell.

#### Scenario: A terminal without a command

- **GIVEN** a user whose shell is `/bin/zsh`
- **WHEN** a terminal without a command is started
- **THEN** `/bin/zsh` runs in it, and its startup files for a login and for an interactive shell were read

#### Scenario: The environment of the holder names another shell

- **GIVEN** a user whose shell in the user database is `/bin/bash`, and a holder in whose environment `SHELL` is `/bin/zsh`
- **WHEN** a terminal without a command is started
- **THEN** `/bin/bash` runs in it

### Requirement: A command finds the programs that the user finds

A command is a program and its arguments. The holder looks the program up in the `PATH` that the interactive login shell of the user has after its startup files, and runs it with the environment of that shell. A program that is named by an absolute path, or by one that begins with `~/`, is the file at that path. When no program of that name is there, the name is another kind of path, or the user may not run it, the start fails with `command-missing`. A file that the user may run and that the system refuses to start, such as a script whose first line names a program that is not there, counts as started: its terminal shows why, and is `ended` with the status 1.

#### Scenario: The program is named by a path

- **GIVEN** a program at `/opt/tools/agent` and one at `bin/agent` in the home folder of the user, neither in a folder of `PATH`
- **WHEN** terminals are started with the commands `/opt/tools/agent`, `~/bin/agent` and `bin/agent`
- **THEN** the first two programs run, and the third start fails with `command-missing`

#### Scenario: A startup file for a login alone adds the folder

- **GIVEN** a program `agent` in a folder that only `.zprofile` adds to `PATH`
- **WHEN** a terminal with the command `agent` is started
- **THEN** the program runs

#### Scenario: The program is in a folder that a startup file adds

- **GIVEN** a program `agent` in a folder that only `.zshrc` adds to `PATH`, and a variable that only `.zshrc` sets
- **WHEN** a terminal with the command `agent` is started
- **THEN** the program runs and has that variable

#### Scenario: The program cannot be run

- **WHEN** a terminal is started with the command `no-such-agent`, and another one with a program that the user may not run
- **THEN** each start fails with `command-missing`

#### Scenario: The system refuses to start the program

- **GIVEN** a script that the user may run and whose first line is `#!/no/such/program`
- **WHEN** a terminal is started with the path of the script
- **THEN** the start gets `accepted`, the terminal shows the reason that the system gave, and it is `ended` with the status 1

#### Scenario: The user has another shell

- **GIVEN** a user whose shell is bash or fish, with a startup file that adds the folder of `agent` to `PATH`
- **WHEN** a terminal with the command `agent` is started
- **THEN** the program runs

### Requirement: No shell stands between a command and its program

The program of a command takes the place of the shell that looked it up, and gets its arguments as they are, unread by the shell.

#### Scenario: An argument holds signs of the shell

- **WHEN** a terminal with the command `agent` and the argument `$(date); it's` is started
- **THEN** the program gets `$(date); it's` as its one argument
- **AND** no shell is left between the holder and the program

### Requirement: The keys that stop a program work from the start

A program has its terminal as controlling terminal and is in its foreground, so that the interrupt and the stop of the terminal reach it.

#### Scenario: An interrupt reaches a command

- **WHEN** the byte of Ctrl-C is sent to a terminal whose command is `sleep 100`
- **THEN** the terminal has the state `ended` with the signal 2

#### Scenario: Ctrl-C and Ctrl-Z reach a program of a shell

- **GIVEN** a terminal with a shell in which `sleep 100` runs
- **WHEN** a viewer sends the byte of Ctrl-Z, and after `fg` the byte of Ctrl-C
- **THEN** `sleep` is stopped by the first and ended by the second, and the shell shows its prompt after each

### Requirement: A command that stops itself goes on

No shell is above the program of a command that could continue it. When that program stops, the holder continues its process group at once with SIGCONT, except after a stop by SIGTTIN or SIGTTOU, with which the system stops a program that is not in the foreground. macOS stops with these two, and with the SIGTSTP of Ctrl-Z, only a program whose process group has a member with a parent in another group of the session, which a command by itself does not have. A program that they stopped stays `running`, so that a `start` for its terminal gets `already-running`, and closing the tab ends it. A program that a shell started is left to that shell.

#### Scenario: Ctrl-Z reaches a command

- **WHEN** the byte of Ctrl-Z is sent to a terminal whose command is `sleep 100`
- **THEN** 1 second later `sleep` is not stopped, and the terminal has the state `running`

#### Scenario: Ctrl-Z reaches a command with a child

- **GIVEN** a terminal whose command started `sleep 100` in its own process group and waits for it
- **WHEN** the byte of Ctrl-Z is sent to the terminal
- **THEN** 1 second later neither the command nor `sleep` is stopped

#### Scenario: Ctrl-Z reaches a program of a shell

- **GIVEN** a terminal with a shell in whose foreground `sleep 100` runs
- **WHEN** the byte of Ctrl-Z is sent to the terminal
- **THEN** 1 second later `sleep` is still stopped

#### Scenario: A command by itself gets the signals of the background

- **WHEN** SIGTTIN, or SIGTTOU, is sent to `sleep 100`, which is the command of a terminal and alone in its process group
- **THEN** macOS does not stop it

#### Scenario: A command is stopped for being in the background

- **GIVEN** a command whose process group has a member with a parent in another group of the session
- **WHEN** SIGTTIN, or SIGTTOU, is sent to the command
- **THEN** macOS stops it, and the holder does not continue it

#### Scenario: The tab of a command that was stopped in the background is closed

- **GIVEN** a tab whose agent has the process group of the scenario before and was stopped by SIGTTIN
- **WHEN** a viewer sends `start` for the agent terminal, and then closes the tab
- **THEN** the `start` gets `already-running` and the agent is still stopped, and after the close the agent has ended

### Requirement: The environment of a program is made by the holder

A shell and a command start from the environment that the system gave to the holder, without `XPC_SERVICE_NAME`, `XPC_FLAGS` and `OSC7577_TOKEN`, and with these:

| Variable | Value |
| --- | --- |
| `TERM` | `xterm-256color` |
| `COLORTERM` | `truecolor` |
| `TERM_PROGRAM` | `hanji` |
| `TERM_PROGRAM_VERSION` | The version of the holder |
| `HOME`, `USER`, `LOGNAME`, `SHELL` | From the user database |
| `PWD` | The folder of the terminal |
| `LC_CTYPE` | `UTF-8`, when none of `LC_ALL`, `LC_CTYPE` and `LANG` is there |
| `HANJI_AGENT_SECRET` | In an agent terminal alone, the secret with which its program reports a session and tells the texts of its tab, drawn anew at each start |
| `HANJI_HOLDER` | In an agent terminal alone, the absolute path of the program `hanji-holder` of the holder, which a program runs with `tell` |

A value of `HANJI_AGENT_SECRET` or of `HANJI_HOLDER` in the environment that the system gave to the holder reaches no program.

#### Scenario: A program prints its environment

- **GIVEN** a user whose shell has no startup files, and a holder that was given `XPC_SERVICE_NAME`, `XPC_FLAGS` and `OSC7577_TOKEN`
- **WHEN** the environment is printed in an agent terminal and in a drawer
- **THEN** each variable of the table has its value, none of those three is in either, and `HANJI_AGENT_SECRET` and `HANJI_HOLDER` are in the first alone

#### Scenario: A program calls the holder by its variable

- **WHEN** a program in an agent terminal runs the program that `HANJI_HOLDER` names with `tell` and the input `{"place": "fix-login"}`
- **THEN** the command ends with 0, and the place text of the tab is `fix-login`

#### Scenario: A new version took over since the program started

- **GIVEN** a program in an agent terminal that was started before a new version took over
- **WHEN** it runs the program that its `HANJI_HOLDER` names with `tell` and the input `{"place": "fix-login"}`
- **THEN** the command ends with 0, and the place text of the tab is `fix-login`

#### Scenario: The holder was started from an agent terminal of another one

- **GIVEN** a holder in whose environment `HANJI_AGENT_SECRET` and `HANJI_HOLDER` have the values of another holder
- **WHEN** the environment is printed in an agent terminal and in a drawer
- **THEN** the first has the secret of its own start and the path of its own holder, and the second has neither variable

#### Scenario: An agent is started again

- **WHEN** an agent terminal prints its environment, ends and is started again
- **THEN** `HANJI_AGENT_SECRET` has another value than before

#### Scenario: The system gives a language

- **GIVEN** a holder in whose environment `LANG`, `LC_ALL` or `LC_CTYPE` is `ko_KR.UTF-8`, and the other two are not there
- **WHEN** a terminal is started
- **THEN** its program has that variable with that value, and neither of the other two

#### Scenario: The holder was given other values for the user

- **GIVEN** a holder in whose environment `HOME`, `USER`, `LOGNAME` and `SHELL` have other values than in the user database
- **WHEN** a terminal is started
- **THEN** its program has the values of the user database

#### Scenario: Korean is typed at a new shell

- **GIVEN** a holder whose environment names no language
- **WHEN** `echo 한글` is typed at the shell of a new terminal
- **THEN** the terminal shows `한글` in the line that was typed and in the output

### Requirement: A program is not started in another folder than the one asked for

The folder of a terminal is an absolute path, or one that begins with `~/` and lies in the home folder of the user. When it does not exist, is no folder, may not be entered or is another kind of path, the start fails with `folder-missing`, and no program runs. A drawer shell is started in the folder too, and is afterwards where its own startup files take it.

#### Scenario: A startup file takes a drawer shell elsewhere

- **GIVEN** a startup file of the shell that prints the folder in which it was read and then holds `cd /tmp`
- **WHEN** a terminal without a command is started in the folder `/usr/share`
- **THEN** the terminal shows `/usr/share`, and the shell is in `/tmp` at its first prompt

#### Scenario: The folder is there

- **GIVEN** a folder `work` in the home folder `/Users/ada`
- **WHEN** a terminal is started with the folder `/usr/share`, and another one with `~/work`
- **THEN** `pwd` prints `/usr/share` in the first and `/Users/ada/work` in the second

#### Scenario: A startup file goes to another folder

- **GIVEN** a startup file of the shell that holds `cd /tmp`
- **WHEN** a terminal with a command is started in the folder `/usr/share`
- **THEN** the program runs in `/usr/share`

#### Scenario: The folder cannot be used

- **WHEN** a terminal with the command `claude`, or one without a command, is started in a folder that was deleted, at a file, in a folder of the mode 0000, with the path `work/home`, or with the path `~/../other`, where such a folder is there
- **THEN** each start fails with `folder-missing`, and neither `claude` nor a shell runs in another folder

### Requirement: A start that fails names its reason

A start fails with `shell-not-started` when the shell of the user cannot be run or ends before the program runs, with `no-memory` when the engine answers so for the new terminal, and with `start-timed-out` when the program does not run 10 seconds after the request. The program of a terminal without a command is the shell, which runs before it reads its startup files.

#### Scenario: A startup file of a drawer shell asks a question

- **GIVEN** a startup file that asks a question and waits
- **WHEN** a terminal without a command is started, and a viewer sends the answer 20 seconds later
- **THEN** the start was accepted, the shell gets the answer, and it goes on to its prompt

#### Scenario: The shell of the user does not exist

- **GIVEN** a user whose shell in the user database is a path without a file
- **WHEN** a terminal is started
- **THEN** the start fails with `shell-not-started`

#### Scenario: A startup file ends the shell

- **GIVEN** a startup file of the shell that holds `exit 0`
- **WHEN** a terminal with a command is started
- **THEN** the start fails with `shell-not-started`

#### Scenario: The engine has no memory

- **GIVEN** a system that gives the engine no memory for a new terminal
- **WHEN** a terminal is started
- **THEN** the start fails with `no-memory`, no program runs, and the other terminals go on

#### Scenario: A startup file waits for an answer

- **GIVEN** a startup file that asks a question and waits
- **WHEN** a terminal with a command is started
- **THEN** the start fails with `start-timed-out` 10 seconds later, and no process of it runs

#### Scenario: The file system of the folder does not answer

- **WHEN** a terminal is started in a folder whose file system does not answer
- **THEN** the start fails with `start-timed-out` 10 seconds after the request

### Requirement: A start that fails leaves nothing behind

After a failed start the pseudo-terminal and each process of the start are given back, the state of the terminal, its screen and its history are what they were before, and it can be started again. The holder sends SIGKILL to each process of the start. One that the system does not end at once, such as one that waits for a file system that does not answer, is given back when it has ended, and the terminal can be started again before that.

#### Scenario: The start of an ended and of a new agent fails

- **GIVEN** a terminal in the state `ended` with an error on its screen, and one in the state `not-started`
- **WHEN** a viewer sends `start` for each, and both fail with `command-missing`
- **THEN** the first is `ended` with that error on its screen and with its history, and the second is `not-started`

#### Scenario: A process of the start does not end at once

- **GIVEN** a start that failed with `start-timed-out` in a folder whose file system does not answer
- **WHEN** the file system answers again
- **THEN** the holder has as many open descriptors and children as before the start, and no program of the start runs

#### Scenario: Two hundred starts fail

- **WHEN** 200 starts fail one after the other
- **THEN** the holder has as many open descriptors and children as before

#### Scenario: The folder is there again

- **GIVEN** a terminal in the state `ended` whose start failed with `folder-missing`
- **WHEN** the folder is made and a viewer sends `start`
- **THEN** the program runs in that folder

### Requirement: Two starts of one terminal run one program

A `start` for a terminal in the state `starting` gets the answer of the start that goes on. One for a terminal in the state `running` gets `already-running`, and its program is not touched.

#### Scenario: Two viewers start at the same time

- **WHEN** two viewers send `start` for the same terminal within its start
- **THEN** one program runs, and both get `accepted`

#### Scenario: The start that both wait for fails

- **WHEN** two viewers send `start` for the same terminal within its start, and its program is missing
- **THEN** both get `command-missing`, and no program runs

#### Scenario: The program runs

- **WHEN** a viewer sends `start` for a terminal in the state `running`
- **THEN** it gets `already-running`, and the program has the same process number as before

### Requirement: A program finds its size when it starts

The terminal has the columns and the rows of the request before its program runs.

#### Scenario: The program asks at once

- **WHEN** a terminal of 120 columns and 40 rows is started with the command `stty size`
- **THEN** it prints `40 120`

### Requirement: A line that a program reads as typed is edited in whole characters

The terminal of a program edits its line in UTF-8, so that a backspace takes back one character and not one byte.

#### Scenario: A Korean syllable is taken back

- **GIVEN** a terminal in which `cat` runs
- **WHEN** a viewer sends `가나`, one backspace and a line end
- **THEN** `cat` prints a line with `가` and no other byte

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

### Requirement: Input reaches the program complete and in order

The bytes of the input messages for a terminal, and the replies of its engine, reach the program in the order in which the holder got them, without a gap. The bytes of one message stay together. While a terminal edits its line, the system gives a program a line of limited length: one that is longer, such as a line of 5,001 bytes on macOS, the system drops, and the holder does not learn of it.

#### Scenario: Two viewers and the engine take turns

- **GIVEN** a program that reads its input without line editing
- **WHEN** a viewer sends `a`, the program then asks for the place of the cursor, and after the reply another viewer sends `b`
- **THEN** the program reads `a`, the reply and `b`, in this order

#### Scenario: A program reads line by line

- **GIVEN** a terminal that edits its line, in which `cat` runs
- **WHEN** a viewer sends 3,000 numbered lines of 100 bytes in one message
- **THEN** `cat` prints the 3,000 lines in their order, and none is missing

#### Scenario: A long text is pasted

- **GIVEN** a program that reads its input without line editing, 100 bytes at a time with a pause
- **WHEN** a viewer sends 300,000 bytes in one message
- **THEN** the program reads the same 300,000 bytes

#### Scenario: Two viewers type at once

- **WHEN** two viewers each send 1,000 messages of 10 equal bytes to one terminal
- **THEN** the program reads 2,000 groups of 10, each of one viewer, and the groups of a viewer are in the order in which it sent them

#### Scenario: The engine replies while a viewer types

- **GIVEN** a program that asks for the place of the cursor again and again, and reads its input without line editing
- **WHEN** a viewer sends 1,000 messages of 10 equal bytes to it
- **THEN** the program reads each reply whole and each group of 10 whole, and none is missing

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

### Requirement: Input that was on its way at a refusal is refused too

Each message of input names how many refusals with `input-full` its viewer has got for that terminal. A message that names fewer than the holder gave that viewer for that terminal is refused with `input-full` as well, so that no program reads the end of what was given without its beginning.

#### Scenario: An Enter is on its way when the text before it is refused

- **GIVEN** a program with 4 MiB of input waiting, and a viewer that got no refusal for its terminal
- **WHEN** the viewer sends a text of 10 bytes and, before the answer to it arrives, a carriage return, and the program reads all that waits between the two
- **THEN** the viewer gets `input-full` for both, and the program reads neither the text nor the carriage return

#### Scenario: The viewer knows of the refusal

- **GIVEN** a viewer that got one refusal with `input-full` for a terminal whose program reads again
- **WHEN** the viewer sends `ls` in a message that names one refusal
- **THEN** the program reads `ls`

### Requirement: Input for a terminal without a running program is refused

An input message for a terminal without a running program is refused, and its viewer gets `input refused` with `not-running`.

#### Scenario: The program has ended

- **WHEN** a viewer sends input to a terminal in the state `ended`
- **THEN** it gets `not-running`

#### Scenario: The program does not run yet

- **WHEN** a viewer sends input to a terminal in the state `not-started`, and to one in the state `starting`
- **THEN** it gets `not-running` for each, and the programs that run later read nothing of it

### Requirement: Output is read whether or not somebody looks

The holder goes on reading the output of each program with no viewer attached, and keeps of it what the engine keeps.

#### Scenario: A program prints much while nobody is attached

- **GIVEN** no viewer
- **WHEN** a program prints 100 MB and ends
- **THEN** it ended by itself, and a viewer that attaches later finds its last lines on the screen

### Requirement: A terminal has the size of the viewer that typed last

Of the viewers that show a terminal, the one that last sent `typed` input to it decides its size, and until one did, the one that has shown it longest. The terminal gets the columns and the rows for which that viewer has room, before the input that made it decide reaches the program. When that viewer stops showing the terminal or leaves, the next one by the same rule decides, and with no viewer the size stays. A `report`, which the app sends for the mouse and for the focus, does not change who decides. After a handover a terminal keeps its size, and the viewer that shows it with a room of that size decides until another one types. When no viewer has such a room, the size stays until one types.

#### Scenario: The size comes before the key

- **GIVEN** the two viewers of the scenario "A second viewer begins to show the terminal", and a program that prints the size of its terminal at each key that it reads
- **WHEN** the second viewer types a key
- **THEN** the program prints 100 columns and 30 rows

#### Scenario: Two viewers come back after a handover

- **GIVEN** a viewer with room for 200 columns and 50 rows that typed last, and one with room for 100 columns and 30 rows
- **WHEN** a new version takes over, and the second viewer shows the terminal again before the first one does
- **THEN** the terminal has 200 columns and 50 rows throughout, and its program gets no signal
- **AND** when the second viewer then types a key, the terminal has 100 columns and 30 rows

#### Scenario: A second viewer begins to show the terminal

- **GIVEN** a viewer with room for 200 columns and 50 rows that typed into a terminal
- **WHEN** a second viewer with room for 100 columns and 30 rows shows it
- **THEN** the terminal keeps 200 columns and 50 rows, and the second viewer gets screens of that size

#### Scenario: The second viewer types

- **GIVEN** the two viewers of the scenario before
- **WHEN** the second one types a key
- **THEN** the terminal has 100 columns and 30 rows, the program gets one signal of a changed size, and the first viewer gets a screen of the new size

#### Scenario: The second viewer only moves the mouse

- **GIVEN** the first viewer typed last, and the program asked for reports of the mouse and of the focus
- **WHEN** the second viewer sends a `report` of a motion, and one of the focus
- **THEN** the program gets both reports, and the size stays

#### Scenario: Nobody has typed

- **GIVEN** a viewer with room for 200 columns and 50 rows that shows a terminal and has not typed
- **WHEN** a second viewer with room for 100 columns and 30 rows shows it and does not type
- **THEN** the terminal keeps 200 columns and 50 rows

#### Scenario: The viewer that decides gets another room

- **GIVEN** the first viewer typed last
- **WHEN** it sends a `size` of 120 columns and 40 rows
- **THEN** the terminal has 120 columns and 40 rows, and the program gets one signal of a changed size

#### Scenario: Another viewer gets another room

- **GIVEN** the first viewer typed last
- **WHEN** the second viewer sends a `size` of 90 columns and 20 rows
- **THEN** the terminal keeps its size, and the program gets no signal

#### Scenario: The viewer that decided leaves

- **GIVEN** the second viewer typed last
- **WHEN** it leaves, or shows another terminal in place of this one
- **THEN** the terminal has the size of the first viewer again

#### Scenario: The last viewer leaves

- **WHEN** the only viewer of a terminal leaves
- **THEN** the terminal keeps its size, and its program gets no signal

### Requirement: A want of memory in an engine ends no program

When an engine answers `no-memory` to a read of its history, the viewer that asked gets that result for its request, stays attached, and may ask again. A screen is no answer to a request: when an engine answers so to a read of its screen, no viewer gets a result, and the holder reads that screen again after 1 second. When an engine answers so while its state is written for a handover, or while the new version reads the state in its trial, the handover is refused with `no-memory` and the old version goes on. When the new version gets that answer while it reads a state back after it has taken over, that terminal gets a new engine, as after a fault in one engine. In each of these cases the program of the terminal runs on.

#### Scenario: A read gets no memory

- **GIVEN** a terminal whose engine answers `no-memory` to the next read
- **WHEN** a viewer asks for 1,000 rows of its history
- **THEN** the viewer gets `no-memory` for that request and stays attached, the program runs on, and the same request is answered when the engine has memory again

#### Scenario: A screen that is shown gets no memory once

- **GIVEN** a viewer that shows a terminal whose engine answers `no-memory` to the next read of its screen and has memory after it
- **WHEN** the program prints `ready` and then nothing more, and the viewer sends nothing
- **THEN** the viewer gets no `no-memory` and stays attached, it gets a screen with `ready` 1 second after that read, and the program runs on

#### Scenario: The state cannot be read in the trial

- **GIVEN** three terminals, and a new version whose engine answers `no-memory` when it reads the state in its trial
- **WHEN** an app asks for a handover
- **THEN** the request gets `no-memory`, and the old version goes on with the three programs

#### Scenario: The state cannot be written for a handover

- **GIVEN** three terminals, of which the engine of one answers `no-memory` when its state is written
- **WHEN** an app asks for a handover
- **THEN** the request gets `no-memory`, the old version goes on with the three programs, and no state was handed over

#### Scenario: The new version cannot read one state back

- **GIVEN** a handover of three terminals, in which the reading of the second state gets `no-memory`
- **WHEN** the new version serves
- **THEN** the three programs run, the second terminal has a new engine with an empty screen on which its program draws itself again, and the other two have their screens and their histories

### Requirement: A size that a terminal cannot take changes nothing

A `size` with a room outside the limits of the spec `engine` for a terminal that its viewer shows is refused, and so is the change to the room of a viewer for which the engine answers `no-memory`. The viewer whose room it is gets `size refused` with `size-refused`, the terminal keeps its size and its screen, and its program gets no signal. After a `no-memory` the holder tries the room of the viewer that decides again every second until the engine takes it, and sends no further `size refused` for these tries. A `show` with a room outside those limits gets `size-refused` as its answer, and the viewer goes on showing what it showed. A request that starts a program with such a room gets `size-refused` too, and no program is started. The input that made a viewer decide reaches the program also when its size is refused, and that viewer decides from then on.

#### Scenario: The engine has no memory for the viewer that types

- **GIVEN** two viewers of a terminal of 80 columns and 24 rows, of which the first typed last and the second has room for 200 columns and 50 rows, and a system that gives the engine no more memory
- **WHEN** the second one types `a`
- **THEN** it gets `size refused` with `size-refused`, the program reads `a` and gets no signal, and the terminal has 80 columns, 24 rows and the same screen

#### Scenario: The engine has no memory for the viewer that stays

- **GIVEN** the same two viewers and the same system
- **WHEN** the first one leaves
- **THEN** the second one gets `size refused` with `size-refused`, the program gets no signal, and the terminal has 80 columns, 24 rows and the same screen

#### Scenario: The first viewer gets another room after the second one was refused

- **GIVEN** the same two viewers and the same system, and a second viewer that typed `a` and got `size refused`
- **WHEN** the first one sends a `size` of 100 columns and 30 rows, and the engine has memory again 5 seconds later
- **THEN** the first one gets no `size refused`, and the terminal gets 200 columns and 50 rows and never 100 columns

#### Scenario: The engine has memory again after a refusal

- **GIVEN** a viewer that decides the size of a terminal of 80 columns and 24 rows, and that got `size refused` for 200 columns and 50 rows since the engine had no memory
- **WHEN** the viewer sends nothing, and the engine has memory again 5 seconds later
- **THEN** the terminal has 200 columns and 50 rows 1 second after that, its program got one signal of a changed size, and the viewer got one `size refused` in all

#### Scenario: A terminal is asked for with a room outside the limits

- **WHEN** a viewer asks for a terminal of 0 columns
- **THEN** it gets `size-refused`, and no program is started

#### Scenario: The room is outside the limits

- **GIVEN** a terminal of 80 columns and 24 rows, and the viewer that decides its size
- **WHEN** the viewer sends a `size` of 1,001 columns
- **THEN** it gets `size refused` with `size-refused`, the program gets no signal, and the terminal has 80 columns, 24 rows and the same screen

#### Scenario: The room is outside the limits and the terminal is not shown

- **GIVEN** a terminal of 80 columns and 24 rows, and a viewer that does not show it
- **WHEN** the viewer sends a `size` of 1,001 columns for it, and then names a tab `a`
- **THEN** the next messages that it gets are the list with the name `a` and the answer to that request, and the terminal has 80 columns and 24 rows

#### Scenario: The engine has no memory for the size

- **GIVEN** a terminal of 80 columns and 24 rows, and a system that gives the engine no more memory
- **WHEN** the viewer that decides its size sends a `size` of 200 columns and 50 rows
- **THEN** it gets `size refused` with `size-refused`, the program gets no signal, and the terminal has 80 columns, 24 rows and the same screen

#### Scenario: A viewer shows a terminal with a room outside the limits

- **GIVEN** a viewer that shows the first of two terminals
- **WHEN** it sends `show` for the second with a room of 0 rows
- **THEN** it gets `size-refused` with the number of its request, and goes on getting screens of the first

### Requirement: A program gets the colours that a viewer sent last

A program that asks for a colour gets it from the last `colours` that any viewer sent, also after that viewer left and after a handover. Before a viewer sent any, the program gets no reply, as the spec `engine` says.

#### Scenario: A new version took over

- **GIVEN** a viewer that sent the background `#102030`
- **WHEN** a new version takes over, and a program asks for the background before a viewer attached
- **THEN** it gets `#102030`

#### Scenario: No viewer sent colours yet

- **GIVEN** a holder to which no viewer sent `colours`
- **WHEN** a program asks for the background
- **THEN** it gets no reply

#### Scenario: The viewer has left

- **GIVEN** a viewer that sent the background `#102030` and left
- **WHEN** a program asks for the background
- **THEN** it gets `#102030`

#### Scenario: Another viewer sends its colours

- **GIVEN** a viewer that sent the background `#102030`
- **WHEN** a second viewer sends `#ffffff`, and a program asks
- **THEN** it gets `#ffffff`

### Requirement: The end of a program is told with its last output

When a program ends by itself, the holder takes the output that is left, for 200 ms at most after the end, and then gives the terminal the state `ended` with the status, or with the signal that ended it.

#### Scenario: A short program prints and ends

- **WHEN** a terminal is started with a command that prints `hello` and ends at once, 100 times
- **THEN** each of the 100 terminals shows `hello`, and has the state `ended` with the status 0

#### Scenario: A program ends with a status

- **WHEN** the program of a terminal ends with the status 3
- **THEN** each viewer gets the state `ended` with 3

#### Scenario: A program is ended by a signal

- **WHEN** the program of a terminal is ended with SIGKILL from outside
- **THEN** each viewer gets the state `ended` with the signal 9

#### Scenario: A background program keeps the terminal open

- **GIVEN** a shell that started a program in the background which holds the terminal open and prints without end
- **WHEN** the shell ends
- **THEN** the terminal has the state `ended` within 1 second, its screen holds nothing that was printed later than 200 ms after the end, and its pseudo-terminal is given back

### Requirement: The engine is told that its program ended

After the last output of a program that ended was taken, and before the terminal gets the state `ended`, the holder tells the engine that the program ended. Which status records go then, and which modes the engine puts back, is in the spec `engine`.

#### Scenario: An agent is killed at work

- **GIVEN** an agent that reported `working` and asked for every motion of the mouse
- **WHEN** it is ended with SIGKILL
- **THEN** the message with the state `ended` holds no record that is `working`, and the last screen says that the program asks for no report of the mouse

#### Scenario: The last output is a report

- **WHEN** a program prints a report with the state `working` as its last output and ends at once
- **THEN** the message with the state `ended` holds no record that is `working`

### Requirement: An ended terminal keeps its screen

A terminal in the state `ended` keeps its screen and its history, and gives back its pseudo-terminal, until it is closed or started again.

#### Scenario: A viewer looks at an ended terminal

- **GIVEN** a program that printed an error and ended
- **WHEN** a viewer attaches and shows the terminal
- **THEN** it gets the screen with the error, and can read the history
- **AND** the holder has no descriptor of the pseudo-terminal of that program

### Requirement: A terminal that is started again begins empty

An ended terminal that is started again runs in the same folder what the spec `tabs` names, with an empty screen and an empty history.

#### Scenario: It is started again

- **GIVEN** a tab with the session `s1` and the resume command `agent --resume {session}`, whose agent ended with the status 1
- **WHEN** a viewer sends `start` for its agent terminal
- **THEN** `agent --resume s1` runs in the same folder, as the spec `tabs` says, the state is `running`, and nothing of the program before is on the screen or in the history

### Requirement: A closed terminal is gone for every viewer at once

On a close the terminal is gone for every viewer at once, also while its program still runs.

#### Scenario: The program goes on for a while

- **GIVEN** two viewers, and a tab whose program ignores SIGHUP
- **WHEN** one of them closes the tab
- **THEN** both get the list without it before the program has ended, and a request for its terminal gets `terminal-unknown`

### Requirement: Closing a terminal ends its program

On a close the holder sends SIGHUP and then SIGCONT to the process group of the program that it started and to the group in the foreground, and SIGKILL to the same two when the program has not ended 5 seconds later. The group in the foreground gets this SIGKILL also when the program that the holder started has ended and a process of the group has not. The holder goes on reading the output, and keeps the pseudo-terminal open until the program that it started has ended.

#### Scenario: The command in the foreground ignores the hang-up

- **GIVEN** a shell that ends at a hang-up, in whose foreground a program runs that ignores SIGHUP
- **WHEN** the terminal is closed
- **THEN** the shell has ended within 1 second, and the program has ended by SIGKILL 6 seconds after the close

#### Scenario: Both groups ignore the hang-up

- **GIVEN** a shell that ignores SIGHUP, in whose foreground a program runs that ignores it too
- **WHEN** the terminal is closed
- **THEN** both run 4 seconds later, and both have ended by SIGKILL 6 seconds after the close

#### Scenario: The program that the holder started is stopped

- **GIVEN** a shell that writes a line to a file when it gets SIGHUP and then ends, and that was stopped with SIGSTOP from outside
- **WHEN** its terminal is closed
- **THEN** the shell has written the line and ended within 1 second, and not by SIGKILL

#### Scenario: The program ends at the hang-up

- **WHEN** a terminal with a shell in which `sleep 1000` runs is closed
- **THEN** the shell and `sleep` have ended within 1 second, and the holder has no child and no descriptor of them left

#### Scenario: The program ignores the hang-up

- **GIVEN** a program that ignores SIGHUP
- **WHEN** its terminal is closed
- **THEN** it has ended by SIGKILL 6 seconds later

#### Scenario: The program is stopped

- **GIVEN** a program that was stopped with Ctrl-Z, and a shell that waits
- **WHEN** the terminal is closed
- **THEN** both have ended 6 seconds later

#### Scenario: The program has much left to print

- **GIVEN** a program that prints 1 MB when it gets SIGHUP and then ends
- **WHEN** its terminal is closed
- **THEN** it ends by itself with its own status, and not by SIGKILL

### Requirement: A terminal that is closed while it starts leaves no shell

A close that comes before the shell has read its startup files ends the shell as any other close does. The request that asked for the start gets `terminal-unknown`.

#### Scenario: Another viewer closes the tab during a start

- **GIVEN** a tab whose agent terminal is `not-started`, and a viewer that sent `start` for it and waits for the answer
- **WHEN** another viewer closes the tab before the program runs
- **THEN** the first viewer gets `terminal-unknown` with the number of its request, and no program of the tab runs

#### Scenario: Terminals are closed as soon as they are asked for

- **WHEN** 320 terminals are started one after the other, and each is closed 0 to 50 ms after its start
- **THEN** 6 seconds after the last close no process of any of them runs, and the holder has as many descriptors as before

### Requirement: A program that left its terminal is not looked for

The holder ends what the requirement on closing names and no more. A program that the user put in the background and that ignores the hang-up, or that made a session of its own, goes on after the close.

#### Scenario: A server was detached

- **GIVEN** a program started with `nohup` in the background of a shell, and one that the shell started and that made a session of its own
- **WHEN** the terminal is closed
- **THEN** the shell has ended, and both programs run on

### Requirement: A holder has 128 terminals at most

The holder has at most 128 pseudo-terminals, those that are being closed counted. A start above it fails with `no-terminal`, and so does one for which the system has no pseudo-terminal or no process left. On macOS the first is a number for all programs of the computer together. The terminals that run are not touched.

#### Scenario: One more than the limit is started

- **GIVEN** 64 tabs with a drawer each, whose 128 terminals run
- **WHEN** a viewer opens another tab
- **THEN** it gets `too-many-tabs`, and the 128 run on

#### Scenario: One of them is being closed

- **GIVEN** 128 terminals, of which one was closed and has a program that ignores the hang-up
- **WHEN** a viewer starts another one before that program has ended, and once more after it
- **THEN** it gets `no-terminal` for the first, and the second runs

#### Scenario: The system has none left

- **GIVEN** other programs that took each pseudo-terminal of the system, or each process that the user may have
- **WHEN** a viewer starts a terminal
- **THEN** it gets `no-terminal`, and can start one after those programs gave them back

### Requirement: The holder raises its limit of open files

When it starts, the holder raises its limit of open files, so that 128 terminals and 88 connections fit.

#### Scenario: The holder is started with a low limit

- **GIVEN** a holder that is started with a limit of 256 open files
- **WHEN** 128 terminals are started, 16 viewers attach, 64 processes connect without a first message, and 8 connect to the socket for acts
- **THEN** each terminal and each viewer is served, and each of the 72 other connections is open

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

### Requirement: A new version takes over while the programs run

When a viewer asks for it, the holder gives its place to the new version of the holder that lies ready beside it. The new version goes on in the process of the old one, so that it stays the parent of each program. Each program goes on with the same process number, and gets no signal and no byte because of the handover. The new version has each terminal with its screen, its history, its modes, its size, its sequence numbers, the input that waits, a sequence of bytes that had only partly arrived, and everything else that the old one held of a terminal and of a tab in memory, such as the title, the status records and the secret of an agent. It has the colours that a viewer sent last, and it learns the status of each program that ends later. A handover leaves no descriptor open that the holder does not use.

#### Scenario: A handover with programs at work

- **GIVEN** 20 terminals, one with a full-screen program, one in the middle of an escape sequence, one with 100 KB of input waiting, and one whose program counts upward without end
- **WHEN** a new version takes over
- **THEN** the holder has the same process number as before, and tells the new version to a viewer that attaches
- **AND** each screen, history and size is the same as before, the sequence is completed by its next byte, the program with the waiting input reads all of it once, and no number of the count is missing or doubled

#### Scenario: A quiet program in a handover

- **GIVEN** a program that asked for the marking of a paste and for the mouse and then writes each signal and each byte that it gets to a file, and a viewer that has its screen up to a sequence number
- **WHEN** a new version takes over, and the viewer attaches again and shows the terminal since that number
- **THEN** the file has no new entry, and the viewer gets a screen without a row, with both modes

#### Scenario: An agent waits for the person during a handover

- **GIVEN** an agent that set a title and reported `blocked`
- **WHEN** a new version takes over, and a viewer attaches
- **THEN** the viewer gets that title and that record

#### Scenario: An agent reports its session after a handover

- **GIVEN** an agent that was started before the handover
- **WHEN** it reports its session after it with the secret that it was given
- **THEN** it gets `accepted`, and the tab has that session

#### Scenario: A program ends during the handover

- **GIVEN** a program that ends with the status 3 while neither version reads
- **WHEN** the new version has taken over
- **THEN** each viewer gets the state `ended` with 3, and its last output is on the screen

#### Scenario: A program ends after the handover

- **WHEN** a program ends with the status 4 one minute after the handover
- **THEN** each viewer gets the state `ended` with 4

#### Scenario: Versions take over ten times

- **WHEN** ten handovers follow each other with 20 terminals open
- **THEN** the holder has as many descriptors and as many children after the tenth as after the first

### Requirement: A new version is tried before it takes over

Before the holder gives up its place, the new version reads the whole state of the holder in a trial, in a process of its own that touches no terminal. The holder gives up its place only after that trial succeeded. In every other case the old version goes on with each program, each screen and each viewer, and the viewer that asked gets the reason. The holder takes the version that lies ready in its folder, which only the user may enter, and does not check who made it.

#### Scenario: A trial that fails touches nothing

- **GIVEN** a program that counts upward without end, one that writes each signal and each byte that it gets to a file, a viewer that shows both, and a new version that ends by a signal in its trial
- **WHEN** another process asks for a handover
- **THEN** the viewer stays attached and gets the count without a gap, and the file has no new entry

#### Scenario: Another program of the user put the new version there

- **GIVEN** a version of the holder that was built and put in its place by a program of the user, and that reads the state
- **WHEN** a handover is asked for
- **THEN** that version takes over

#### Scenario: No new version lies ready

- **WHEN** a viewer asks for a handover and no new version is there, or the file cannot be run
- **THEN** it gets `new-version-missing`, and the old version goes on

#### Scenario: The new version cannot read the state

- **GIVEN** a new version that does not know the form of the state
- **WHEN** a viewer asks for a handover
- **THEN** it gets `state-not-read`, and the old version goes on

#### Scenario: The new version fails in its trial

- **GIVEN** a new version that ends by a signal in its trial
- **WHEN** a viewer asks for a handover
- **THEN** it gets `trial-failed`, no process of the trial is left, and the old version goes on

#### Scenario: The state cannot be written

- **GIVEN** a disk without room
- **WHEN** a viewer asks for a handover
- **THEN** it gets `state-not-written`, and the old version goes on

### Requirement: The system starts no version that was not tried

Until a new version succeeded in its trial, the version that the system starts is the old one.

#### Scenario: The holder is killed after a failed trial

- **GIVEN** a new version that ended by a signal in its trial
- **WHEN** the old version is killed
- **THEN** the system starts the old version again

#### Scenario: The holder is killed before the trial has ended

- **WHEN** the holder is killed while a new version lies ready that was not tried, or while its trial goes on
- **THEN** the system starts the old version again

### Requirement: A new version that ends before it serves loses the programs

When the new version was started in the place of the old one and ends before it takes viewers, each program loses its terminal and gets a hang-up, and nothing brings it back. So it is also when the new version cannot read a part of the state that belongs to no single terminal: it then ends with a status other than 0. The system starts a holder again, which has the tabs from the records, as after any holder that failed.

#### Scenario: The new version ends after its start

- **GIVEN** three tabs with running programs, and a new version that passes its trial and ends by a signal once it was started in the place of the old one
- **WHEN** a handover is asked for
- **THEN** a viewer can attach to a holder within 20 seconds, and gets the three tabs with agent terminals that are `not-started`

#### Scenario: A part of the state that all terminals share is damaged

- **GIVEN** three tabs with running programs, and a state in which the list of the tabs was changed after the trial
- **WHEN** the new version was started in the place of the old one
- **THEN** it ends with a status other than 0, and a viewer that attaches to the next holder gets the three tabs from the records

### Requirement: A new version that cannot be started gives the place back

When the new version cannot be started after its trial, the old version goes on with each program, takes viewers again and logs `new-version-not-started`. The viewer that asked gets `new-version-missing` when its connection was not closed yet. The version that the system starts is then the old one again.

#### Scenario: The old version is killed after it got the place back

- **GIVEN** an old version that goes on because the new one could not be started after its trial
- **WHEN** the old version is killed
- **THEN** the system starts the old version again, and a viewer attaches to it

#### Scenario: The new version cannot be started after its trial

- **GIVEN** a new version whose file is taken away between its trial and its start
- **WHEN** the holder gives up its place
- **THEN** the old version goes on with each program, a viewer that attaches again reaches it, and the log holds `new-version-not-started`

#### Scenario: The new version is gone before a connection was closed

- **GIVEN** a new version whose file is taken away during its trial, which succeeds, and another viewer that is attached
- **WHEN** a viewer asks for a handover
- **THEN** it gets `new-version-missing`, the other viewer stays attached, each program runs on, and the log holds `new-version-not-started`

### Requirement: A handover does not begin during a start or another handover

While a program is being started, the program of a closed terminal has not ended, or another handover goes on, a request for a handover gets `busy` and changes nothing.

#### Scenario: A closed program has not ended

- **GIVEN** a tab that was closed 1 second ago and whose program ignores the hang-up
- **WHEN** a viewer asks for a handover, and once more after that program has ended
- **THEN** it gets `busy` for the first, the program is ended by SIGKILL 5 seconds after the close, and the new version takes over at the second

#### Scenario: A terminal is being started

- **WHEN** a viewer asks for a handover while a program is being started or while another handover goes on
- **THEN** it gets `busy`, and nothing changes

### Requirement: A handover has a longest time

Writing the state and the trial take at most 10 seconds together, in which the output of the programs waits. When the time is over, the viewer that asked gets `handover-timed-out`, and the old version goes on as after a failed trial, reads the output that waited, and tries no handover until a viewer asks again. The size of the state has no limit of its own: it is at most the sum of the ceilings that the spec `engine` gives for the terminals and of the input that waits for their programs. The new version, once it was started in the place of the old one, reads the screens for at most 10 seconds. A screen that it has not read by then is lost, as the requirement on a lost screen says.

#### Scenario: The state is large

- **GIVEN** terminals whose state takes 1 GiB, and which is written and tried in less than 10 seconds
- **WHEN** a viewer asks for a handover
- **THEN** the new version takes over

#### Scenario: Nobody asks again

- **GIVEN** a handover that ended with `handover-timed-out`, and the new version that still lies ready
- **WHEN** 10 minutes pass in which no viewer asks for a handover
- **THEN** no trial was started, and the old version still runs

#### Scenario: The new version reads slowly after its start

- **GIVEN** three terminals, and a new version that passes its trial and needs longer than 10 seconds for the screen of the third one after it was started
- **WHEN** a handover is asked for
- **THEN** a viewer attaches within 15 seconds after the old version gave up its place, the three programs run on, and the third terminal has begun with an empty screen

#### Scenario: The time is over while the state is written

- **GIVEN** terminals whose state takes longer than 10 seconds to write
- **WHEN** a viewer asks for a handover
- **THEN** it gets `handover-timed-out`, no trial is started, and the old version goes on

#### Scenario: The time is over in the trial

- **GIVEN** a new version that does not answer in its trial, and a program that counts upward without end
- **WHEN** a viewer asks for a handover
- **THEN** it gets `handover-timed-out` 10 seconds after the holder stopped reading the output, and no process of the trial is left
- **AND** the count goes on in the old version without a gap

### Requirement: A screen that is lost in a handover does not take its program

When the new version, after it has taken over, cannot read the screen of one terminal, that terminal begins with an empty screen and an empty history, and its program is made to draw itself again. The other terminals keep theirs.

#### Scenario: The state of one terminal is damaged

- **GIVEN** a state in which the part of one of three terminals was changed after the trial
- **WHEN** the new version has taken over
- **THEN** the three programs run on, two terminals have their screen and their history as before, and the third program got a signal of a changed size
- **AND** the third terminal has nothing on its screen and in its history but what its program printed after the handover

### Requirement: No key is lost or doubled in a handover

Before the holder gives up its place, it closes each viewer with `handed-over` and the count of the messages of that viewer that it has handled after the first one. The answers to the requests among them go out before that `closing`, for which the holder waits 2 seconds at most. A request among them whose answer did not come by the `closing` gets none: the viewer gives it up then, and learns what holds from the lists that it gets as it attaches again. A viewer attaches again and sends each message after that count once more, but in place of each `show`, `looking`, `size`, `taken` and `colours` among them it sends its present state.

#### Scenario: Somebody types during the handover

- **GIVEN** a viewer that sends the numbers from 1 to 10,000 to a program, one message each
- **WHEN** a handover happens in between, and the viewer attaches again and goes on after the count
- **THEN** the program reads each number once and in order

#### Scenario: The viewer changed what it shows during the handover

- **GIVEN** a viewer that after the last message that the holder handled sent `colours`, a `show` of a first terminal, a `size` and a `taken` for it, `looking` with its tab, and `a` as input, and then a `show` of a second terminal, `looking` with that tab, and `b` as input
- **WHEN** the new version has taken over, and the viewer attaches again
- **THEN** the viewer sends `a` and `b` once each and in this order, a `show` of the second terminal alone, `looking` with the second tab alone, and its present colours
- **AND** it sends no `show`, no `size` and no `taken` for the first terminal

#### Scenario: Requests were on their way at the handover

- **GIVEN** a viewer that after the last message that the holder handled sent a `name` that names a tab `b`, and a `read history` of 10 rows
- **WHEN** the new version has taken over, and the viewer attaches again
- **THEN** the viewer sends the `name` and the `read history` once each and in this order, gets one answer to each, and the tab has the name `b`

#### Scenario: Answers still wait at the handover

- **GIVEN** a viewer that reads nothing, for which 2 MiB wait, and whose three `name` requests were handled behind them
- **WHEN** an app asks for a handover, and the viewer takes all that comes within 1 second after the new version passed its trial
- **THEN** the viewer gets the three answers and after them `closing` with `handed-over`, whose count holds the three requests

#### Scenario: An answer did not come by the closing

- **GIVEN** a viewer that reads nothing, for which 2 MiB wait, and whose `name` request, which names a tab `b`, was handled behind them
- **WHEN** an app asks for a handover, the viewer reads on 2.5 seconds after the new version passed its trial, and attaches again
- **THEN** it gets `closing` with `handed-over`, whose count holds the request, and no answer to the request
- **AND** it does not send the `name` again and waits for no answer to it, and the list that it gets has the tab with the name `b`

#### Scenario: Two viewers are attached at the handover

- **GIVEN** two viewers, of which one has sent 3 messages that the holder handled, and the other 5
- **WHEN** a new version takes over
- **THEN** the first gets `closing` with `handed-over` and 3, and the second `closing` with `handed-over` and 5

### Requirement: Both sockets take connections through a handover

Both sockets take connections through the whole handover, and a connection that is made meanwhile waits for the new version.

#### Scenario: A viewer connects in between

- **WHEN** a process connects to each socket after the old version gave up its place and before the new one reads
- **THEN** no connection is refused, and the new version answers a first message on the one and an act on trust on the other

#### Scenario: Another program tries to take a socket

- **GIVEN** another program that tries to bind the path of each socket without end
- **WHEN** a handover happens
- **THEN** it never succeeds

### Requirement: The app brings the newer holder

An app that carries a newer version of the holder than the one that runs puts it ready and asks for a handover when it attaches. When that is refused and a version of the protocol is common, the app attaches to the old version. When none is common, the app gets `version-not-common`, the holder and each program run on, and the app asks for the handover again when the person tries again. After `busy` the app asks again every 10 seconds until it gets another answer. An app with the same or an older version changes nothing.

#### Scenario: The handover is refused and no version is common

- **GIVEN** a new version that fails in its trial, and an app that speaks no version of the protocol that the holder speaks
- **WHEN** the app is opened, and the person tries again after a new version was put ready that passes its trial
- **THEN** the app gets `version-not-common` at first while each program runs on, and then shows the terminals of the new version

#### Scenario: The holder is busy when the app is opened

- **GIVEN** an app that carries a newer version, and a program that is being started when the app is opened
- **WHEN** the request for the handover gets `busy`, and the start ends 5 seconds later
- **THEN** the app is attached to the old version meanwhile, and the new version has taken over within 20 seconds, without an act of a person

#### Scenario: The app was updated

- **GIVEN** a running holder of the version 1.0 with programs
- **WHEN** an app that carries 1.1 is opened
- **THEN** the holder has the version 1.1, and each program runs on

#### Scenario: The handover is refused

- **GIVEN** a new version that fails in its trial, and a protocol version that both speak
- **WHEN** the app is opened
- **THEN** it is attached to the old version and shows the terminals

#### Scenario: An app without a newer version is opened

- **GIVEN** a running holder of the version 1.1
- **WHEN** an app that carries 1.0, or one that carries 1.1, is opened
- **THEN** the holder still has 1.1, also after its next start

### Requirement: Another device can attach and nothing else

A first message with `take-over` or `report` that came through the carrier of the spec `remote` gets `only-on-this-computer`.

#### Scenario: Another device asks for a handover or reports a session

- **WHEN** one process on another device sends a first message with `take-over`, and another one with `report`
- **THEN** each gets `only-on-this-computer`, no trial is started, and no session changes

### Requirement: A change of the tabs is on disk before its answer

The holder answers a request that changed what the spec `tabs` records after the change is on disk, so that it is there also after a loss of power.

#### Scenario: The holder is killed after an answer

- **WHEN** a tab is closed, and the holder is ended with SIGKILL, or the computer loses its power, as soon as the answer has come
- **THEN** the next holder does not have the tab

### Requirement: A change without a request is on disk within a second

A recorded change that no viewer asked for, such as a title, a reported session, a prompt or a told text, is on disk 1 second later at most.

#### Scenario: The holder is killed after a title

- **WHEN** an agent sets a title that becomes the name of its tab, and the holder is ended with SIGKILL 1 second later
- **THEN** the next holder has the tab with that name

#### Scenario: The holder is killed after a session

- **WHEN** an agent reports the session `s1`, and the holder is ended with SIGKILL 1 second later
- **THEN** the next holder has the tab with the session `s1`

#### Scenario: The holder is killed after a prompt

- **WHEN** an agent whose tab has no texts reports the prompt `로그인을 고쳐 줘` in the folder `/work/fix-login`, and the holder is ended with SIGKILL 1 second later
- **THEN** the next holder has the tab with the texts `로그인을 고쳐 줘` and `fix-login`

#### Scenario: The holder is killed after a telling

- **WHEN** a program tells the texts `로그인 고치기` and `fix-login` of its tab, and the holder is ended with SIGKILL 1 second later
- **THEN** the next holder has the tab with these two texts

### Requirement: A write that is broken off changes no record

A write that is broken off leaves the records as they were before it.

#### Scenario: The holder is killed during a write

- **WHEN** the holder is ended with SIGKILL at 100 chosen moments while tabs are being changed
- **THEN** each next holder has the tabs as they were after one of the changes, and never a part of them

### Requirement: Records that cannot be saved are told

When the records cannot be written, or a write has not returned after 1 second, the tabs go on in memory, the request is answered, and every viewer gets `records` with `not-saved`. A viewer that attaches meanwhile gets `not-saved` too. The holder tries again every 10 seconds, and at once for a request that comes meanwhile, which is answered without waiting for the disk. One write of the records is under way at a time: while one has not returned, no other begins, and when it returns the holder writes at once what changed since it began. Every viewer gets `saved` when the disk holds the present tabs. When the holder ends while its viewers have `not-saved`, the next one has the records of the last write that succeeded, and what was opened, closed or changed since that write is lost.

#### Scenario: A viewer attaches while the records cannot be saved

- **GIVEN** a disk without room, and records that could not be written while another viewer was attached that has left since
- **WHEN** a viewer attaches
- **THEN** it gets `not-saved`

#### Scenario: A write does not return

- **GIVEN** a disk on which a write does not return
- **WHEN** a viewer names a tab
- **THEN** it gets the list with the name and `accepted` within 2 seconds, and `not-saved`

#### Scenario: A tab changes while a write is under way

- **GIVEN** a disk on which the write that a viewer began with the name `a` for a tab returns after 5 seconds
- **WHEN** the viewer names the tab `b` 2 seconds after it named it `a`
- **THEN** a write with the name `b` begins when the first one returned and not before, the viewer gets `saved` after the second one returned and not before, and the records on disk have the name `b`

#### Scenario: The holder ends while the records cannot be saved

- **GIVEN** the tabs `a` and `b` in the records on disk, and a disk that takes no write since
- **WHEN** a viewer closes `b`, opens `c` and gets `not-saved`, and the holder is ended with SIGKILL before a write succeeded
- **THEN** the next holder has the tabs `a` and `b`, and not `c`

#### Scenario: A request comes between two tries

- **GIVEN** a write of the records that failed 3 seconds ago, viewers that got `not-saved`, and a disk that takes writes again since
- **WHEN** a viewer names a tab
- **THEN** it gets `accepted` before the write that this begins has returned, and every viewer gets `saved` once it has, without waiting for the next of the tries

#### Scenario: The disk is full for a while

- **GIVEN** a disk without room, or one on which a write does not return
- **WHEN** a tab is opened, and 30 seconds later the disk takes writes again
- **THEN** the tab works from the start, the viewers get `not-saved`, and within 10 seconds after the disk takes writes they get `saved`

### Requirement: Records that cannot be read are kept aside

When the records on disk are damaged, were written by a version whose form the holder does not know, or cannot be read since the system refuses it, the holder keeps the file under another name that no file has, begins without tabs, and tells `records` with `set-aside` and that name to each viewer that attaches until the holder ends. When it cannot give the file another name, it writes nothing over it, and the records count as not saved. It tries again to give the file another name before each write of the records, and tells `set-aside` once that succeeded. While the read of the records has not returned, the holder takes no viewer, so that no write goes over records that were not read. A program that outlived a failed holder is known by the records alone: when they cannot be read, it is not ended and belongs to no tab.

#### Scenario: The read of the records does not return

- **GIVEN** a disk on which the read of the records does not return, and a holder that the system started
- **WHEN** the app is opened, and the disk answers 20 seconds later
- **THEN** the app gets `holder-not-started` 5 seconds after it was opened, the file has the same bytes as before, and a viewer that attaches after the disk answered gets the tabs of the records

#### Scenario: The system refuses to read the records

- **GIVEN** a whole file of the records that the holder may not read
- **WHEN** the holder starts, a viewer attaches and opens a tab
- **THEN** the viewer gets `set-aside` with the name of the file, and that file has the same bytes as before

#### Scenario: The file can be neither read nor given another name

- **GIVEN** a file of the records that the holder may neither read nor rename
- **WHEN** the holder starts, a viewer attaches and opens a tab
- **THEN** the tab works, the viewer gets `not-saved`, and the file has the same bytes as before

#### Scenario: The file can be given another name later

- **GIVEN** the holder, the viewer and the tab of the scenario before
- **WHEN** the holder may rename the file from now on, and the next try to write the records comes
- **THEN** the viewer gets `set-aside` with the new name of the file and `saved`, the file has the same bytes under that name, and the records on disk have the tab

#### Scenario: A file was set aside before

- **GIVEN** a file that an earlier holder set aside
- **WHEN** a holder sets records aside once more
- **THEN** both files are there, each with the bytes that it had

#### Scenario: A second viewer attaches later

- **GIVEN** a holder that set the records aside and told it to a viewer
- **WHEN** another viewer attaches 10 minutes later
- **THEN** it gets `set-aside` with the same name

#### Scenario: The records are damaged or of an unknown form

- **GIVEN** a file of the records that is cut in the middle, or one with the form of a later version
- **WHEN** the holder starts and a viewer attaches
- **THEN** the viewer gets an empty list and `set-aside` with the name of the file, and that file has the same bytes as before

### Requirement: A restart of the computer leaves the tabs and not the programs

After a restart of the computer, a logout or a failure of the holder, the next holder has each tab as the spec `tabs` records it, with its agent terminal in the state `not-started` and without a screen or a history. It starts no program until a viewer asks for it.

#### Scenario: The holder ended with programs at work

- **GIVEN** three tabs with running programs
- **WHEN** the computer is restarted or the user logs out, and the user logs in without opening the app, or the holder is killed and started again by the system
- **THEN** a viewer that attaches gets the three tabs in their order, with their numbers, their names and their folders, whose agent terminals are `not-started` and have no row of before, and no program of them runs

#### Scenario: A viewer starts the program again

- **GIVEN** the state after the scenario before
- **WHEN** a viewer sends `start` for the terminal of a tab
- **THEN** the program that the spec `tabs` names runs in the folder of the tab

### Requirement: What a terminal showed is not kept on disk

The holder leaves no screen, no history and no input in a file, also not after a handover that failed at any point. What an agent reports of a prompt is no input of a terminal: the holder saves what the spec `tabs` keeps of it as a text of the tab, and nothing more of it.

#### Scenario: A secret was on the screen

- **GIVEN** a terminal whose screen, history and waiting input hold the word `s3cr3t-7f`
- **WHEN** a handover succeeds, another one fails in its trial, and the holder is then killed
- **THEN** no file in the folders of hanji and in the temporary folder of the user holds that word

#### Scenario: A handover is broken off at another point

- **GIVEN** the same terminal
- **WHEN** a handover fails since the disk is full, one runs out of time, one ends since the new version cannot be started, and the holder is killed while it writes the state of a further one
- **THEN** after each of them no file in those folders holds that word

#### Scenario: A command and the folder of a prompt hold a word

- **WHEN** an agent reports the prompt `/login s3cr3t-7f` with the folder `/work/s3cr3t-7f/shop`
- **THEN** no file in those folders holds that word 2 seconds later

#### Scenario: A prompt goes on after what is kept of it

- **WHEN** an agent reports a prompt whose first line has 100 letters and then the word `s3cr3t-7f`, and whose second line holds that word, and then a further prompt of the same session that holds it
- **THEN** no file in those folders holds that word 2 seconds later

### Requirement: `hanji-holder tell` tells the texts of a tab

`hanji-holder tell` reads one JSON object from its standard input and tells the holder of the computer the texts that it holds: `asked`, the asked text, and `place`, the place text of the spec `tabs`. A name that the object lacks is not told, and every other name of it is ignored. The secret is the value of `HANJI_AGENT_SECRET` in the environment of the command. The command ends with 0 when the holder accepted the telling. It ends with 1 and one sentence in the standard error output, and tells nothing, when the variable is not set, when the input is no JSON object, and when one of the two is no string, and it ends in the same way when the holder refused the telling or cannot be reached.

#### Scenario: No holder runs when a hook tells

- **GIVEN** a program that has the secret of an agent terminal, and no holder that runs
- **WHEN** it runs `hanji-holder tell` with the input `{"asked": "로그인 고치기"}`
- **THEN** the command ends with 1 and one sentence in the standard error output

#### Scenario: A hook tells both texts

- **GIVEN** a program in an agent terminal
- **WHEN** it runs `hanji-holder tell` with the input `{"asked": "로그인 고치기", "place": "fix-login"}`
- **THEN** the command ends with 0, and the tab of that terminal has the two texts

#### Scenario: The input names one text

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** a program in its agent terminal runs the command with the input `{"place": "shop", "note": "a"}`
- **THEN** the command ends with 0, and the texts are `로그인 고치기` and `shop`

#### Scenario: The input names no text

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** a program in its agent terminal runs the command with the input `{}`
- **THEN** the command ends with 0, and the texts are as before

#### Scenario: The command runs outside an agent terminal

- **WHEN** the command runs in a drawer, in whose environment `HANJI_AGENT_SECRET` is not set
- **THEN** it says in the standard error output that the variable is not set and ends with 1, and the texts of no tab change

#### Scenario: The input is something else

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** a program in its agent terminal runs the command with, one at a time, no input, the input `로그인`, the input `["a"]`, the input `{"asked": 3}` and the input `{"asked": "a", "place": ["b"]}`
- **THEN** the command writes a sentence to the standard error output and ends with 1 each time, and both texts are as before

#### Scenario: The holder refuses the telling

- **WHEN** the command runs with a value of `HANJI_AGENT_SECRET` that belongs to no agent terminal
- **THEN** it writes a sentence to the standard error output and ends with 1

### Requirement: `hanji-holder report` reports a prompt with its session

`hanji-holder report` reads one JSON object from its standard input, as a hook of Claude Code gets it, and reports its `session_id` with the secret of `HANJI_AGENT_SECRET`. When the object holds `prompt`, the report holds the prompt and, when the object holds `cwd` too, that folder, or the home folder of the user where the option `--home` puts it in the place of that folder. Without `prompt` it holds the session alone, and when the `source` of the object is `startup` or `clear`, it says that the conversation of the session holds nothing yet.

#### Scenario: The input of a hook for a prompt

- **GIVEN** a tab without a given name
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s1", "cwd": "/work/fix-login", "hook_event_name": "UserPromptSubmit", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the session of the tab is `s1`, its name `로그인을 고쳐 줘` and its place text `fix-login`

#### Scenario: The input of a hook for the start of a session

- **GIVEN** a tab with the texts `로그인을 고쳐 줘` and `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s2", "cwd": "/work/shop", "hook_event_name": "SessionStart"}`
- **THEN** the session of the tab is `s2`, and its texts are as before

#### Scenario: The input of a hook for a conversation that begins

- **GIVEN** a tab with the session `s1` and the texts `로그인을 고쳐 줘` and `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s2", "hook_event_name": "SessionStart", "source": "clear"}`, or with the `source` `startup`
- **THEN** the conversation of the tab holds nothing yet, as the spec `tabs` says of such a report, and its texts are as before

#### Scenario: The input of a hook for a conversation that goes on

- **GIVEN** a tab with the session `s1`
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s2", "hook_event_name": "SessionStart", "source": "resume"}`, or with the `source` `compact`
- **THEN** the session of the tab is `s2`

#### Scenario: A prompt without a folder

- **GIVEN** a tab with the place text `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s2", "prompt": "결제를 고쳐 줘"}`
- **THEN** the asked text is `결제를 고쳐 줘`, and the place text is `fix-login`

### Requirement: A text of any length can be told

`hanji-holder tell` and `hanji-holder report` send of a prompt, of a told text and of a folder no more than what the spec `tabs` keeps of it needs, so that a long one never passes the limit of a message.

#### Scenario: A prompt is longer than a message

- **WHEN** a program in an agent terminal reports the session `s1` with a prompt of 2 MiB that begins with 200 letters `a`
- **THEN** the report is accepted, the session of the tab is `s1`, and its asked text is 80 letters `a`

#### Scenario: A told text is longer than a message

- **WHEN** a program in an agent terminal tells an asked text of 2 MiB of the letter `a` and a place text of 2 MiB of the letter `b`
- **THEN** the command ends with 0, and the texts are 80 letters `a` and 80 letters `b`

#### Scenario: A folder is longer than a message

- **WHEN** a program in an agent terminal reports the session `s1` with the prompt `로그인을 고쳐 줘` and a folder of 2 MiB whose last part is 200 letters `c`
- **THEN** the report is accepted, and the place text of the tab is 80 letters `c`

### Requirement: A report says nothing to the agent that made it

`hanji-holder report` and `hanji-holder tell` write nothing to their standard output, and end with 0 or 1 and with no other status, whatever they read and whatever the holder answers. Each ends within 10 seconds, also when the holder takes its connection and does not answer. An agent that runs them as a hook therefore gets no text from them and is not held back from its prompt for longer than that.

#### Scenario: The holder takes the connection and does not answer

- **GIVEN** a process in the place of the holder that takes each connection and sends nothing
- **WHEN** each of the two commands runs with the secret of an agent terminal and an input that a holder would accept
- **THEN** each ends with 1 within 10 seconds, and its standard output is empty

#### Scenario: A report and a telling are accepted

- **WHEN** each of the two commands runs in an agent terminal with an input that the holder accepts
- **THEN** its standard output is empty, and it ends with 0

#### Scenario: A report and a telling fail

- **WHEN** each of the two commands runs with an input that is no JSON, without `HANJI_AGENT_SECRET`, with a secret that no agent terminal has, and while no holder runs
- **THEN** its standard output is empty each time, and it ends with 1

### Requirement: A telling that the rules refuse gets one name

A `tell` that the spec `tabs` refuses gets `tell-refused`, with the number of its request.

#### Scenario: A wrong secret

- **WHEN** a process that connected with `report` sends a `tell` with a secret that no agent terminal has
- **THEN** it gets `tell-refused` with the number of its request, and no tab changes

### Requirement: The tabs of a version without asked texts are read

A holder takes over from a version that kept no asked text and no place text, and reads the records that such a version left. The tabs that it gets in either way have empty texts and everything else that the version before held of them.

#### Scenario: A handover from such a version

- **GIVEN** a holder of a version that kept no asked text, with a tab named `Fix the login` after the title of its agent, whose program runs
- **WHEN** this version takes over
- **THEN** the program runs on, and the tab has the name `Fix the login`, its session and no asked text and no place text

#### Scenario: Records of such a version

- **GIVEN** records that a version left that kept no asked text, with a tab that a person named `로그인`
- **WHEN** this version starts, and a viewer attaches
- **THEN** the viewer gets the tab with its name, its folder and an empty place text, and no `set-aside`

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

### Requirement: `hanji-holder report` takes the home folder of its caller as that of the user

`hanji-holder report` takes `--home` and a folder after it, the home folder of the shell that runs the command. When the `cwd` of the input is that folder, the report names the home folder of the user of the computer in its place. The two are compared as paths, part by part, so that a separator at the end of one of them makes no difference. No link is followed: a `cwd` that reaches that folder through a link is another `cwd`. Every other `cwd` is reported as it is, also when the word after `--home` is empty, but for the one folder that the spec `windows` adds on Windows. With `--home` as its last word the command reports nothing and ends with 1.

#### Scenario: The agent works in the home folder that is named

- **GIVEN** a tab with the place text `shop` of a prompt, on a computer whose user has the home folder `/Users/person`
- **WHEN** a program in its agent terminal runs `hanji-holder report --home /home/person` with the input `{"session_id": "s1", "cwd": "/home/person", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the command ends with 0, the asked text of the tab is `로그인을 고쳐 줘`, and its place text is empty

#### Scenario: The home folder is named with a separator at its end

- **GIVEN** a tab with the place text `shop` of a prompt
- **WHEN** a program in its agent terminal runs `hanji-holder report --home /home/person/` with the input `{"session_id": "s1", "cwd": "/home/person", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the place text of the tab is empty

#### Scenario: The agent works below the home folder that is named

- **WHEN** a program in the agent terminal of a tab runs `hanji-holder report --home /home/person` with the input `{"session_id": "s1", "cwd": "/home/person/work/fix-login", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the place text of the tab is `fix-login`

#### Scenario: The agent works in the home folder of the computer

- **GIVEN** a tab with the place text `shop` of a prompt, on a computer whose user has the home folder `/Users/person`
- **WHEN** a program in its agent terminal runs `hanji-holder report --home /home/person` with the input `{"session_id": "s1", "cwd": "/Users/person", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the place text of the tab is empty

#### Scenario: The shell has no home folder

- **WHEN** a program in the agent terminal of a tab runs `hanji-holder report` with `--home`, an empty word and the input `{"session_id": "s1", "cwd": "/work/fix-login", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the command ends with 0, and the place text of the tab is `fix-login`

#### Scenario: No word follows the option

- **GIVEN** a tab with the session `s0` and the texts `로그인을 고쳐 줘` and `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs `hanji-holder report --home` with the input `{"session_id": "s1", "cwd": "/work/shop", "prompt": "결제를 고쳐 줘"}`
- **THEN** the command ends with 1, and the session and the texts of the tab are as before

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
