## RENAMED Requirements

- FROM: `### Requirement: The start command on Windows is claude without the settings of the reports`
- TO: `### Requirement: The start command on Windows is claude with the settings of the reports`

## ADDED Requirements

### Requirement: An agent terminal on Windows has its secret and the path of the holder

On Windows the program of an agent terminal has `HANJI_AGENT_SECRET`, the secret of the spec `holder`, and `HANJI_HOLDER`, the absolute path of the `hanji-holder.exe` that holds the terminal. The secret is drawn anew at each start. The shell of a drawer has neither variable. A value of either in the environment that the system gave to the holder reaches no program.

#### Scenario: An agent terminal prints both

- **WHEN** the command of a tab prints its environment
- **THEN** it holds `HANJI_AGENT_SECRET` with 64 hexadecimal digits, and `HANJI_HOLDER` with the absolute path of the program of the holder

#### Scenario: The secret names the tab of its terminal

- **GIVEN** two tabs
- **WHEN** a program in the agent terminal of the first runs the program that its `HANJI_HOLDER` names with `tell`, with the value of its `HANJI_AGENT_SECRET` and with the input `{"place": "shop"}`
- **THEN** the command ends with 0, the place text of the first tab is `shop`, and the second tab has no place text

#### Scenario: A drawer has neither

- **WHEN** the shell of the drawer of a tab prints its environment
- **THEN** it holds neither `HANJI_AGENT_SECRET` nor `HANJI_HOLDER`

#### Scenario: An agent is started again

- **WHEN** the command of a tab prints its environment, ends and is started again
- **THEN** `HANJI_AGENT_SECRET` has another value than before

#### Scenario: The holder was given the values of another holder

- **GIVEN** a holder in whose environment `HANJI_AGENT_SECRET` is `of-another-holder` and `HANJI_HOLDER` is `C:\another\hanji-holder.exe`
- **WHEN** the command of a tab and the shell of its drawer print their environments
- **THEN** the first holds a secret of 64 hexadecimal digits and the path of the program of its own holder, and the second holds neither variable

### Requirement: hanji-holder.exe has the commands of an agent

`hanji-holder.exe` has the commands `report`, `tell` and `send-text --session <id>` of the spec `holder`. Each reads, sends and writes what that spec says of the command of its name, and ends with the statuses and within the times that it gives it.

#### Scenario: A report of a prompt

- **WHEN** a program in an agent terminal runs the program that its `HANJI_HOLDER` names with `report` and the input `{"session_id": "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98", "cwd": "C:\\work\\fix-login", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the command ends with 0 and writes nothing, the asked text of the tab is `로그인을 고쳐 줘`, and its place text is `fix-login`

#### Scenario: A report of the start of a session

- **GIVEN** a tab with the texts `로그인을 고쳐 줘` and `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs `report` with the input `{"session_id": "0b9e3c11-4a7d-4f02-8c55-9d1e6a2b7f40", "cwd": "C:\\work\\shop", "hook_event_name": "SessionStart"}`
- **THEN** the command ends with 0, the session of the tab is `0b9e3c11-4a7d-4f02-8c55-9d1e6a2b7f40`, and its texts are as before

#### Scenario: A telling

- **WHEN** a program in an agent terminal runs the program that its `HANJI_HOLDER` names with `tell` and the input `{"asked": "로그인 고치기", "place": "shop"}`
- **THEN** the command ends with 0 and writes nothing, and the texts of the tab are `로그인 고치기` and `shop`

#### Scenario: A prompt that is longer than a message

- **WHEN** a program in an agent terminal runs `report` with a session and a prompt of 2 MiB that begins with 200 letters `a`
- **THEN** the command ends with 0, and the asked text of the tab is 80 letters `a`

#### Scenario: A text for a session that was reported

- **GIVEN** a tab whose agent reported the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` and reads its input
- **WHEN** a program that no terminal of hanji started runs `hanji-holder.exe send-text --session 5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` with the input `버튼을 왼쪽으로 옮겨 줘`, without `HANJI_AGENT_SECRET` in its environment
- **THEN** the command ends with 0 and writes nothing, and the program of the agent terminal reads `버튼을 왼쪽으로 옮겨 줘`

#### Scenario: A text for a session that no tab has

- **WHEN** `hanji-holder.exe send-text --session 5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` runs while no tab has that session
- **THEN** it ends with 1, its standard output is empty, and the last word of the one line in its standard error output is `session-unknown`

#### Scenario: A command without its secret

- **WHEN** `report` and `tell` each run with an input that the holder would take and without `HANJI_AGENT_SECRET` in their environment
- **THEN** each ends with 1 and one sentence in its standard error output that names `HANJI_AGENT_SECRET`, and no text of a tab changes

#### Scenario: An input that a command does not take

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported a session and reads its input
- **WHEN** a program in its agent terminal runs `report` with the input `로그인`, `tell` with the input `{"asked": 3}`, `send-text` for that session with the bytes `61 FF 62` as its input, and `send-text` without `--session`
- **THEN** each ends with 1, with one line in its standard error output and nothing in its standard output, the last word of the line of the third is `text-not-read`, and the line of the fourth names `--session`
- **AND** the texts of the tab are as before, and its program reads nothing

#### Scenario: An input that does not end

- **WHEN** `send-text` runs for a session with an input that stays open after `a`
- **THEN** it ends with 1 and `text-not-read` within 10 seconds

#### Scenario: A pipe that does not answer

- **GIVEN** a program that holds the pipe of the folder, takes each connection and answers nothing
- **WHEN** `report`, `tell` and `send-text` each run with an input that the holder would take
- **THEN** each ends with 1 within 10 seconds, and the last word of the line of `send-text` is `holder-not-reached`

#### Scenario: A holder that answers the first message alone

- **GIVEN** a program that holds the pipe of the folder, answers the first message of a connection and then sends nothing
- **WHEN** `send-text` runs for a session with the input `a`
- **THEN** it ends with 1 and `answer-missing`, no earlier than 8 and no later than 10 seconds after its start

#### Scenario: A holder that closes the connection

- **GIVEN** a program that holds the pipe of the folder and answers the first message of a connection with a closing of the reason `version-not-common`
- **WHEN** `send-text` runs for a session with the input `a`
- **THEN** it ends with 1, and the last word of the one line in its standard error output is `version-not-common`

### Requirement: A command of an agent reaches the holder of its folder over the pipe

On Windows each of the three commands reaches the holder over the pipe that the file `holder.pipe` names in the folder that `--folder` names, and in the folder of hanji of the user without `--folder`. Where the folder holds no such file, or the holder that wrote it no longer runs, the command ends as the spec `holder` says of a holder that cannot be reached. A command sends no byte to a pipe whose server is another process than the one that the file names.

#### Scenario: A folder that is named

- **GIVEN** a holder that was started with `--folder` and a folder, and a tab whose agent reads its input
- **WHEN** a program in that agent terminal runs, each with `--folder` and that folder, `report` with a session and the prompt `로그인을 고쳐 줘`, then `tell` with the input `{"place": "shop"}`, and then `send-text` for that session with the input `a`
- **THEN** each ends with 0, the texts of the tab are `로그인을 고쳐 줘` and `shop`, and the program of the agent terminal reads `a`

#### Scenario: The folder of the user

- **GIVEN** a holder that was started without `--folder`, and a tab whose agent reads its input
- **WHEN** a program in that agent terminal runs, each without `--folder`, `report` with a session and the prompt `로그인을 고쳐 줘`, then `tell` with the input `{"place": "shop"}`, and then `send-text` for that session with the input `a`
- **THEN** each ends with 0, the texts of the tab are `로그인을 고쳐 줘` and `shop`, and the program of the agent terminal reads `a`

#### Scenario: No holder runs

- **WHEN** `report`, `tell` and `send-text` each run with `--folder` and a folder that holds no `holder.pipe`, and then with a folder whose `holder.pipe` a holder left that has ended
- **THEN** each ends with 1 and one line in its standard error output, and the last word of the line of `send-text` is `holder-not-reached`

#### Scenario: A pipe of the old name

- **GIVEN** a folder whose holder ended, and another process that listens on a pipe of the name that the holder had
- **WHEN** `report`, `tell` and `send-text` each run with `--folder`, that folder, a secret and an input that a holder would take
- **THEN** each ends with 1 within 10 seconds, and the other process gets no byte

## MODIFIED Requirements

### Requirement: The start command on Windows is claude with the settings of the reports

On Windows the default command of a new tab is `claude` with the argument `--settings` and a JSON text, and the default command that resumes a session is `claude --resume` with the session and the same two arguments. The JSON text gives Claude Code one hook for each of the events `SessionStart` and `UserPromptSubmit`, of the type `command` and without a matcher, so that it runs at each start of a session and at each prompt. The command of both hooks is `"$HANJI_HOLDER" report --folder` and then the folder of hanji of the app, as an absolute path and written as one word in the single quotes of a POSIX shell.

#### Scenario: The default commands

- **WHEN** `hanji-app.exe lines` prints the default configuration on Windows, for a user whose folder of hanji is `C:\Users\person\AppData\Local\hanji`
- **THEN** the line of `new-tab-command` gives `claude`, `--settings` and a JSON text whose hooks of `SessionStart` and of `UserPromptSubmit` are each one entry that holds no `matcher` and the one hook of the type `command` with the command `"$HANJI_HOLDER" report --folder 'C:\Users\person\AppData\Local\hanji'`
- **AND** the line of `new-tab-resume-command` gives `claude`, `--resume`, `{session}` and the same two arguments

#### Scenario: A folder with a quote in its name

- **WHEN** the folder of hanji of the app is `C:\work\it's here`
- **THEN** the command of the hooks is `"$HANJI_HOLDER" report --folder 'C:\work\it'\''s here'`

#### Scenario: A folder that is named from the folder of the app

- **WHEN** `hanji-app.exe` is started in `C:\work` with `--folder` and `data`
- **THEN** the command of the hooks is `"$HANJI_HOLDER" report --folder 'C:\work\data'`

### Requirement: A program of WSL gets the variables that hanji gives

On Windows a program that runs in a distribution of WSL has `COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION` with the values that hanji gives the program of a tab. In an agent terminal it has `HANJI_AGENT_SECRET` and `HANJI_HOLDER` too, the second as the path by which a program of the distribution starts the holder. For that, the `WSLENV` of the program of a terminal names the three, each once, after what the `WSLENV` of the holder holds. One of the three that the `WSLENV` of the holder holds stays as it is written there, with its flags. An entry of `HANJI_AGENT_SECRET` or of `HANJI_HOLDER` in the `WSLENV` of the holder reaches no terminal, and the `WSLENV` of an agent terminal ends with `HANJI_AGENT_SECRET` and `HANJI_HOLDER/p`.

#### Scenario: A holder without the variable

- **WHEN** the holder has no `WSLENV`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p`

#### Scenario: Names of the person

- **WHEN** the `WSLENV` of the holder is `KEPT/p`, and the command of a tab and the shell of its drawer print their `WSLENV`
- **THEN** the first prints `KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p`, and the second `KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: A name that is there

- **WHEN** the `WSLENV` of the holder is `COLORTERM/u:TERM_PROGRAM_VERSION`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `COLORTERM/u:TERM_PROGRAM_VERSION:TERM_PROGRAM:HANJI_AGENT_SECRET:HANJI_HOLDER/p`

#### Scenario: Each of the three with a flag

- **WHEN** the `WSLENV` of the holder is `TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l`, and the command of a tab and the shell of its drawer print their `WSLENV`
- **THEN** the first prints `TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l:HANJI_AGENT_SECRET:HANJI_HOLDER/p`, and the second `TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l`

#### Scenario: A name of an agent terminal that is there

- **WHEN** the `WSLENV` of the holder is `HANJI_HOLDER/w:KEPT:HANJI_AGENT_SECRET/u`, and the command of a tab and the shell of its drawer print their `WSLENV`
- **THEN** the first prints `KEPT:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p`, and the second `KEPT:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: Inside the distribution

- **WHEN** the user has a default distribution, the holder has no `WSLENV`, and the command of a tab is `printenv` with the arguments `COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION`, which runs in the distribution
- **THEN** the screen holds the lines `truecolor` and `hanji` and a line with the version of hanji

#### Scenario: A drawer

- **WHEN** the holder has no `WSLENV`, and the shell of the drawer of a tab prints its `WSLENV`
- **THEN** it prints `COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: The holder is called from inside the distribution

- **WHEN** the user has a default distribution, and the command of a tab, which runs in the distribution, gives the input `{"place": "shop"}` to the program that its `HANJI_HOLDER` names, with the arguments `tell`, `--folder` and the folder of the holder
- **THEN** that command ends with 0, and the place text of the tab is `shop`
