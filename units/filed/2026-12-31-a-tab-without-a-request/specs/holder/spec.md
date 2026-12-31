## MODIFIED Requirements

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
