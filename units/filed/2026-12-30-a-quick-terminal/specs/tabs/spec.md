# tabs

## MODIFIED Requirements

### Requirement: A tab has one agent terminal and at most one drawer

Every tab has exactly one agent terminal and either no drawer shell or one, and every terminal belongs to exactly one tab, except that of the quick shell of the spec `quick-terminal`, which belongs to none.

#### Scenario: A tab was opened

- **WHEN** a tab was opened and its drawer was not
- **THEN** the tab has one agent terminal and no drawer shell

#### Scenario: The drawer is opened twice

- **GIVEN** a tab whose drawer shell runs
- **WHEN** the drawer is closed and opened again
- **THEN** the tab has one agent terminal and the same one drawer shell

#### Scenario: Two tabs have a drawer shell

- **GIVEN** two tabs whose drawers were opened
- **WHEN** the terminals of both tabs are read
- **THEN** there are four, and each is the agent terminal or the drawer shell of one tab alone

#### Scenario: The quick shell runs beside a tab

- **GIVEN** a tab without a drawer shell, and a quick shell that runs
- **WHEN** the terminals of the tab are read
- **THEN** there is one, its agent terminal
