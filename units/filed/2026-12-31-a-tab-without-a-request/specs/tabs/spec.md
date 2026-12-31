## ADDED Requirements

### Requirement: The folder of a tab gives its place text until a prompt names one

Until a prompt of the tab named a folder, the place text of a tab without a told one is the last part of the folder that the tab was opened in. The folder `/` and the home folder of the user, also when it is written as `~`, give an empty text, as they do for a prompt. A tab that a version without this text opened keeps an empty one until such a prompt.

#### Scenario: A tab is opened in a folder

- **WHEN** a tab is opened in the folder `~/work/shop`, and another one in `/work/fix-login/`
- **THEN** the place text of the first is `shop` and that of the second `fix-login`, before any prompt

#### Scenario: A tab is opened in the home folder

- **GIVEN** a computer whose user has the home folder `/Users/person`
- **WHEN** a tab is opened in each of the folders `~`, `~/`, `/Users/person` and `/`
- **THEN** each has an empty place text

#### Scenario: A prompt names another folder

- **GIVEN** a tab that was opened in the folder `~/work/shop`
- **WHEN** its agent reports a prompt with the folder `/work/worktrees/fix-login`
- **THEN** the place text is `fix-login`

#### Scenario: A prompt names the home folder

- **GIVEN** a tab that was opened in the folder `~/work/shop`, on a computer whose user has the home folder `/Users/person`
- **WHEN** its agent reports a prompt with the folder `/Users/person`, and the holder ends and a new one starts
- **THEN** the place text is empty before and after the new start

#### Scenario: The tab is of a version without this text

- **GIVEN** a tab that a holder of the version 0.5.0 opened in the folder `/work/shop`, whose agent reported no prompt
- **WHEN** a holder of this version has the tab
- **THEN** its place text is empty

#### Scenario: A prompt names no folder

- **GIVEN** a tab that was opened in the folder `~/work/shop`
- **WHEN** its agent reports a prompt without a folder
- **THEN** the place text is `shop`

#### Scenario: The holder starts again before the first prompt

- **GIVEN** a tab that was opened in the folder `~/work/shop`, whose agent reported no prompt
- **WHEN** the holder ended and a new one starts
- **THEN** the place text of the tab is `shop`

## MODIFIED Requirements

### Requirement: The holder learns the session of an agent from the agent

The holder keeps for each tab the session that a program in its agent terminal reported last. A report can say that the conversation of its session holds nothing yet. The tab then has that session for a sent text of the spec `holder`, and none that its agent continues, because an agent keeps no conversation that holds nothing. When a prompt of that session was reported before it, such a report changes nothing. The holder takes a report, also one that comes after the agent ended, only when the report carries the secret that the holder gave to that agent terminal at its last start, and a session is 1 to 128 letters and digits of ASCII, `-` and `_` that do not begin with `-`. Any other report is refused with the result `session-refused` and changes nothing.

#### Scenario: The agent begins another session

- **GIVEN** a tab whose agent reported the session `s1`
- **WHEN** the person opens another conversation and the agent reports `s2`
- **THEN** the session of the tab is `s2`

#### Scenario: The agent begins a conversation that holds nothing yet

- **GIVEN** a tab whose agent reported the session `s1`, with the start command `claude` and the resume command `claude --resume {session}`
- **WHEN** the agent reports the session `s2`, whose conversation holds nothing yet, and the computer restarts
- **THEN** `claude` runs when a viewer shows the tab

#### Scenario: The conversation gets its first prompt

- **GIVEN** a tab whose agent reported the session `s2`, whose conversation holds nothing yet
- **WHEN** the agent reports `s2` with the prompt `로그인을 고쳐 줘`
- **THEN** the session of the tab is `s2`, and it is continued after a restart of the computer

#### Scenario: The start of a conversation is reported after its first prompt

- **GIVEN** a tab whose agent reported the session `s2` with the prompt `로그인을 고쳐 줘`
- **WHEN** a hook that took longer reports that the conversation of `s2` holds nothing yet
- **THEN** the session of the tab stays `s2`, and it is continued after a restart of the computer

#### Scenario: The start of a conversation is reported with the secret of no agent

- **GIVEN** a tab with the session `s1`
- **WHEN** a report with a secret that no agent terminal has says that the conversation of `s2` holds nothing yet
- **THEN** the result is `session-refused`, and the session of the tab stays `s1`

#### Scenario: The start of a conversation is reported after the agent ended

- **GIVEN** a tab with the session `s1` and the start command `claude`, whose agent was ended by a signal
- **WHEN** a process that the agent left behind reports that the conversation of `s2` holds nothing yet, and the person presses Enter
- **THEN** `claude` runs

#### Scenario: The secret is that of another terminal

- **GIVEN** a tab with the session `s1`, and a second tab
- **WHEN** a report carries the secret of the agent terminal of the second tab and the session `s2`
- **THEN** the session of the first tab stays `s1`, and that of the second is `s2`

#### Scenario: The secret is that of an earlier start

- **GIVEN** a tab whose agent ended, was started again with Enter and reported the session `s2`
- **WHEN** a process that the agent before left behind reports `s1` with the secret of its own start
- **THEN** the result is `session-refused`, and the session stays `s2`

#### Scenario: The report comes after the agent ended

- **GIVEN** a tab with the session `s1` whose agent was ended by a signal and was not started again
- **WHEN** a process that the agent left behind reports `s2` with the secret of that agent's start
- **THEN** the session of the tab is `s2`

#### Scenario: The session has another form

- **WHEN** a report with the right secret gives a session that is empty, has 129 letters, holds a space, is `세션`, or begins with `-` as `--dangerously-skip-permissions` does
- **THEN** the result is `session-refused`, and the session of the tab is unchanged

#### Scenario: The session has 128 characters

- **WHEN** a report with the right secret gives the session `aZ0-_` with 123 times `b` after it
- **THEN** the result is `accepted`, and the session of the tab is that one

### Requirement: The commands for Claude Code report its session

`claude-command` and `claude-resume-command` make Claude Code report its session at its start, after each change of it and with each prompt. A conversation that Claude Code has just begun, at its start or for `/clear`, is reported as one that holds nothing yet. No settings file of Claude Code is changed for this.

#### Scenario: Claude Code starts

- **WHEN** a tab opens with `claude-command` as its start command and the person gives a prompt, or the agent of a tab is started again with `claude-resume-command`
- **THEN** the holder has the session of that conversation for the tab

#### Scenario: The computer restarts before the first prompt

- **GIVEN** a tab that was opened with `claude-command`, in which the person gave no prompt
- **WHEN** the computer restarts and a viewer shows the tab
- **THEN** `claude-command` runs, and Claude Code stands ready for a prompt

#### Scenario: The computer restarts before the first prompt after a new start

- **GIVEN** a tab that runs Claude Code, in which the person gave a prompt, left Claude Code and pressed Enter, and gave no prompt since
- **WHEN** the computer restarts and a viewer shows the tab
- **THEN** `claude-command` runs, and Claude Code stands ready for a prompt

#### Scenario: The person clears the conversation

- **GIVEN** a tab that runs Claude Code from `claude-command` or `claude-resume-command`
- **WHEN** the person enters `/clear`, and then a prompt
- **THEN** a restart of the computer after `/clear` begins with `claude-command`, and one after the prompt continues the new conversation

#### Scenario: The person opens an older conversation

- **GIVEN** a tab that runs Claude Code from `claude-command` or `claude-resume-command`
- **WHEN** the person enters `/resume` and chooses an older conversation
- **THEN** the session of the tab is that of the older conversation

#### Scenario: The settings of Claude Code are read

- **WHEN** hanji was installed, started and used to open a tab
- **THEN** the settings files of Claude Code have the bytes that they had before

### Requirement: The tabs come back after the holder ended

When a holder starts after the last one ended, for a restart of the computer or a crash, it has the tabs of the last one with their order, their names, given or taken from a title, their asked texts and place texts, told or given by a prompt, and their folders, commands and reported sessions. It also has the session of the last request of each tab, so that a further prompt of that session changes no asked text. Each of them is `off`, has a closed drawer and no drawer shell, and has no status. When a change of the tabs is saved is in the spec `holder`.

#### Scenario: The computer restarts

- **GIVEN** 11 tabs with given names and reported sessions, whose agents have the status `working`, and three of which have an open drawer
- **WHEN** the computer restarts and the app starts, or the holder is killed and a new one runs
- **THEN** the 11 tabs are there in their order with their given names, folders, commands and sessions
- **AND** each was `off` and without a status when the holder began, no drawer is open, and no drawer shell runs

#### Scenario: A tab without a given name comes back

- **GIVEN** a tab without a given name that was named `Fix the login` after the title of its agent
- **WHEN** the holder starts again
- **THEN** the name of the tab is `Fix the login` until its agent sets a title

#### Scenario: A tab with told texts and texts of a prompt comes back

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported the prompt `테스트를 돌려 줘` in the folder `/work/shop`
- **WHEN** the holder starts again, and a program then tells two empty texts with the secret of the next start of its agent
- **THEN** the texts are `로그인 고치기` and `fix-login` before the telling, and `테스트를 돌려 줘` and `shop` after it

#### Scenario: A session was reported without a prompt before the restart

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`, and then the session `s2` of an older conversation without a prompt
- **WHEN** the holder starts again, the agent continues `s2` and reports it with the prompt `결제를 고쳐 줘`
- **THEN** the asked text of the tab is `결제를 고쳐 줘`

#### Scenario: The session of a prompt goes on after a restart

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** the holder starts again, the agent continues `s1` and reports it with the prompt `테스트도 써 줘`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`

### Requirement: A program tells the texts of its tab

A tab has an asked text, which says what the person asked of its agent, and a place text, which says where the work is done, such as the name of a worktree. Each of the two may be empty. In a new tab the asked text is empty, and the place text is the one that its folder gives. A program tells one of them or both for the tab whose agent terminal has the secret that the program gives. A text that it names takes the place of the one that was told before, an empty one takes that away, so that the text stands that the prompts or the folder of the tab give, and a text that it does not name stays as it is. The secret is the one that the holder gave to the agent terminal at its last start. The holder takes such a telling also after the agent ended. One with any other secret is refused with the result `tell-refused` and changes nothing.

#### Scenario: A tab is opened

- **WHEN** a tab is opened in the folder `~/work/shop`
- **THEN** its asked text is empty, and its place text is `shop`

#### Scenario: A told asked text is taken away

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an empty asked text and names no place text
- **THEN** the asked text is empty, and the place text is `fix-login`

#### Scenario: Both texts are told

- **GIVEN** a tab without a given name
- **WHEN** a program tells the asked text `로그인 고치기` and the place text `fix-login` with the secret of its agent terminal
- **THEN** the name of the tab is `로그인 고치기` and its place text `fix-login`, in every viewer

#### Scenario: One text is told

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** a program tells the place text `fix-login-again` alone, and then the asked text `결제 고치기` alone
- **THEN** the texts are `로그인 고치기` and `fix-login-again` after the first, and `결제 고치기` and `fix-login-again` after the second

#### Scenario: A told text is taken away

- **GIVEN** a tab in the folder `~/work/shop` with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an empty place text and names no asked text
- **THEN** the place text is `shop`, and the asked text is `로그인 고치기`

#### Scenario: The secret is that of another terminal

- **GIVEN** two tabs without texts
- **WHEN** a program tells the asked text `로그인 고치기` with the secret of the agent terminal of the second tab
- **THEN** the second tab has that asked text, and the first has none

#### Scenario: The secret is wrong or that of an earlier start

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent ended and was started again with Enter
- **WHEN** a program tells other texts with a secret that no agent terminal has, and another one tells them with the secret of the start before
- **THEN** each gets `tell-refused`, and the texts of the tab are as before

#### Scenario: A telling comes after the agent ended

- **GIVEN** a tab whose agent ended and was not started again
- **WHEN** a process that the agent left behind tells the place text `fix-login` with the secret of that agent's start
- **THEN** the place text of the tab is `fix-login`

#### Scenario: The agent of a tab with told texts is started again

- **GIVEN** a tab that is `ended`, with the told texts `로그인 고치기` and `fix-login`
- **WHEN** the person presses Enter
- **THEN** the tab has the same two texts
