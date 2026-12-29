# windows

## ADDED Requirements

### Requirement: The name of a relay is read on Windows as on macOS

On Windows the option `:relay` of the spec `lisp` is read and checked in a line and in a Scheme file as on macOS.

#### Scenario: One file for both systems

- **WHEN** `%APPDATA%\hanji` holds a file of lines with `set relay relay.example.org` and `set font-size 15`, in another case an `init.scm` with `(set-options! :relay "relay.example.org" :font-size 15)`, and the app is opened
- **THEN** the configuration works, no line is left out, and the terminals are drawn at 15 points

#### Scenario: A name that cannot be a relay on Windows

- **WHEN** `%APPDATA%\hanji` holds a file of lines with `set relay https://relay.example.org` and `set font-size 15`, and the app is opened
- **THEN** the first line is left out with the fault that it has on macOS, and the terminals are drawn at 15 points

#### Scenario: A name that cannot be a relay in a Scheme file on Windows

- **WHEN** `%APPDATA%\hanji` holds an `init.scm` with `(set-options! :relay "https://relay.example.org")`, and the app is opened
- **THEN** loading ends with the error at that string that it has on macOS

### Requirement: hanji on Windows connects to no relay

`hanji-app.exe` and `hanji-holder.exe` open no connection to a relay, also where the configuration names one.

#### Scenario: A line names a relay on Windows

- **GIVEN** a file of lines in `%APPDATA%\hanji` with `set relay relay.example.org`
- **WHEN** the app is opened and runs for a minute
- **THEN** neither program looked up `relay.example.org` or began a connection to it
