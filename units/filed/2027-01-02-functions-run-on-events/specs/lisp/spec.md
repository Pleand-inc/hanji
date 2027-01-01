## MODIFIED Requirements

### Requirement: Each kind of evaluation may call its own functions only

A call in another kind of evaluation is an error of the kind `not-allowed-here` that names the kind in which the call is allowed. The functions on values and `log-message` are allowed in all three. A function of a moment, as the spec `events` has it, runs as a command does. The function of an example is called as a part is built that is not `:window`: what building such a part allows is allowed in it, and nothing else, so the four places `tab-bar`, `agent-list`, `agent-terminal` and `drawer` are not. `terminal-sample`, which the part `:settings` alone may hold, is allowed in it.

| Functions | Loading | Building a part | Running a command |
| --- | --- | --- | --- |
| `load`, `define-command`, `define-part`, `define-value`, `define-example`, `define-window-example`, `bind-key`, `unbind-key`, `add-hook`, `set-options!` | yes | no | no |
| `row`, `column`, `scroll`, `text`, `turning-sign`, `percent`, `at-most`, `tab-bar`, `agent-list`, `agent-terminal`, `drawer`, `terminal-sample` | no | yes | no |
| `claude-command`, `claude-resume-command` | yes | no | yes |
| `value`, `key-of` | no | yes | yes |
| `view`, `set-value!`, the operations on tabs and on the app | no | no | yes |

A definition at the top of a file may hold a function whose body calls what a later evaluation allows.

#### Scenario: A file opens a tab while it loads

- **WHEN** a form at the top of a file calls `(open-tab)`
- **THEN** loading ends with an error of the kind `not-allowed-here`, and no tab opens

#### Scenario: A part changes something

- **WHEN** a part calls `(set-value! 'wide #t)` or `(close-tab 1)`
- **THEN** its building ends with an error of the kind `not-allowed-here`, and nothing changes

#### Scenario: A command binds a key

- **WHEN** a command calls `bind-key`
- **THEN** the command ends with an error of the kind `not-allowed-here`, and the keys are as they were

#### Scenario: A command and a function of a moment add a function

- **WHEN** a command calls `add-hook`, and in another case a function that `add-hook` added calls it
- **THEN** each ends with an error of the kind `not-allowed-here`, and the functions of the moments are as they were

#### Scenario: Each function of the table where it is not allowed

- **WHEN** each function of the table is called in each kind of evaluation that has a no for it
- **THEN** the evaluation ends with an error of the kind `not-allowed-here` that names the kinds that have a yes

#### Scenario: Each function where it is allowed

- **WHEN** each function of the table is called in each kind of evaluation that has a yes for it, and a function on values in all three
- **THEN** no call is an error of the kind `not-allowed-here`

#### Scenario: A function for a later evaluation

- **WHEN** a file defines a function whose body calls `(open-tab)`, and a command calls that function
- **THEN** loading accepts the file, and the command opens a tab

#### Scenario: The log is written from each kind of evaluation

- **WHEN** a form at the top of a file, a part and a command each call `log-message`
- **THEN** no call is an error, and the log holds the three texts

#### Scenario: The function of an example calls what a part may not

- **WHEN** the function of an example calls each function of the table that has a no for building a part, one in each run of `hanji check`
- **THEN** the check ends with an error of the kind `not-allowed-here` each time, for `load` when the file is loaded and for each other when the example is built

#### Scenario: The function of an example calls what a part may

- **WHEN** the function of an example calls each function of the table that has a yes for building a part but the four places, a function on values and `log-message`
- **THEN** no call is an error of the kind `not-allowed-here`

### Requirement: A refusal is a value with a reason

An operation that the holder or the app refuses gives a refusal. `(refused? x)` tells it from other values, and `(refusal-reason x)` gives its reason as a symbol. The reasons are the results of the specs `tabs` and `holder`, and twelve of the app: `disconnected` when the holder is not reached, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `set-in-a-file`, `default-configuration`, `not-saved`, `not-read`, `quick-terminal`, `no-person` and `person-busy`.

#### Scenario: A command handles a refusal

- **WHEN** the holder refuses a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for this

#### Scenario: A command tests a result that is no refusal

- **WHEN** the holder accepts a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for an opened tab

#### Scenario: Reasons of the holder and of the app

- **WHEN** commands call `refusal-reason` on the refusal of `(open-tab)` with too many tabs, of `(focus :drawer)` with a closed drawer, of `(edit-name 3)` without a text of that name, of `(open-find)` without a tab, of `(used-folders)` while the window shows 회사 맥, of `(open-tab)` in the quick terminal, and of `(save-option :font-size 16)` while `init.scm` sets that option, while `기본 설정 사용` has its check mark, while the folder cannot be written to and while `settings.scm` may not be read, and a function of a moment calls it on that of `(send-text 1 :agent "1")` and, while the person types, on that of `(select-tab 1)`
- **THEN** the calls give `too-many-tabs`, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `quick-terminal`, `set-in-a-file`, `default-configuration`, `not-saved`, `not-read`, `no-person` and `person-busy`

#### Scenario: The connection is lost

- **WHEN** a command calls `(open-tab)` while `:connection` is `:lost`
- **THEN** the call gives a refusal with the reason `disconnected` at once
