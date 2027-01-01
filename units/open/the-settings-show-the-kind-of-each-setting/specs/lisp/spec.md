## MODIFIED Requirements

### Requirement: The part `:settings` gets a table for each option

The function of the part `:settings` takes the view and a list with a table for each option that `set-options!` takes, in the order of its table.

| Name in the table of an option | Value |
| --- | --- |
| `:option` | the property of `set-options!` |
| `:value` | the value in force, which for a `:font-size` that can be chosen in the settings is the size that the window draws |
| `:set-in` | `#f` when the option can be chosen in the settings, the path in the folder of the configuration of the file of the user that sets it, or `:default-configuration` while the user told the app to use that one |
| `:refused` | `#t` for `:notifications` while macOS does not allow them, and else `#f` |

#### Scenario: The list of the options

- **WHEN** the user opens the settings, `init.scm` sets `:font-size` to 15 and loads `look/cursor.scm`, which sets `:cursor-shape` to `:bar`, and `settings.scm` sets `:opacity` to 0.9
- **THEN** the function of `:settings` gets a table for each property of `set-options!`, in the order of the table of that form, among them one with `:font-size`, 15 and `"init.scm"`, one with `:cursor-shape`, `:bar` and `"look/cursor.scm"`, and one with `:opacity`, 0.9 and `#f`

#### Scenario: The default configuration is chosen

- **WHEN** the user chose `기본 설정 사용` and opens the settings
- **THEN** each table holds the value of the default configuration and `:default-configuration` as `:set-in`

#### Scenario: macOS does not allow the notifications

- **WHEN** macOS does not allow the notifications, and the settings are open
- **THEN** `:refused` is `#t` in the table of `:notifications` and `#f` in each other

#### Scenario: macOS allows the notifications

- **WHEN** macOS allows the notifications, and the settings are open
- **THEN** `:refused` is `#f` in each table

#### Scenario: A key made the text larger

- **WHEN** the option `:font-size` is 14, and the user presses `cmd+=` twice and opens the settings
- **THEN** the table of `:font-size` holds 16 as its `:value`, and after a click on `+` 17

#### Scenario: The view of the settings

- **WHEN** the part `:settings` of the user returns a text with the `:name` of the first of `:tabs` of its first argument, the first tab is named `결제`, and the settings are opened
- **THEN** the settings show `결제`
