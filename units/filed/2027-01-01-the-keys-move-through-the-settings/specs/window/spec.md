## MODIFIED Requirements

### Requirement: A key goes to one place

A pressed key goes to the first of these that takes it, and to no other:

1. a drag of a tab that goes on, which takes Escape alone;
2. an open menu of a command, an open question or an open text field of the app, of which the field of the find bar takes the keys that the spec `finding` names;
3. a binding of the configuration that holds in every app;
4. the first start, which leaves a key with Command to the menu, takes every other key, and does something for Return and for the keys of the spec `moving-by-keys` alone;
5. a binding of the configuration;
6. the menu, when Command is held;
7. the open settings, which take every key that is left and do something for Escape and for the keys of the spec `moving-by-keys` alone, and the open find bar, which does nothing with it;
8. the program, when Control is held;
9. the input method, except for a key with Option that stands for Alt while no composition is open;
10. the program.

On macOS the key that the person gave to the service of hanji comes before all of these, as the spec `quick-terminal` says.

A key with Command that nothing takes does nothing, and no program gets a key with Command.

#### Scenario: A question is open

- **WHEN** the app asks whether to paste several lines, and the user presses Escape
- **THEN** the question closes as if `취소` was pressed, and the program gets nothing

#### Scenario: A text field is open

- **WHEN** the field for the name of a tab is open, and the user presses `a`
- **THEN** the field takes the `a`, and no program gets it

#### Scenario: The configuration binds a key that the field uses

- **WHEN** the configuration binds Option with the left arrow, and the user presses it in the field for the name of a tab
- **THEN** the cursor of the field goes back by a word, and the command does not run

#### Scenario: The configuration binds a key of the menu

- **WHEN** the configuration binds Command-C to an action of its own, and the user presses it
- **THEN** that action runs, and nothing is copied

#### Scenario: The configuration binds keys of the program and of the input method

- **WHEN** the configuration binds Control-G and Option-Return, and the user presses the first, and the second while the composition is `한`
- **THEN** the command of each runs, the program gets `한` and neither key, and no choice of Hanja opens

#### Scenario: The menu takes a key

- **WHEN** Command-C is not bound by the configuration, and the user presses it with a selection
- **THEN** the selection is copied, and the program gets nothing

#### Scenario: A Command key that nothing is bound to

- **WHEN** the user presses Command-U, which neither the configuration nor the menu knows, while the program uses the kitty keyboard protocol
- **THEN** the program gets no byte

#### Scenario: Control goes past the input method

- **WHEN** the input source is Korean and the user presses Control-C
- **THEN** the program gets Control-C, and the input method gets no key

#### Scenario: Option goes past the input method

- **WHEN** Option stands for Alt, the input source is Korean, no composition is open, and the user presses Option-B
- **THEN** the program gets the key, and the input method gets none

#### Scenario: The input method takes a key

- **WHEN** the input source is Korean and the user presses the key `ㅎ`
- **THEN** a composition begins, and the program gets nothing

#### Scenario: The input method leaves a key

- **WHEN** no composition is open and the user presses the up arrow
- **THEN** the program gets the up arrow once

#### Scenario: The settings are open

- **WHEN** the settings are open, and the user presses `a`, Control-C, Return and the key `ㅎ`, and then `cmd+t`
- **THEN** no program gets a byte and no composition begins for the first four, and `cmd+t` opens a tab

#### Scenario: Escape while the settings are open

- **WHEN** the settings are open, and the user presses Escape
- **THEN** the settings close, and no program gets a byte

#### Scenario: Keys under the first start

- **GIVEN** a holder with one tab, and a window that shows the first start
- **WHEN** the user presses `a`, Control-C, Escape, the key `ㅎ`, `cmd+t` and `cmd+o`, and then `cmd+,`
- **THEN** nothing happens for the first six: no program gets a byte, no composition begins, no tab and no menu opens, and the first start stands. `cmd+,` opens the settings

#### Scenario: Return under the first start

- **WHEN** the first start stands, and the user presses Return with Shift held, and then Return alone
- **THEN** the first does nothing, and the second does what `시작` does

#### Scenario: The key of the quick terminal under the first start

- **WHEN** the first start stands, and the user presses the key that the configuration binds to the quick terminal in every app
- **THEN** the quick terminal is shown

#### Scenario: Keys during a drag

- **WHEN** the user drags a row while the settings are open and presses Escape, and in another drag beside a terminal with the keyboard presses `a` and then Escape
- **THEN** each Escape ends the drag, the settings stay open after the first, and the program of the terminal gets the `a` and no byte for Escape

#### Scenario: The find bar is open

- **WHEN** the find bar is open, and the user presses `a` and then Control-C
- **THEN** the field of the find bar holds `a`, nothing happens for Control-C, and no program gets a byte

### Requirement: A menu of a command is a menu of macOS

A menu that a command opens is one of macOS. It opens at the pointer when the command came from a click. Else it opens with its upper left corner at the lower left one of the place that the keys of the spec `moving-by-keys` reached, and at the upper left corner of the terminals when they reached none.

#### Scenario: A menu that does not fit into the window

- **WHEN** a command opens a menu with more items than fit between the pointer and the lower edge of the window
- **THEN** macOS draws the menu past the edge of the window, VoiceOver reads its items as those of a menu, and the window draws no node for it

#### Scenario: A menu of a click

- **WHEN** a secondary click on a row, or a click on the button `▾`, runs a command that opens a menu
- **THEN** the menu stands at the pointer

#### Scenario: A menu of a key or of VoiceOver

- **WHEN** a key, or VoiceOver on a row that is not under the pointer, runs a command that opens a menu, and the keys of the spec `moving-by-keys` reached no place
- **THEN** the menu stands at the upper left corner of the terminals

#### Scenario: A menu while the keys are at a place

- **WHEN** the row `글꼴` of the open settings is reached, and Return on it, or in another case a bound key, runs a command that opens a menu
- **THEN** the upper left corner of the menu stands at the lower left one of that row
