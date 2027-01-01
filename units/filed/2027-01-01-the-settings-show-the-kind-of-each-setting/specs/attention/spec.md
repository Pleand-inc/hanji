## MODIFIED Requirements

### Requirement: The option `:notifications` turns the calling off

While the option `:notifications` is `#f`, no tab calls: no notification is given, the icon has no mark, and macOS is not asked for the permission. The rows of the list show their marks as before. When it turns to `#f`, the calls that are open end.

#### Scenario: The calling is off

- **GIVEN** a configuration that sets `:notifications` to `#f`, and an app in which no tab has called yet
- **WHEN** the agent of a tab that nobody looks at reports `blocked`
- **THEN** no notification is given, the icon has no mark, macOS is not asked for the permission, and the row shows `◆`

#### Scenario: The calling is turned off while tabs call

- **GIVEN** two tabs that call
- **WHEN** the person turns the switch of the row `알림` of the settings off
- **THEN** both notifications are taken away, and the icon has no mark

#### Scenario: The calling is turned on again

- **GIVEN** a tab that began to ask while the calling was off
- **WHEN** the person turns the switch of the row `알림` on
- **THEN** that tab does not call, and the next tab that begins to ask does
