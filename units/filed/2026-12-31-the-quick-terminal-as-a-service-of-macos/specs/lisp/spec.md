## MODIFIED Requirements

### Requirement: A key with `global:` is a key of the quick terminal

A key with `global:` before it, as in `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`, is a key that hanji takes from every app on Windows, as the spec `quick-terminal` says. On macOS it works while a window of hanji has the keyboard, and other apps keep it. It is bound to `toggle-quick-terminal` alone, and with another command it is an error of the kind `value` at that command that names `toggle-quick-terminal`. A press of it does what the operation `(toggle-quick-terminal)` does. It runs no function of the configuration, also where the configuration defines a command of that name, and it waits for no command of the main window.

#### Scenario: The key is bound

- **WHEN** a file holds `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`
- **THEN** loading accepts it, and a press of `ctrl+opt+enter` in the main window shows the quick terminal, and one in the quick terminal hides it

#### Scenario: Another command

- **WHEN** a file holds `(bind-key "global:ctrl+opt+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` at `'new-tab` that names `toggle-quick-terminal`

#### Scenario: The configuration defines the command anew

- **WHEN** a file holds `(define-command 'toggle-quick-terminal (lambda () (open-tab)))` and `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`, and the person presses that key in another app on Windows or in the main window on macOS
- **THEN** the quick terminal is shown, and no tab opens

#### Scenario: A command of the main window waits

- **GIVEN** a command of the main window that waits for the answer to `(open-tab)`, which the holder gives after 10 seconds
- **WHEN** the person presses a key with `global:` in that time
- **THEN** the quick terminal is shown before the holder answers, and the command goes on after the answer
