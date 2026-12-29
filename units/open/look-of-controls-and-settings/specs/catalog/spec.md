# catalog

## MODIFIED Requirements

### Requirement: A pattern and a component name the tokens that change their examples

The `tokens` of a ready pattern or component are the tokens under which the check of the probe of the spec `design-tokens` finds a property of an example of the entry changed, those that reach it through a component that it holds, and that of the background on which its example stands, among them. The check of the components fails on a token that an entry names and that changes none of its examples, and on a token that changes one and that the entry does not name, and names the entry and the token.

#### Scenario: The tokens as committed

- **WHEN** the check runs on the catalogue and the default configuration
- **THEN** it passes: for the pattern and for each of the nine components the tokens that it names are those that change its examples

#### Scenario: The tokens of the button and of the frame

- **WHEN** the entries of `C-3` and of `P-1` are read
- **THEN** the tokens of `C-3` are `T-size-button`, `T-size-control`, `T-spacing-control`, `T-radius-control`, `T-text-small`, `T-color-text-primary`, `T-color-border-edge`, `T-color-background-hover` and `T-color-background-panel`, and those of `P-1` hold `T-size-list`, `T-size-drawer` and `T-color-border-edge` among those of the agent list, and not `T-spacing-bar`

#### Scenario: The token of the gap between the lines of a row

- **WHEN** the entries of the pattern and of the nine components are read
- **THEN** `C-1`, `C-4`, `C-8`, `C-9` and `P-1` name `T-spacing-lines`, and `C-2`, `C-3`, `C-5`, `C-6` and `C-7` do not

#### Scenario: The tokens of the groups and of the choices

- **WHEN** the entries of the pattern and of the nine components are read
- **THEN** `C-9` alone names `T-spacing-groups` and `T-radius-group`, and `C-7`, `C-8` and `C-9` alone name `T-size-choice`, `T-spacing-track`, `T-radius-choice` and `T-color-background-raised`
- **AND** `C-7` does not name `T-size-button`, and `C-9` does not name `T-spacing-rows`

#### Scenario: A token that is named and not read, and one that is read and not named

- **WHEN** the check runs on a catalogue whose `C-3` names `T-size-row` too, on one whose `C-3` leaves out `T-radius-control`, and on one whose `P-1` leaves out `T-size-list`
- **THEN** it fails and names `C-3` with `T-size-row`, `C-3` with `T-radius-control`, and `P-1` with `T-size-list`

### Requirement: The token layer is the tokens of `tokens.scm`

The list `tokens` holds one entry for each token of `tokens.scm` and no other, each with its `name` and with `use`, a text that says what the token is used for. An entry of a token of `color-text-` holds `standsOn`, and no other entry does. The check of entries fails on a token of `tokens.scm` without an entry, on an entry without such a token, on a `use` without a letter, and on a `standsOn` that is missing or misplaced, and names the token.

#### Scenario: The tokens as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** the list holds the 31 tokens of `tokens.scm`, each with a text of its use, and the five colours of text with what they stand on

#### Scenario: A token on one side alone

- **WHEN** the check reads the catalogue with a `tokens.scm` that holds one more token, `size-knob`, and then a catalogue with an entry `size-knob` with `tokens.scm` as committed
- **THEN** it returns a fault that names `size-knob` in each case

#### Scenario: A token without a use, and a misplaced `standsOn`

- **WHEN** the check reads three catalogues whose token `size-row` has the `use` `""`, `—` and `12` in turn, one whose `size-row` holds `standsOn`, and one whose `color-text-quiet` holds none
- **THEN** it returns a fault for each that names the token

