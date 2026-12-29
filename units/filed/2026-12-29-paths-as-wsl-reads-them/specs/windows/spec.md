# windows

## ADDED Requirements

### Requirement: The home folder of a distribution gives no place text

On Windows a prompt that the hook of the default commands reports from inside a distribution of WSL gives an empty place text when the agent works in the home folder that the shell of the hook has there, such as `/home/person`. Another folder of the distribution gives its last part, as the spec `tabs` says.

#### Scenario: The agent works in the home folder of the distribution

- **GIVEN** a user with a default distribution, and a tab with the place text `shop` of a prompt, whose command runs in the distribution
- **WHEN** a shell in that tab runs the command of the hooks for the folder of the holder, with a session, the prompt `로그인을 고쳐 줘` and the value of its `HOME` as the `cwd` of the input
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`, and its place text is empty

#### Scenario: The agent works below the home folder of the distribution

- **GIVEN** a user with a default distribution, and a tab whose command runs in the distribution
- **WHEN** a shell in that tab runs the command of the hooks for the folder of the holder, with a session, the prompt `로그인을 고쳐 줘` and the folder `work/fix-login` of its `HOME` as the `cwd` of the input
- **THEN** the place text of the tab is `fix-login`

### Requirement: The home folder of Windows gives no place text from inside a distribution

On Windows `hanji-holder report` takes one more `cwd` as the home folder of the user: that folder as a distribution names it, which is `/mnt/`, the letter of its drive in lower case, and the rest of its path with `/` for each `\`, such as `/mnt/c/Users/person`. A prompt that is reported from there gives an empty place text, with `--home` and without it. A folder below it gives its last part. In a distribution that mounts the drives elsewhere than under `/mnt/`, the home folder of Windows has another name, and gives its last part.

#### Scenario: The agent works in the home folder of Windows from inside the distribution

- **GIVEN** a user whose home folder of Windows is `C:\Users\person`, with a default distribution, and a tab with the place text `shop` of a prompt, whose command runs in the distribution
- **WHEN** a shell in that tab runs the command of the hooks for the folder of the holder, with a session, the prompt `로그인을 고쳐 줘` and `/mnt/c/Users/person` as the `cwd` of the input, and then with `/mnt/c/Users/person/work`
- **THEN** the place text of the tab is empty after the first report, and `work` after the second

#### Scenario: A report without the home folder of its shell

- **GIVEN** a user whose home folder of Windows is `C:\Users\person`, and a tab with the place text `shop` of a prompt
- **WHEN** a program in its agent terminal runs `hanji-holder report` without `--home`, with a session, the prompt `로그인을 고쳐 줘` and `/mnt/c/Users/person` as the `cwd` of the input
- **THEN** the place text of the tab is empty

### Requirement: The guide on Windows names the program for an agent in WSL

On Windows the `AGENTS.md` that hanji writes holds, besides what the spec `settings` says of it, one line in Korean with the path by which an agent that runs in WSL starts the program: `/mnt/`, the letter of the drive in lower case, and the rest of the path of the program with `/` for each `\`. The path is written as one word in the single quotes of a POSIX shell. For a program that is on no drive, such as one on a share, the guide has no such line. On macOS the guide is as it was.

#### Scenario: A program on a drive

- **WHEN** hanji writes the guide on Windows for the program `C:\Users\person\hanji\hanji-app.exe`
- **THEN** the guide names everything that the scenario "The guide is written" of the spec `settings` names, the commands `lines`, `names` and `check` with that path, and has the one line ``- WSL 안에서는 위의 명령에 있는 프로그램 경로 대신 `'/mnt/c/Users/person/hanji/hanji-app.exe'`를 써 주세요.``

#### Scenario: A folder with a space and a quote in its name

- **WHEN** hanji writes the guide on Windows for the program `D:\my tools\it's here\hanji-app.exe`
- **THEN** the line for WSL names `'/mnt/d/my tools/it'\''s here/hanji-app.exe'`

#### Scenario: A program on a share

- **WHEN** hanji writes the guide on Windows for the program `\\server\share\hanji\hanji-app.exe`
- **THEN** the guide names the three commands with that path, and has no line for WSL

#### Scenario: A guide from before the line for WSL is written anew

- **GIVEN** an `AGENTS.md` that hanji wrote on Windows before it named a path in WSL, and that nobody changed
- **WHEN** the person opens the file of the configuration, or an agent for the settings
- **THEN** `AGENTS.md` has the line for WSL with the path of the program that runs

#### Scenario: The guide on macOS

- **WHEN** hanji writes the guide on macOS
- **THEN** the guide has the text that it had before this requirement, without a line for WSL

## MODIFIED Requirements

### Requirement: The start command on Windows is claude with the settings of the reports

On Windows the default command of a new tab is `claude` with the argument `--settings` and a JSON text, and the default command that resumes a session is `claude --resume` with the session and the same two arguments. The JSON text gives Claude Code one hook for each of the events `SessionStart` and `UserPromptSubmit`, of the type `command` and without a matcher, so that it runs at each start of a session and at each prompt. The command of both hooks is `"$HANJI_HOLDER" report --folder`, then the folder of hanji of the app, as an absolute path and written as one word in the single quotes of a POSIX shell, and then `--home "$HOME"`, with which the shell of the hook names its own home folder.

#### Scenario: The default commands

- **WHEN** `hanji-app.exe lines` prints the default configuration on Windows, for a user whose folder of hanji is `C:\Users\person\AppData\Local\hanji`
- **THEN** the line of `new-tab-command` gives `claude`, `--settings` and a JSON text whose hooks of `SessionStart` and of `UserPromptSubmit` are each one entry that holds no `matcher` and the one hook of the type `command` with the command `"$HANJI_HOLDER" report --folder 'C:\Users\person\AppData\Local\hanji' --home "$HOME"`
- **AND** the line of `new-tab-resume-command` gives `claude`, `--resume`, `{session}` and the same two arguments

#### Scenario: A folder with a quote in its name

- **WHEN** the folder of hanji of the app is `C:\work\it's here`
- **THEN** the command of the hooks is `"$HANJI_HOLDER" report --folder 'C:\work\it'\''s here' --home "$HOME"`

#### Scenario: A folder that is named from the folder of the app

- **WHEN** `hanji-app.exe` is started in `C:\work` with `--folder` and `data`
- **THEN** the command of the hooks is `"$HANJI_HOLDER" report --folder 'C:\work\data' --home "$HOME"`
