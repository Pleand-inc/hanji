# holder

## ADDED Requirements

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

`hanji-holder report` reads one JSON object from its standard input, as a hook of Claude Code gets it, and reports its `session_id` with the secret of `HANJI_AGENT_SECRET`. When the object holds `prompt`, the report holds the prompt and, when the object holds `cwd` too, that folder. Without `prompt` it holds the session alone.

#### Scenario: The input of a hook for a prompt

- **GIVEN** a tab without a given name
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s1", "cwd": "/work/fix-login", "hook_event_name": "UserPromptSubmit", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the session of the tab is `s1`, its name `로그인을 고쳐 줘` and its place text `fix-login`

#### Scenario: The input of a hook for the start of a session

- **GIVEN** a tab with the texts `로그인을 고쳐 줘` and `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs the command with the input `{"session_id": "s2", "cwd": "/work/shop", "hook_event_name": "SessionStart"}`
- **THEN** the session of the tab is `s2`, and its texts are as before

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

## MODIFIED Requirements

### Requirement: The log holds nothing that was typed or shown

An entry of the log holds no output, no input, no title, no command, no folder and no environment of a program, no name of a tab, no session of an agent, no prompt, no asked text and no place text.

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
| session | A request number, the secret of an agent terminal and the session, and with a prompt that prompt and the folder of the agent, as the spec `tabs` says |
| tell | A request number, the secret of an agent terminal, and the asked text, the place text, both or neither, as the spec `tabs` says |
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

After `report` a connection takes `session`, `tell` and `start report` alone, and after `attach` none of the three. After `take-over` it takes no message: its first message is the request for the handover, and the holder ends the connection with a `closing` that names `handed-over`, or why the old version goes on. A message of another purpose is a faulty one: nothing of it is carried out, and its connection is closed with `message-malformed`.

#### Scenario: A message of the other purpose is sent

- **WHEN** a viewer that attached sends a `session` with the secret of an agent terminal, another one a `tell` with that secret, a third one a `start report` with the secret of a start, and a process that connected to report sends an `input`
- **THEN** no session, no text of a tab and no start changes, no byte of the input reaches a program, and each of the four gets `closing` with `message-malformed`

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
| bell | A terminal |
| clipboard | A terminal that the viewer shows, and the text that its program asked to copy |
| screen | A terminal, a sequence number, the size, which of its two screens it is, the numbering of the rows and, on the main screen, the number of the first row and that of the oldest row that is kept, the cursor, the modes that a viewer needs to write input, the rows that changed, and whether more of the same screen follows |
| history | The request number, the numbering, the rows, the oldest row that is kept, and whether more rows follow |
| answer | The request number, and `accepted`, with the tab for an `open`, or the name of the refusal, with the folder for `folder-missing`, the program for `command-missing` and the work that would stop for `needs-confirmation` |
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
