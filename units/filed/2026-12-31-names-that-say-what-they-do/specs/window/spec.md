## MODIFIED Requirements

### Requirement: A menu of a command is a menu of macOS

A menu that a command opens is one of macOS. It opens at the pointer when the command came from a click, and else at the upper left corner of the terminals.

#### Scenario: A menu that does not fit into the window

- **WHEN** a command opens a menu with more items than fit between the pointer and the lower edge of the window
- **THEN** macOS draws the menu past the edge of the window, VoiceOver reads its items as those of a menu, and the window draws no node for it

#### Scenario: A menu of a click

- **WHEN** a secondary click on a row, or a click on the button `폴더…`, runs a command that opens a menu
- **THEN** the menu stands at the pointer

#### Scenario: A menu of a key or of VoiceOver

- **WHEN** a key, or VoiceOver on a row that is not under the pointer, runs a command that opens a menu
- **THEN** the menu stands at the upper left corner of the terminals
