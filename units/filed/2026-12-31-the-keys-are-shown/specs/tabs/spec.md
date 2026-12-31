## ADDED Requirements

### Requirement: A key shows the next tab that asks for the person

The command `select-tab-to-check`, which `cmd+shift+u` runs without a configuration, shows the next tab whose row shows `◆`, `✕` or `✓`. It looks from the shown tab down, and after the last tab from the first one on. While no other tab has one of these marks, the window goes on showing the same tab.

#### Scenario: Each mark that asks

- **GIVEN** a viewer that shows the first of three tabs, of which the second works
- **WHEN** the third shows `◆`, and in other cases `✕` or `✓`, and the person presses `cmd+shift+u`
- **THEN** the viewer shows the third

#### Scenario: The marks that do not ask

- **GIVEN** a viewer that shows the first of five tabs, of which the second is `idle`, the third works, the agent of the fourth has ended and was looked at, and the `done` of the fifth was looked at
- **WHEN** the person presses `cmd+shift+u`
- **THEN** the viewer still shows the first, and no program receives a byte

#### Scenario: From the shown tab down

- **GIVEN** four tabs, of which the first, the third and the fourth show `◆`, and a viewer that shows the second
- **WHEN** the person presses `cmd+shift+u` three times
- **THEN** the viewer shows the third, then the fourth, then the first

#### Scenario: The nearest one, whatever its mark

- **GIVEN** four tabs, of which the second shows `✓`, the third `✕` and the fourth `◆`, and a viewer that shows the first
- **WHEN** the person presses `cmd+shift+u`
- **THEN** the viewer shows the second

#### Scenario: The shown tab alone asks

- **GIVEN** a viewer that shows a tab with `◆` between two that work
- **WHEN** the person presses `cmd+shift+u`
- **THEN** the viewer still shows that tab

## MODIFIED Requirements

### Requirement: The default keys act on tabs

Without a configuration, these keys act as the table says in a viewer. A key of the table reaches no program, also when it has nothing to act on.

| Key | Act |
| --- | --- |
| `cmd+t` | Open a new tab |
| `cmd+o` | Open the menu of the folders for a new tab |
| `cmd+1` to `cmd+9` | Show the tab at that place |
| `cmd+shift+[` | Show the tab before |
| `cmd+shift+]` | Show the tab after |
| `cmd+shift+u` | Show the next tab that asks for the person |
| `cmd+shift+up` | Move the shown tab one place up |
| `cmd+shift+down` | Move the shown tab one place down |
| `cmd+shift+r` | Rename the shown tab |
| `cmd+j` | Open or close the drawer of the shown tab |
| `cmd+shift+j` | Move the keyboard between the agent and the open drawer |
| `cmd+w` | Close what has the keyboard, which is the settings while they are open |

#### Scenario: A new tab is asked for

- **GIVEN** the tabs A and B, and a viewer that shows A
- **WHEN** the person presses `cmd+t`
- **THEN** a third tab opens, and the viewer shows it

#### Scenario: The menu of the folders is asked for

- **GIVEN** a viewer that shows a tab, and the folder `~/shop` among those used before
- **WHEN** the person presses `cmd+o`
- **THEN** the menu with `~/shop` and `폴더 고르기…` opens, as after a click on the button `열기`

#### Scenario: A place is pressed

- **GIVEN** 11 tabs, and a viewer that shows the tenth
- **WHEN** the person presses one of the keys `cmd+1` to `cmd+9`
- **THEN** the viewer shows the tab at the place that the key names, from the first for `cmd+1` to the ninth for `cmd+9`

#### Scenario: A place without a tab is pressed

- **GIVEN** 3 tabs, and a viewer that shows the first
- **WHEN** the person presses `cmd+5`
- **THEN** the viewer still shows the first, and no program receives a byte

#### Scenario: The tab before is asked for

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+[`
- **THEN** the viewer shows A

#### Scenario: The tab after is asked for

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+]`
- **THEN** the viewer shows C

#### Scenario: The shown tab is moved up

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+up`
- **THEN** the order is B, A, C, and the viewer still shows B

#### Scenario: The shown tab is moved down

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+down`
- **THEN** the order is A, C, B, and the viewer still shows B

#### Scenario: The first tab is moved up

- **GIVEN** the tabs A, B and C, and a viewer that shows A
- **WHEN** the person presses `cmd+shift+up`
- **THEN** the order is A, B, C

#### Scenario: A new name is asked for

- **GIVEN** the tabs A, B and C, and a viewer that shows B
- **WHEN** the person presses `cmd+shift+r`
- **THEN** the name of B is editable in its row

#### Scenario: The drawer is asked for twice

- **GIVEN** a viewer that shows a tab with a closed drawer
- **WHEN** the person presses `cmd+j`, and presses it again after the drawer has opened
- **THEN** the drawer is open after the first press and closed after the second

#### Scenario: The other terminal is asked for

- **GIVEN** a viewer that shows a tab with an open drawer, with the keyboard in the agent terminal
- **WHEN** the person presses `cmd+shift+j`
- **THEN** the keyboard is in the drawer

#### Scenario: The key to close is pressed twice

- **GIVEN** the tabs A and B, and a viewer that shows B, whose agent is `idle` and whose open drawer has the keyboard and a shell that waits at its prompt
- **WHEN** the person presses `cmd+w`, and presses it again after the drawer has closed
- **THEN** the drawer of B is closed after the first press, and B is closed after the second

#### Scenario: The programs ask for every key

- **GIVEN** a tab whose agent and whose drawer program use the kitty keyboard protocol
- **WHEN** the person presses each key of the table, among them `cmd+shift+j` with the drawer closed and `cmd+shift+up` on the first tab
- **THEN** neither program receives a byte for it, apart from those that the spec `window` gives for Command and Shift by themselves
