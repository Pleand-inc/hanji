## MODIFIED Requirements

### Requirement: An agent terminal on Windows has its secret and the path of the holder

On Windows the program of an agent terminal has `HANJI_AGENT_SECRET`, the secret of the spec `holder`, and `HANJI_HOLDER`, the absolute path of the `hanji-holder.exe` that holds the terminal. The secret is drawn anew at each start. The shell of a drawer has neither variable. A value of either in the environment that the system gave to the holder reaches no program.

#### Scenario: An agent terminal prints both

- **WHEN** the command of a tab prints its environment
- **THEN** it holds `HANJI_AGENT_SECRET` with 64 hexadecimal digits, and `HANJI_HOLDER` with the absolute path of the program of the holder

#### Scenario: The secret names the tab of its terminal

- **GIVEN** two tabs in one folder
- **WHEN** a program in the agent terminal of the first runs the program that its `HANJI_HOLDER` names with `tell`, with the value of its `HANJI_AGENT_SECRET` and with the input `{"place": "shop"}`
- **THEN** the command ends with 0, the place text of the first tab is `shop`, and that of the second tab is the one that its folder gives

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
