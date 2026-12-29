# holder

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: `hanji-holder report` reports a prompt with its session

`hanji-holder report` reads one JSON object from its standard input, as a hook of Claude Code gets it, and reports its `session_id` with the secret of `HANJI_AGENT_SECRET`. When the object holds `prompt`, the report holds the prompt and, when the object holds `cwd` too, that folder, or the home folder of the user where the option `--home` puts it in the place of that folder. Without `prompt` it holds the session alone.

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
