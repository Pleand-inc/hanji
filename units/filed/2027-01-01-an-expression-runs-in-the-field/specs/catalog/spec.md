## MODIFIED Requirements

### Requirement: A pattern and a component name their function

The `function` of a ready pattern or component is the name of the function of the default configuration that builds it. The form that declares each example of a component holds a call of the function of that component. Each part that the default configuration sets is set to the function of an entry: `:window` to that of `P-1`, `:agent-list` to that of `C-4`, `:tab-bar` to that of `C-5`, `:find-bar` to that of `C-6`, `:settings` to that of `C-9`, `:first-start` to that of `C-14` and `:command-palette` to that of `C-20`. The check of entries fails on a name that the default configuration does not define, when two entries name one function, on an example of a component that does not call its function, and on a default part whose function no entry names, and names the entries and the name.

#### Scenario: The functions as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** the function of each of the 21 entries is a name that the default configuration defines, no two are the same, each of the 70 examples of the components calls the function of its component, and the seven default parts are set to the functions of `P-1`, `C-4`, `C-5`, `C-6`, `C-9`, `C-14` and `C-20`

#### Scenario: A function that is not there, and one that is named twice

- **WHEN** the check reads a catalogue in which `C-3` names the function `knob-of`, which the default configuration does not define, and one in which `C-2` and `C-3` name one function
- **THEN** it returns a fault that names `C-3` and `knob-of`, and one that names `C-2`, `C-3` and the function

#### Scenario: Two entries with their functions exchanged

- **WHEN** the check reads a catalogue in which `C-2` names the function of the button and `C-3` that of the mark
- **THEN** it returns faults that name `C-2` and `C-3`, because the examples of `상태의 표시` do not call the function of the button, and those of `단추` not that of the mark

#### Scenario: A default part of a function that no entry names

- **WHEN** the check reads the catalogue with a default configuration that sets the part `:agent-list` to a new function, which no entry names
- **THEN** it returns a fault that names the part and the function

### Requirement: A pattern and a component name their examples

The `examples` of a pattern or a component are the states of its examples, in the order in which the default configuration declares them. The name of an example is the Korean name of its entry, `/`, and the state. A component names examples that `define-example` declares, and a pattern examples that `define-window-example` declares. Each example that the default configuration declares is named by one entry, and each name that an entry gives is an example of the default configuration. The check of entries fails otherwise and names the entry and the example.

#### Scenario: The examples as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** each of the 74 examples of the default configuration is named by one entry, in the order of their declaration, and no entry names another

#### Scenario: An example without an entry, and an entry without its example

- **WHEN** the check reads the catalogue with a default configuration that declares one more example, `단추/지우기`, and then a catalogue whose `C-3` names the state `지우기` with the default configuration as committed
- **THEN** it returns a fault that names `단추/지우기` in each case, the second with `C-3`

#### Scenario: The states in another order

- **WHEN** the check reads a catalogue whose `C-2` names `기다림` before `없음`, which the default configuration declares first
- **THEN** it returns a fault that names `C-2` and `상태의 표시/없음`, the first example that stands after one that is declared later

#### Scenario: An example of the wrong kind

- **WHEN** the check reads the catalogue with a default configuration that declares `단추/새 탭` with `define-window-example`, and with one that declares `창/탭 없음` with `define-example`
- **THEN** it returns a fault that names `C-3` and `단추/새 탭`, and one that names `P-1` and `창/탭 없음`
