# tabs

## RENAMED Requirements

- FROM: `### Requirement: A running tab without a status shows its name alone`
- TO: `### Requirement: A running tab without a status shows no mark`
- FROM: `### Requirement: A row that waits for the person says so in words`
- TO: `### Requirement: A row tells the status of its tab by a mark`

## ADDED Requirements

### Requirement: A program tells the texts of its tab

A tab has an asked text, which says what the person asked of its agent, and a place text, which says where the work is done, such as the name of a worktree. Each of the two may be empty, and is empty in a new tab. A program tells one of them or both for the tab whose agent terminal has the secret that the program gives. A text that it names takes the place of the one that was told before, an empty one takes that away, and a text that it does not name stays as it is. The secret is the one that the holder gave to the agent terminal at its last start. The holder takes such a telling also after the agent ended. One with any other secret is refused with the result `tell-refused` and changes nothing.

#### Scenario: A tab is opened

- **WHEN** a tab is opened
- **THEN** its asked text and its place text are empty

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

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an empty place text and names no asked text
- **THEN** the place text is empty, and the asked text is `로그인 고치기`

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

### Requirement: A request of a prompt gives the asked text

The report of a session can hold a prompt and the folder in which the agent works. A prompt is a command when the text that is kept of it begins with `/` and its first word holds no other `/`, and a request when that text is not empty and is no command. A request becomes the asked text that the prompts of the tab give when the last request that was reported for the tab had another session, or when there was none. No other prompt changes that text, and neither does a report that is refused, the end of the agent or a new start of it.

#### Scenario: A prompt begins with the path of a file

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `/work/shot.png 이 화면을 고쳐 줘`
- **THEN** the asked text is `/work/shot.png 이 화면을 고쳐 줘`

#### Scenario: A command carries words

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `/fix 로그인`, and then `s1` with the prompt `테스트도 써 줘`
- **THEN** the asked text is empty after the first report and `테스트도 써 줘` after the second

#### Scenario: A command stands after an empty line

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with a prompt of a line break and then `/model`
- **THEN** the asked text is empty

#### Scenario: The agent of a tab with a request is started again

- **GIVEN** a tab that is `ended`, whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘` in the folder `/work/fix-login`
- **WHEN** the person presses Enter
- **THEN** the texts of the tab are `로그인을 고쳐 줘` and `fix-login`

#### Scenario: The first prompt

- **GIVEN** a tab without a given name and without texts
- **WHEN** its agent reports the session `s1` with the prompt `로그인을 고쳐 줘`
- **THEN** the name of the tab is `로그인을 고쳐 줘`

#### Scenario: A further prompt of the session

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** it reports `s1` with the prompt `테스트도 써 줘`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`

#### Scenario: Another session begins

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** it reports the session `s2` without a prompt, and then `s2` with the prompt `결제를 고쳐 줘`
- **THEN** the asked text is `로그인을 고쳐 줘` after the first report and `결제를 고쳐 줘` after the second

#### Scenario: A prompt begins with a slash

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `/model`, and then `s1` with the prompt `로그인을 고쳐 줘`
- **THEN** the asked text is empty after the first report and `로그인을 고쳐 줘` after the second

#### Scenario: A command is the first prompt of another session

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** it reports the session `s2` with the prompt `/model`
- **THEN** the asked text is `로그인을 고쳐 줘`

#### Scenario: A prompt shows as nothing

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt U+200B, and then `s1` with the prompt `로그인을 고쳐 줘`
- **THEN** the asked text is `로그인을 고쳐 줘`

#### Scenario: The person goes back to an earlier session

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`, and then `s2` with the prompt `결제를 고쳐 줘`
- **WHEN** it reports `s1` with the prompt `로그인 화면도 봐 줘`
- **THEN** the asked text is `로그인 화면도 봐 줘`

#### Scenario: The report of a prompt is refused

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘` in the folder `/work/fix-login`
- **WHEN** a report with a secret that no agent terminal has, and one with the right secret and the session `--continue`, hold the prompt `결제를 고쳐 줘` and the folder `/work/payment`
- **THEN** the texts of the tab are `로그인을 고쳐 줘` and `fix-login`

### Requirement: The folder of the last prompt gives the place text

The place text that the prompts of a tab give is the last part of the folder that the last report with a prompt named, whether or not its prompt is a request. A report without a prompt leaves it as it is. The folder `/` has no last part and gives an empty text. The home folder of the user gives an empty text too, since its last part is the name of the account and says nothing of the work.

#### Scenario: The agent works in the home folder

- **GIVEN** a tab without texts, on a computer whose user has the home folder `/Users/person`
- **WHEN** its agent reports the session `s1` with the prompt `로그인을 고쳐 줘` and the folder `/Users/person`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`, and its place text is empty

#### Scenario: The agent leaves the home folder

- **GIVEN** a tab without a place text whose agent reported a prompt with the home folder of the user
- **WHEN** its agent reports a further prompt of the same session with the folder `/Users/person/work/fix-login`
- **THEN** the place text is `fix-login`

#### Scenario: A prompt names its folder

- **GIVEN** a tab without texts
- **WHEN** its agent reports the session `s1` with the prompt `로그인을 고쳐 줘` and the folder `/work/fix-login`
- **THEN** the place text of the tab is `fix-login`

#### Scenario: The agent goes to another folder

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports a further prompt of the same session with the folder `/work/worktrees/fix-login`
- **THEN** the place text is `fix-login`, and the asked text is as before

#### Scenario: A command names its folder

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports the prompt `/model` with the folder `/work/worktrees/fix-login`
- **THEN** the place text is `fix-login`

#### Scenario: A session is reported without a prompt

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports the session `s2` without a prompt
- **THEN** the place text is `shop`

#### Scenario: The folder is the root

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt
- **WHEN** its agent reports a prompt with the folder `/`
- **THEN** the place text is empty

#### Scenario: The agent goes back to the home folder

- **GIVEN** a tab whose place text is `shop` from the folder of a prompt, on a computer whose user has the home folder `/Users/person`
- **WHEN** its agent reports a prompt with the folder `/Users/person`
- **THEN** the place text is empty

### Requirement: What a program told goes before what a prompt gave

The asked text of a tab is the one that a program told while that is not empty, and else the one that a prompt gave. The same holds for the place text, by itself.

#### Scenario: A prompt comes after a told text

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`
- **WHEN** its agent reports another session with the prompt `테스트를 돌려 줘` and the folder `/work/shop`
- **THEN** the texts of the tab are `로그인 고치기` and `fix-login`

#### Scenario: One text alone was told

- **GIVEN** a tab whose agent reported the prompt `로그인을 고쳐 줘` in the folder `/work/shop`
- **WHEN** a program tells the place text `fix-login` alone
- **THEN** the texts of the tab are `로그인을 고쳐 줘` and `fix-login`

#### Scenario: The asked text alone was told

- **GIVEN** a tab whose agent reported the prompt `로그인을 고쳐 줘` in the folder `/work/shop`
- **WHEN** a program tells the asked text `로그인 고치기` alone, and the agent then reports a prompt of the same session with the folder `/work/fix-login`
- **THEN** the texts of the tab are `로그인 고치기` and `shop` after the telling, and `로그인 고치기` and `fix-login` after the report

#### Scenario: The told texts are taken away

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported the prompt `테스트를 돌려 줘` in the folder `/work/shop`
- **WHEN** a program tells an empty asked text, and then an empty place text
- **THEN** the texts are `테스트를 돌려 줘` and `fix-login` after the first, and `테스트를 돌려 줘` and `shop` after the second

### Requirement: The first line of a text is the one that is kept

Of an asked text and of a place text with several lines, the first line that does not count as empty is kept, whether a program told the text or a prompt gave it.

#### Scenario: A prompt has several lines

- **WHEN** an agent reports the prompt `로그인을 고쳐 줘` with a line break and `테스트도 써 줘` after it
- **THEN** the asked text of its tab is `로그인을 고쳐 줘`

#### Scenario: A text begins with empty lines

- **WHEN** a program tells the asked text `로그인 고치기` and the place text `fix-login`, each with a line break, a line of three spaces and another line break before it
- **THEN** the texts of the tab are `로그인 고치기` and `fix-login`

#### Scenario: A told text has two lines

- **WHEN** a program tells the asked text `로그인 고치기` with a line break and `결제 고치기` after it, and the place text `fix-login` with a line break and `shop` after it
- **THEN** the texts of the tab are `로그인 고치기` and `fix-login`

#### Scenario: A prompt and a folder begin with empty lines

- **WHEN** an agent reports a prompt of two line breaks and then `로그인을 고쳐 줘`, with a folder whose last part is a line break and then `fix-login`
- **THEN** the texts of its tab are `로그인을 고쳐 줘` and `fix-login`

#### Scenario: A text holds line breaks alone

- **GIVEN** a tab with the told text `로그인 고치기`, whose agent reported no prompt
- **WHEN** a program tells an asked text of two line breaks
- **THEN** the asked text is empty

### Requirement: The asked text names a tab without a given name

A tab to which no person gave a name has its asked text as its name while that is not empty, whatever title its agent sets.

#### Scenario: The agent sets a title

- **GIVEN** a tab without a given name with the asked text `로그인 고치기`
- **WHEN** its agent sets the title `✳ Fix the login`
- **THEN** the name of the tab is `로그인 고치기`

#### Scenario: The asked text is taken away

- **GIVEN** a tab without a given name with the told asked text `로그인 고치기`, whose agent set the title `Fix the login` and reported no prompt
- **WHEN** a program tells an empty asked text
- **THEN** the name of the tab is `Fix the login`

#### Scenario: The asked text begins with a symbol

- **GIVEN** a tab without a given name
- **WHEN** a program tells the asked text `+ 버튼 고치기`
- **THEN** the name of the tab is `+ 버튼 고치기`

### Requirement: The commands for Claude Code report each prompt

`claude-command` and `claude-resume-command` make Claude Code report each prompt with its session and its folder. No settings file of Claude Code is changed for this, and each hook that those files give Claude Code runs as it does without hanji.

#### Scenario: The user has a hook of their own for prompts

- **GIVEN** settings of Claude Code of the user with a hook for the start of a session and one for a prompt, each of which writes a line to a file
- **WHEN** hanji opens a tab with `claude-command` and the person enters `로그인을 고쳐 줘`
- **THEN** the file has the line of each of the two hooks, and the name of the tab is `로그인을 고쳐 줘`

#### Scenario: The person enters a prompt

- **GIVEN** a tab without a given name that runs Claude Code from `claude-command` or `claude-resume-command` in the folder `~/shop`
- **WHEN** the person enters `로그인을 고쳐 줘`
- **THEN** the name of the tab is `로그인을 고쳐 줘` and its place text `shop`

#### Scenario: Claude Code went into a worktree

- **GIVEN** that tab, in which Claude Code entered the worktree `fix-login`
- **WHEN** the person enters another prompt
- **THEN** the place text of the tab is `fix-login`, and its name is as before

#### Scenario: The person clears the conversation and asks again

- **GIVEN** a tab without a given name that is named `로그인을 고쳐 줘` after a prompt
- **WHEN** the person enters `/clear`, and then `결제를 고쳐 줘`
- **THEN** the name is `로그인을 고쳐 줘` after the first and `결제를 고쳐 줘` after the second

#### Scenario: The settings of Claude Code are read after a prompt

- **WHEN** hanji opened a tab and the person entered a prompt in it
- **THEN** the settings files of Claude Code have the bytes that they had before

### Requirement: The row of a tab shows its place text under its name

The row of a tab shows the place text of the tab in a line under the name. The row of a tab without a place text shows nothing in that line, and its name stands where it stands in every other row.

#### Scenario: A tab with a place text

- **WHEN** a tab has the name `로그인 고치기` and the place text `fix-login`
- **THEN** its row shows `로그인 고치기` and under it `fix-login`

#### Scenario: A tab without a place text

- **GIVEN** two tabs, of which the first has a place text and the second none
- **WHEN** the agent list is shown
- **THEN** the second row shows its name alone, is as high as the first, and has its name as far from its upper edge as the first

#### Scenario: A place text arrives

- **WHEN** a tab without a place text gets one
- **THEN** the boxes of all names and of all rows have the same place and size as before

### Requirement: The row of a tab is read with its place text

The accessible name of the row of a tab holds, in this order, the name of the tab, its place text when it has one, and the accessible name of its state when it has one.

#### Scenario: The row is read

- **WHEN** the accessible name of the row of a tab named `로그인 고치기` with the place text `fix-login` and the status `working` is read
- **THEN** it holds `로그인 고치기`, `fix-login` and `작업 중`, in that order

#### Scenario: A row without a state is read

- **WHEN** the accessible name of the row of a running tab named `로그인 고치기` with the place text `fix-login` and without a status is read
- **THEN** it holds `로그인 고치기` and then `fix-login`, and no name of a state

#### Scenario: A row without a place text is read

- **WHEN** the accessible name of the row of a tab named `로그인 고치기` without a place text and with the status `working` is read
- **THEN** it holds `로그인 고치기` and `작업 중`, and nothing between them but what parts them

## MODIFIED Requirements

### Requirement: A tab without a given name is named after its agent

A tab to which no person gave a name and that has no asked text has the title that the program of its agent terminal set last, without the symbols and spaces at its start. That title holds after its program ended, and until the next program sets one. A title that was set before the program ran, such as one of the shell, names nothing. When no title was set, or nothing of it is left, the name is the file name of the program in the start command. A symbol is a character of the category S of Unicode, so `·` and `*` stay.

#### Scenario: The agent sets a title

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets the title `✳ Fix the login` or `$+ Fix the login`
- **THEN** the name of the tab is `Fix the login`

#### Scenario: A title starts with a mark that is no symbol

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets the title `· Fix the login` or `* Fix the login`
- **THEN** the name of the tab is that title, with its mark

#### Scenario: A title holds a symbol after its start

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets the title `✳ a + b ✳`
- **THEN** the name of the tab is `a + b ✳`

#### Scenario: The agent sets another title

- **GIVEN** a tab named `Fix the login` after the title of its agent
- **WHEN** its agent sets the title `Write the tests`
- **THEN** the name of the tab is `Write the tests`

#### Scenario: The shell sets a title before the agent runs

- **GIVEN** a login shell that sets the title `zsh` before it runs a program
- **WHEN** a tab opens with the start command `claude`, and the program sets no title and reports no prompt
- **THEN** the name of the tab is `claude`

#### Scenario: Only the symbol of the title changes

- **GIVEN** a tab named `Fix the login` after the title `✳ Fix the login`
- **WHEN** its agent sets the title `⠂ Fix the login`
- **THEN** the name of the tab stays `Fix the login`

#### Scenario: The agent sets no title

- **WHEN** a tab opens with the start command `/opt/homebrew/bin/claude`, and the program reports no prompt and sets no title, or the title `✳ ` alone
- **THEN** the name of the tab is `claude`

#### Scenario: A program in the drawer sets a title

- **GIVEN** a tab named `Fix the login` after the title of its agent
- **WHEN** a program in its drawer sets the title `vim`
- **THEN** the name of the tab stays `Fix the login`

#### Scenario: The agent is started again

- **GIVEN** a tab without a given name that is `ended` and was named `Fix the login` after the title of its agent
- **WHEN** the person presses Enter, and the new agent sets no title
- **THEN** the name of the tab stays `Fix the login`

#### Scenario: The agent that was started again sets a title

- **GIVEN** a tab without a given name that is `ended` and was named `Fix the login` after the title of its agent
- **WHEN** the person presses Enter, and the new agent sets the title `Write the tests`
- **THEN** the name of the tab is `Write the tests`

### Requirement: A name that a person gave stays

A name that a person gave holds until the person gives another, whatever title the program sets, whatever a program tells and whatever the person asks of the agent. Giving an empty name takes the given name away, and the tab is named after its asked text or its agent again.

#### Scenario: The agent sets a title after the person named the tab

- **GIVEN** a tab that a person named `로그인`
- **WHEN** its agent sets the title `Fix the login`
- **THEN** the name of the tab is `로그인`

#### Scenario: The person gives another name

- **GIVEN** a tab that a person named `로그인`
- **WHEN** a person gives it the name `결제`
- **THEN** the name of the tab is `결제`

#### Scenario: The person gives an empty name

- **GIVEN** a tab without an asked text that a person named `로그인`, and whose agent set the title `Fix the login`
- **WHEN** the person gives a name without a character, or one of spaces alone
- **THEN** the name of the tab is `Fix the login`

#### Scenario: An asked text comes after the person named the tab

- **GIVEN** a tab that a person named `로그인`
- **WHEN** its agent reports the prompt `결제를 고쳐 줘`, and a program tells the asked text `결제 고치기`
- **THEN** the name of the tab is `로그인` after each

#### Scenario: The person takes the given name of a tab with an asked text away

- **GIVEN** a tab with the asked text `로그인 고치기` that a person named `로그인`, and whose agent set the title `Fix the login`
- **WHEN** the person gives a name without a character
- **THEN** the name of the tab is `로그인 고치기`

### Requirement: A name has at most 80 characters

A name, an asked text and a place text have at most 80 characters, counted as a reader counts them (grapheme clusters), and at most 1,024 bytes of UTF-8. A longer name from a person is refused with the result `name-too-long`. A longer title, a longer asked text and a longer place text are cut at the last whole character that fits.

#### Scenario: A person gives a name that is too long

- **GIVEN** a tab named `로그인`
- **WHEN** a viewer asks for a name of 81 characters, or for one of 80 characters that takes 2,000 bytes
- **THEN** the result is `name-too-long`, and the name stays `로그인`

#### Scenario: A title is too long

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets a title of 200 letters
- **THEN** the name is the first 80 letters of it

#### Scenario: The characters are few and the bytes are many

- **GIVEN** a tab without a given name and without an asked text
- **WHEN** its agent sets a title of 80 characters that takes 2,000 bytes
- **THEN** the name is the longest start of it that ends at a whole character and takes at most 1,024 bytes

#### Scenario: A told text is too long

- **WHEN** a program tells an asked text and a place text of 200 letters each, and then of 80 characters that take 2,000 bytes each
- **THEN** each telling is accepted, and each text is the first 80 letters after the first, and after the second the longest start that ends at a whole character and takes at most 1,024 bytes

#### Scenario: A prompt and the name of its folder are too long

- **WHEN** an agent reports a prompt of 200 letters and a folder whose last part has 200 letters
- **THEN** the asked text and the place text of its tab are the first 80 letters of each

### Requirement: A name holds no hidden character

Control characters, line breaks and the characters that change the direction of text are taken out of a name, of an asked text and of a place text before its length is counted and before it is kept, whether a person or a program gave it. Of an asked text and of a place text, the line is chosen before that.

#### Scenario: A title or a given name holds a hidden character

- **WHEN** an agent sets a title, or a person gives a name, that holds U+202E, U+2066, U+0001 or a line break between `abc` and `def`
- **THEN** the name is `abcdef`

#### Scenario: A name is too long only with its hidden characters

- **WHEN** an agent sets a title, or a person gives a name, of 80 letters with U+202E before each of them
- **THEN** the name is the 80 letters

#### Scenario: An asked text or a place text holds a hidden character

- **WHEN** a program tells an asked text and a place text, or an agent reports a prompt and a folder whose last part is such a text, that holds U+202E, U+2066 or U+0001 between `abc` and `def`
- **THEN** each of the two texts is `abcdef`

#### Scenario: An asked text is too long only with its hidden characters

- **WHEN** a program tells an asked text of 80 letters with U+202E before each of them
- **THEN** the asked text is the 80 letters

#### Scenario: A text of a prompt is too long only with its hidden characters

- **WHEN** an agent reports a prompt, and a folder whose last part is such a text, of 80 letters with U+202E before each of them
- **THEN** the asked text and the place text are each the 80 letters

#### Scenario: A hidden character stands before a line break

- **WHEN** a program tells an asked text of U+202E, a line break and `로그인 고치기`
- **THEN** the asked text is `로그인 고치기`

### Requirement: A name that shows as nothing counts as empty

A given name, a title, an asked text or a place text that holds nothing but spaces and characters without a visible form, such as U+200B and U+2800, counts as an empty name, as no title or as an empty text.

#### Scenario: A person gives a name that cannot be seen

- **GIVEN** a tab without an asked text that a person named `로그인`, and whose agent set the title `Fix the login`
- **WHEN** the person gives a name of U+200B alone, of U+2800 alone, of three spaces alone, or of a space between U+3164 and U+FE0F
- **THEN** the name of the tab is `Fix the login`

#### Scenario: An agent sets a title that cannot be seen

- **GIVEN** a tab without a given name and without an asked text, with the start command `claude`
- **WHEN** its agent sets a title of U+200B alone, of U+2800 alone, of three spaces alone, or of a space between U+3164 and U+FE0F
- **THEN** the name of the tab is `claude`

#### Scenario: A program tells texts that cannot be seen

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported no prompt
- **WHEN** a program tells an asked text and a place text of U+200B alone, of U+2800 alone, or of three spaces alone
- **THEN** both texts are empty

### Requirement: A running tab without a status shows no mark

The row of a tab that is `running` and has no status shows no mark, and its accessible name holds no status.

#### Scenario: The agent never reported

- **GIVEN** a running agent that reported nothing
- **WHEN** it shows `Do you want to proceed?` on its screen
- **THEN** its row shows the name of the tab and no mark, and the accessible name of the row is the name of the tab alone

#### Scenario: The agent took its report back

- **GIVEN** an agent with the status `working`
- **WHEN** it reports `clear`
- **THEN** its row shows the name of the tab and no mark

### Requirement: A row tells the status of its tab by a mark

The row of a tab with a status shows the mark of the status and no words of it. Each mark has the accessible name of the table, and the accessible name of the row ends with that of the mark.

| Status | Asks for the person | Mark | Accessible name |
| --- | --- | --- | --- |
| `blocked`, kind `permission` | yes | `◆` | `허락 필요` |
| `blocked`, kind `question` | yes | `◆` | `답변 필요` |
| `blocked`, kind `auth` | yes | `◆` | `로그인 필요` |
| `blocked` without a kind | yes | `◆` | `확인 필요` |
| `error` | yes | `✕` | `오류` |
| `done`, not yet seen | yes | `✓` | `완료` |
| `working` | no | a sign that turns | `작업 중` |
| `idle`, and `done` that was seen | no | `○` | `쉬는 중` |

#### Scenario: The agent waits for a permission

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `permission`
- **THEN** its row shows `◆` and no words of the status, and the accessible name of the row holds `결제` and `허락 필요`

#### Scenario: The name of the mark ends the name of the row

- **WHEN** the status of a tab named `결제` with the place text `refund-twice` is `blocked` with the kind `permission`, and then `error`
- **THEN** the accessible name of its row ends with `허락 필요`, and then with `오류`, each after `refund-twice`

#### Scenario: The agent waits for an answer

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `question`
- **THEN** its row shows `◆` and no words of the status, and the accessible name of the row holds `결제` and `답변 필요`

#### Scenario: The agent waits for a sign-in

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `auth`
- **THEN** its row shows `◆` and no words of the status, and the accessible name of the row holds `결제` and `로그인 필요`

#### Scenario: The agent waits and gives no kind

- **WHEN** the status of a tab named `결제` is `blocked` without a kind
- **THEN** its row shows `◆` and no words of the status, and the accessible name of the row holds `결제` and `확인 필요`

#### Scenario: The agent failed

- **WHEN** the status of a tab named `결제` is `error`
- **THEN** its row shows `✕` and no words of the status, and the accessible name of the row holds `결제` and `오류`

#### Scenario: The agent finished

- **WHEN** the status of a tab named `결제` that nobody looks at becomes `done`
- **THEN** its row shows `✓` and no words of the status, and the accessible name of the row holds `결제` and `완료`

#### Scenario: The agent works

- **WHEN** the status of a tab is `working`
- **THEN** its row shows a sign that turns and no words of the status, and the accessible name of the mark is `작업 중`

#### Scenario: The agent rests

- **WHEN** the status of a tab is `idle`, or a `done` that was seen
- **THEN** its row shows `○` and no words of the status, and the accessible name of the mark is `쉬는 중`

#### Scenario: The marks that ask for the person are read

- **WHEN** the accessible names of the marks are read for `blocked` with the kinds `permission`, `question` and `auth` and without a kind, for `error`, and for a `done` that was not seen
- **THEN** they are `허락 필요`, `답변 필요`, `로그인 필요`, `확인 필요`, `오류` and `완료`

### Requirement: The marks of the statuses differ in shape

The marks that the rows of the agent list show for the statuses and for a tab whose agent does not run differ in shape and not in color alone. `blocked` has one mark for all its kinds, which the accessible name of the row tells apart.

#### Scenario: The list is seen without color

- **GIVEN** seven tabs, five with the statuses `blocked`, `error`, `done` that was not seen, `working` and `idle`, one that is `off`, and one that is `ended`
- **WHEN** the agent list is shown in a picture without color
- **THEN** no two of the seven marks have the same shape

#### Scenario: Agents wait for different things

- **GIVEN** four tabs that are `blocked`, with the kinds `permission`, `question` and `auth` and without a kind
- **WHEN** the agent list is shown
- **THEN** the four rows have the same mark, and the accessible name of each holds the words of its kind

### Requirement: A change of status moves nothing in the list

The room of the mark is kept in a row in every status, and in a row without a mark, so that no name, no place text and no row moves when a status changes.

#### Scenario: Each status in turn

- **WHEN** a tab goes through `idle`, `working`, `blocked`, `error`, `done` and no status
- **THEN** the boxes of all names, of all place texts and of all rows have the same place and size after each change

### Requirement: Looking at a tab marks its done as seen

A tab is looked at when a viewer whose window is in front has shown it for 1 second without a break. No window is in front while the screen is locked or sleeps, or while another person is signed in. A `done` of a tab that is looked at is seen, for every viewer. One that was seen through a viewer on another device alone is not seen any more when the channel of that viewer is found cut and the `done` came after the last frame of its device, as the spec `holder` says. A `blocked` and an `error` of a running agent stay until the agent reports something else.

#### Scenario: The person shows the tab

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** the person shows it in a window in front for 1 second
- **THEN** its row shows the mark of `idle` in every viewer

#### Scenario: The person passes the tab

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** the person shows it for less than 1 second on the way to another tab
- **THEN** its row still shows the mark of `done`

#### Scenario: The person passes the tab twice

- **GIVEN** a tab with a `done` that was not seen
- **WHEN** the person shows it for 0.6 seconds, then another tab, and then it again for 0.6 seconds
- **THEN** its row still shows the mark of `done`

#### Scenario: The window is behind another

- **GIVEN** a viewer that shows the tab in a window that is not in front
- **WHEN** the agent reports `done` and 10 seconds pass
- **THEN** its row still shows the mark of `done`

#### Scenario: The person is away from the screen

- **GIVEN** a viewer that shows the tab in a window in front
- **WHEN** the screen is locked, goes to sleep, or another person signs in, and then the agent reports `done` and 10 seconds pass
- **THEN** its row still shows the mark of `done`

#### Scenario: The person already looks

- **GIVEN** a tab that has been looked at for a minute
- **WHEN** its agent reports `done`
- **THEN** its row shows the mark of `idle`

#### Scenario: The device that shows the tab lost its net

- **GIVEN** a tab that a viewer on another device alone has looked at for a minute, and a viewer on this computer that shows another tab
- **WHEN** the device loses its net, the agent of the tab reports `done` 10 seconds later, and the holder finds the channel cut
- **THEN** from then on the row of the tab shows the mark of `done` in the viewer on this computer

#### Scenario: The done came before the last frame of the device

- **GIVEN** a tab that a viewer on another device alone has looked at for a minute, and a viewer on this computer that shows another tab
- **WHEN** the agent of the tab reports `done`, the device sends a frame after that and then loses its net, and the holder finds the channel cut
- **THEN** the row of the tab shows the mark of `idle` in the viewer on this computer

#### Scenario: A viewer on this computer looked too

- **GIVEN** a tab that a viewer on another device and a viewer on this computer, in a window in front, have both looked at for a minute
- **WHEN** the device loses its net, the agent of the tab reports `done` 10 seconds later, and the holder finds the channel cut
- **THEN** the row of the tab shows the mark of `idle`

#### Scenario: The person looks at a waiting agent

- **GIVEN** a tab whose status is `blocked` or `error`
- **WHEN** the person looks at it for 10 seconds
- **THEN** its row shows the same mark as before, with the same accessible name

#### Scenario: A waiting agent goes on

- **GIVEN** a tab whose status is `blocked` or `error`
- **WHEN** its agent reports `working`
- **THEN** its row shows the mark of `working`

### Requirement: A repeated done is not new

A `done` that follows a `done` of the same agent terminal without another state between them stays seen when the first was seen.

#### Scenario: The agent sends a summary after its done

- **GIVEN** a tab whose `done` was seen
- **WHEN** its agent reports `done` again with another message
- **THEN** its row shows the mark of `idle`

#### Scenario: The agent worked meanwhile

- **GIVEN** a tab that nobody looks at and whose `done` was seen
- **WHEN** its agent reports `working` and then `done`
- **THEN** its row shows the mark of `done`

### Requirement: A row says when no agent runs

The row of a tab that is `off` shows the mark `□` with the accessible name `꺼짐`, and the row of a tab that is `ended` the mark `■` with the accessible name `끝남`, each without words. The mark of a `done` or of an `error` that the agent reported before it ended shows in place of `■` until the tab was looked at.

#### Scenario: The tab came back after a restart

- **WHEN** a tab named `결제` is `off`
- **THEN** its row shows `□` and no words of its state, and the accessible name of the row holds `결제` and `꺼짐`

#### Scenario: The agent ended

- **GIVEN** a tab named `결제` whose agent has the status `idle`
- **WHEN** the agent ends
- **THEN** its row shows `■` and no words of its state, and the accessible name of the row holds `결제` and `끝남`

#### Scenario: The agent ended while it worked or waited

- **GIVEN** a tab whose agent has the status `working`, or `blocked` with the kind `permission`
- **WHEN** the agent ends
- **THEN** its row shows `■`, and neither the turning sign nor `◆`

#### Scenario: The agent finished or failed, and ended

- **GIVEN** a tab that nobody looks at
- **WHEN** its agent reports `done` or `error` and ends
- **THEN** its row shows the mark of `done` or of `error`, and `■` after the person looked at the tab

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

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`, and then the session `s2` without a prompt
- **WHEN** the holder starts again, the agent continues `s2` and reports it with the prompt `결제를 고쳐 줘`
- **THEN** the asked text of the tab is `결제를 고쳐 줘`

#### Scenario: The session of a prompt goes on after a restart

- **GIVEN** a tab whose agent reported the session `s1` with the prompt `로그인을 고쳐 줘`
- **WHEN** the holder starts again, the agent continues `s1` and reports it with the prompt `테스트도 써 줘`
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`

### Requirement: The product speaks Korean

Every text that hanji itself shows is in Korean, whatever language the system is set to. The names of tabs, the place texts, the folders, the programs and the output of a program are shown as they are.

#### Scenario: The system is set to English

- **GIVEN** a computer whose language is English
- **WHEN** an agent waits for a permission
- **THEN** the accessible name of its row holds `허락 필요`

#### Scenario: A message, a button and a menu on an English system

- **GIVEN** a computer whose language is English
- **WHEN** the person closes the last tab and opens the menus of the app
- **THEN** the window shows `열린 탭이 없어요` and the button `새 탭`, and each item that hanji puts into the menus is in Korean, such as `기본 설정 사용`

#### Scenario: A program writes in English

- **WHEN** an agent without an asked text sets the title `Fix the login` and prints `Do you want to proceed?`
- **THEN** the name of its tab is `Fix the login`, and its terminal shows `Do you want to proceed?`

#### Scenario: A text names a folder or a program

- **WHEN** a tab cannot be opened because the folder `~/Work Files` or the program `my-agent` does not exist
- **THEN** the text that the window shows holds `~/Work Files` or `my-agent` as it is

#### Scenario: A person asks in English

- **WHEN** an agent reports the prompt `Fix the login` in a folder named `fix-login`
- **THEN** the row of its tab shows `Fix the login` and `fix-login`
