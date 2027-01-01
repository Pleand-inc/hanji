# catalog

## Purpose

The written list of what the window of hanji is made of, kept in the file `catalog/catalog.json` of the repository: its seven layers and the joining rules, the number, the form and the standing of an entry, the entries that it holds, and the check of entries. A person, an agent and a site that shows the design read the same entries.

The words of this spec:

- An entry is one object of a list of the catalogue.
- A component, a token and an example are those of the specs `components`, `design-tokens` and `lisp`.
- The check of entries is a function of the repository that reads a catalogue and the default configuration and returns faults. A test runs it on the committed file.

## Requirements

### Requirement: The catalogue is one file with seven layers and the joining rules

`catalog/catalog.json` is JSON in UTF-8: one object with the keys `services`, `screens`, `scenarios`, `patterns`, `components`, `sharedRules`, `tokens` and `joiningRules` and no other, each a list of entries. The first seven are the layers, from the highest to the lowest, with the letters `G`, `V`, `S`, `P`, `C`, `R` and `T`. The joining rules, with the letter `J`, are no layer. An entry holds these keys and no other:

| Entries | Keys |
| --- | --- |
| All but a token | `number`, `name`, `koreanName`, `standing` |
| A service | `who`, `what`, `screens` |
| A screen | `where`, `patterns` |
| A scenario | `wants`, `steps`, each with `target` and `input`, and `patterns` |
| A pattern and a component | `function`, `examples`, `summary`, `structure` with `sentences`, `tokens` and `slots`, each slot with `name`, `holds` and `allows`, then `use`, `content`, `states`, `behavior` with `sentences`, `accessibility`, `userMustKeep`, and `checks` with `alone` and `joined` |
| A component, beside those | `takes` in its `behavior` |
| A shared rule | `about`, `text`, and `criterion` where it is about accessibility |
| A token | `name`, `use`, and `standsOn` where it is a colour of text |
| A joining rule | `text`, `joins` |

The check of entries returns one fault, which says that the file is no catalogue, for a file that is no such object. In a catalogue it fails on a key that is missing and on one that the table does not give, and names the entry and the key.

#### Scenario: The catalogue as committed

- **WHEN** the check of entries reads `catalog/catalog.json` with the default configuration
- **THEN** it returns no fault, and the file holds the eight keys, each with a list

#### Scenario: Each key of each kind of entry

- **WHEN** the check reads catalogues in each of which one key of the table is taken out of one entry, for each key of a service, a screen, a scenario, a step, a pattern, a component, a slot, a shared rule, a token and a joining rule
- **THEN** it returns for each a fault that names the entry and the key

#### Scenario: A key that the table does not give

- **WHEN** the check reads catalogues in which, one at a time, a service, a screen, a scenario, a pattern, a component, a shared rule, a token and a joining rule hold the key `note`, the shared rule `R-4` holds the key `tokens`, and the pattern `P-1` holds `takes` in its `behavior`
- **THEN** it returns for each a fault that names the entry and the key

#### Scenario: A file that is no catalogue

- **WHEN** the check reads, one at a time, a file that holds a list, one that is cut off in the middle of a string, one whose bytes are no UTF-8, an object without the key `tokens`, an object with a ninth key, and an object whose `components` is an object
- **THEN** it returns one fault for each, which says that the file is no catalogue

### Requirement: The number of an entry is the letter of its layer and a count

Each entry other than a token has a number made of the letter of its list, a hyphen and a count from 1 without a leading zero. The number of a token is `T-` followed by its name. The check of entries fails on a number of another form or with the letter of another list, and names the entry by its name and the number.

#### Scenario: Numbers of another form

- **WHEN** the check reads catalogues in which the component named Button has, one at a time, the numbers `C-01`, `C-0`, `c-2`, `C2` and `P-1`
- **THEN** it returns a fault for each that names Button and the number

#### Scenario: The number of a token

- **WHEN** a component names `T-size-row` among its tokens, and the tokens hold `size-row`
- **THEN** the check returns no fault for it

### Requirement: No two entries share a number

The check of entries fails when two entries have one number, or two tokens one name, and names the number and both entries.

#### Scenario: Two components with one number

- **WHEN** the check reads a catalogue with two components numbered `C-2`, and one with two tokens named `size-row`
- **THEN** it returns a fault that names `C-2` and both names of the components, and one that names `T-size-row`

### Requirement: An entry has an English name and a Korean name

Each entry other than a token has a `name` that is not empty and holds no Hangul, and a `koreanName` that holds a Hangul syllable. No two entries of the patterns and the components share a Korean name, because the name of an example begins with it. The check of entries fails on a name that is not so, and names the entry and the name.

#### Scenario: Names that are not so

- **WHEN** the check reads a catalogue whose component `C-3` has the `name` `단추`, one where it has the `name` `""`, and one where its `koreanName` is `Button`
- **THEN** it returns a fault for each that names `C-3` and the name

#### Scenario: Two entries with one Korean name

- **WHEN** the check reads a catalogue in which `C-2` and `C-3` both have the `koreanName` `단추`, and one in which `P-1` and `C-4` both have `창`
- **THEN** it returns a fault for each that names the two entries and the name

### Requirement: An entry stands as proposed or as ready

The `standing` of an entry is `proposed` or `ready`. A pattern or a component that is ready names its function and one example or more. One that is proposed is written before its code: its `function` is `null`, and its `examples` and its `tokens` are empty. A ready entry is made of ready entries alone: each number in a field that says what it is made of names an entry that is ready. The check of entries fails on another standing, on a ready pattern or component without a function or without an example, on a proposed one with a function, an example or a token, and on a ready entry that is made of a proposed one, and names the entry.

#### Scenario: Each standing that is not allowed

- **WHEN** the check reads a catalogue whose component `C-3` stands as `done`, one where it is ready with the `function` `null`, and one where it is ready with no example
- **THEN** it returns a fault for each that names `C-3`

#### Scenario: A ready pattern without its function or its example

- **WHEN** the check reads a catalogue whose ready pattern `P-1` has the `function` `null`, and one where it names no example
- **THEN** it returns a fault for each that names `P-1`

#### Scenario: A proposed component

- **WHEN** the check reads a catalogue with a fifteenth component that is proposed, written in its eight faces, with the `function` `null`, no example and no token, which no other entry names
- **THEN** it returns no fault for it

#### Scenario: A proposed component with code

- **WHEN** the check reads catalogues in which that fifteenth component, one at a time, names a function, names an example, and names a token
- **THEN** it returns a fault for each that names `C-15`

#### Scenario: A proposed pattern

- **WHEN** the check reads a catalogue with a second pattern that is proposed, written in its eight faces, with the `function` `null`, no example and no token, which no other entry names
- **THEN** it returns no fault for it

#### Scenario: A proposed pattern with code

- **WHEN** the check reads catalogues in which that second pattern, one at a time, names a function, names an example, and names a token
- **THEN** it returns a fault for each that names `P-2`

#### Scenario: A ready entry made of a proposed one

- **WHEN** the check reads a catalogue in which the slot `foot` of the ready `C-4` holds the proposed `C-15`, and one in which a step of the ready `S-2` has `C-15` as its target
- **THEN** it returns a fault that names `C-4` and `C-15`, and one that names `S-2` and `C-15`

#### Scenario: Each other field that names a proposed entry

- **WHEN** the check reads catalogues in which, one at a time, the `screens` of the ready `G-1` hold the proposed `V-2`, the `patterns` of the ready `V-1` and those of the ready `S-1` the proposed `P-2`, the `joins` of the ready `J-1` the proposed `C-15`, and the `input` of a step of `S-1`, the `takes` of `C-3` and the `allows` of a slot of `C-4` the proposed `R-16`, which is about a meaning
- **THEN** it returns a fault for each that names the ready entry and the proposed one

### Requirement: A field that says what an entry is made of names entries of its layer

Such a field holds numbers of the list that the table gives, each of which names an entry of the catalogue.

| Field | Names |
| --- | --- |
| `screens` of a service | screens |
| `patterns` of a screen and of a scenario | patterns |
| `target` of a step | a component |
| `input` of a step, `takes` of a component, `allows` of a slot | shared rules whose `about` is `meaning` |
| `holds` of a slot | components |
| `tokens` of a pattern and of a component | tokens |
| `joins` of a joining rule | components and patterns |

The `standsOn` of a token names tokens by their names, as the spec `design-tokens` says. No component holds itself, in a slot of its own or through the components that its slots hold. The check of entries fails on a number of another list in such a field, on a number that names no entry, on a shared rule about another thing than a meaning in a field of meanings, and on a component that holds itself, and names the entry, the field and the number.

#### Scenario: A number of another layer

- **WHEN** the check reads catalogues in which, one at a time, the `screens` of `G-1` hold `P-1`, the `patterns` of `V-1` hold `C-4`, the `patterns` of `S-1` hold `V-1`, the `target` of a step is `P-1`, the `input` of a step is `C-3`, the `takes` of `C-3` hold `T-size-row`, the `allows` of a slot hold `C-2`, the `holds` of a slot hold `T-size-row`, the `tokens` of `C-3` and those of `P-1` hold `C-2`, and the `joins` of `J-1` hold `R-4`
- **THEN** it returns a fault for each that names the entry, the field and the number

#### Scenario: A number without an entry

- **WHEN** the check reads catalogues in which, one at a time, each field of the table names a number of its list that no entry has, such as `V-9` in the `screens` of `G-1`, `C-29` in the `holds` of a slot of `C-4`, and `T-size-knob` in the `tokens` of `C-3`
- **THEN** it returns a fault for each that names the entry, the field and the number

#### Scenario: A meaning that is no meaning

- **WHEN** the check reads catalogues in which, one at a time, the `takes` of `C-3`, the `allows` of a slot and the `input` of a step name `R-9`, which is about accessibility
- **THEN** it returns a fault for each that names the entry, the field and `R-9`

#### Scenario: A component that holds itself

- **WHEN** the check reads a catalogue in which a slot of `C-2` holds `C-2`, and one in which a slot of `C-2` holds `C-1`, whose slot `mark` holds `C-2`
- **THEN** it returns a fault for each that names `C-2` and the field `holds` of its slot, the first with the number `C-2` and the second with the number `C-1`

### Requirement: A sentence points to entries by their numbers

A sentence is an object with a `text` that holds a letter and with `points`, the numbers of the entries that the text speaks of, of any list. Each word of the text that has the form of the number of an entry is among its points. The summary of a pattern and of a component, `who`, `what`, `where` and `wants`, and the `text` of a shared rule and of a joining rule are one sentence each, and no list. Each face of a pattern and of a component, and each part of its checks, is a list of sentences. A sentence may point to an entry that its text speaks of without its number. The `use` of a token is a text and no sentence: it holds no word of the form of the number of an entry, since the entries that read a token name it in their `tokens`. The check of entries fails on a sentence without `text` or without `points`, on a text without a letter, on a pointer that names no entry, on a number in a text that its points lack, on a list where one sentence is asked, on one sentence where a list is asked, and on a number in the `use` of a token, and names the entry and the pointer or the number.

#### Scenario: A pointer without an entry

- **WHEN** the check reads catalogues in which, one at a time, `C-99`, which is no entry, is among the points of a sentence of the face `use` of `C-3`, of a sentence of the part `alone` of its checks, of the summary of `P-1`, of the `who` of `G-1`, of the `where` of `V-1`, of the `wants` of `S-1`, of the `text` of `R-4` and of the `text` of `J-1`
- **THEN** it returns a fault for each that names the entry and `C-99`

#### Scenario: A number in a text that its points lack

- **WHEN** the check reads catalogues in which, one at a time, a sentence of `C-4` has the text `Each row is a C-1.` and no point, a sentence of `C-1` has the text `It is T-size-row high.` and no point, and the `wants` of `S-1` has the text `They read R-4.` and no point
- **THEN** it returns a fault for each that names the entry and the number

#### Scenario: A pointer that the text does not write

- **WHEN** the check reads a catalogue in which a sentence of `C-4` has the text `Each row shows one tab.` and points to `C-1`
- **THEN** it returns no fault

#### Scenario: Each kind of sentence without a text

- **WHEN** the check reads catalogues in which, one at a time, the `text` is `" "` in the summary of `C-3`, in the summary of `P-1`, in a sentence of a face of `C-3`, in a sentence of a face of `P-1`, in a sentence of each part of the checks of `C-3`, in the `who` and the `what` of `G-1`, in the `where` of `V-1`, in the `wants` of `S-1`, in the `text` of `R-4` and in the `text` of `J-1`, and one in which the `text` of a sentence of `C-3` is `12 - 3.`
- **THEN** it returns a fault for each that names the entry

#### Scenario: A sentence without one of its two keys

- **WHEN** the check reads catalogues in which, one at a time, a sentence of a face of `C-3` has no `points`, and one has no `text`
- **THEN** it returns a fault for each that names `C-3` and the key

#### Scenario: A list where one sentence is asked, and the other way round

- **WHEN** the check reads catalogues in which, one at a time, the `who` of `G-1`, the `wants` of `S-1` and the `text` of `R-4` are a list of one sentence, and the face `use` of `C-3` and the part `alone` of its checks are one sentence and no list
- **THEN** it returns a fault for each that names the entry

#### Scenario: A number in the use of a token

- **WHEN** the check reads a catalogue in which the `use` of the token `size-row` is `The height of C-12.`, and one in which it is `The height of C-1.`
- **THEN** it returns a fault for each that names the token and the number

### Requirement: A pattern and a component are written in eight faces

The entry of a pattern and of a component holds a summary, which is one sentence and no list, and the faces structure, use, content, states, behavior, accessibility, what the user of the part must keep, and checks, the last with the checks of the part alone and of joined parts. Each face, and each of the two parts of the checks, holds one sentence or more. The check of entries fails on a summary that is a list, and on a face, or a part of the checks, without a sentence, and names the entry and the face.

#### Scenario: The entries as committed

- **WHEN** the entries of the pattern and of the 14 components are read
- **THEN** each holds a summary of one sentence, and one sentence or more in each of the seven faces before the checks and in `alone` and `joined`

#### Scenario: A face without a sentence

- **WHEN** the check reads catalogues in which, one at a time, each face of `C-1` and each part of its checks is an empty list
- **THEN** it returns a fault for each that names `C-1` and the face

#### Scenario: A summary of two sentences

- **WHEN** the check reads a catalogue in which the summary of `C-1` is a list of two sentences
- **THEN** it returns a fault that names `C-1` and the summary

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

### Requirement: A pattern and a component name the tokens that change their examples

The `tokens` of a ready pattern or component are the tokens under which the check of the probe of the spec `design-tokens` finds a property of an example of the entry changed, those that reach it through a component that it holds, and that of the background on which its example stands, among them. The check of the components fails on a token that an entry names and that changes none of its examples, and on a token that changes one and that the entry does not name, and names the entry and the token.

#### Scenario: The tokens as committed

- **WHEN** the check runs on the catalogue and the default configuration
- **THEN** it passes: for the pattern and for each of the 20 components the tokens that it names are those that change its examples

#### Scenario: The tokens of the button and of the frame

- **WHEN** the entries of `C-3` and of `P-1` are read
- **THEN** the tokens of `C-3` are `T-size-button`, `T-size-control`, `T-spacing-control`, `T-radius-control`, `T-text-small`, `T-color-text-primary`, `T-color-border-edge`, `T-color-background-hover`, `T-color-background-shown` and `T-color-background-panel`, and those of `P-1` hold `T-size-list`, `T-size-drawer` and `T-color-border-edge` among those of the agent list, and not `T-spacing-bar`

#### Scenario: The tokens of the command palette

- **WHEN** the entries of the pattern and of the 20 components are read
- **THEN** `C-20` alone names `T-size-command-palette` and `T-size-command-field`, and `C-19` and `C-20` alone `T-size-command`

#### Scenario: The token of the gap between the lines of a row

- **WHEN** the entries of the pattern and of the 20 components are read
- **THEN** `C-1`, `C-4`, `C-8`, `C-9`, `C-12`, `C-14`, `C-17` and `P-1` name `T-spacing-lines`, and `C-2`, `C-3`, `C-5`, `C-6`, `C-7`, `C-10`, `C-11`, `C-13`, `C-15`, `C-16`, `C-18`, `C-19` and `C-20` do not

#### Scenario: The tokens of the groups and of the choices

- **WHEN** the entries of the pattern and of the 20 components are read
- **THEN** `C-9` alone names `T-spacing-groups`, `T-spacing-title` and `T-size-page`, `C-9` and `C-18` alone name `T-size-sample` and `T-spacing-sample`, `C-9`, `C-12`, `C-13`, `C-14`, `C-17`, `C-18` and `C-20` alone `T-radius-group`, `C-7` and `C-9` alone `T-size-choice`, `C-8` and `C-9` alone `T-size-wide-choice`, `C-7`, `C-8`, `C-9` and `C-16` alone `T-radius-choice` and `T-color-background-track`, those four and `C-15` alone `T-spacing-track`, `C-8`, `C-9` and `C-15` alone `T-size-switch`, and `C-7`, `C-8`, `C-9`, `C-12`, `C-14`, `C-15`, `C-16`, `C-17`, `C-19` and `C-20` alone `T-color-background-raised`
- **AND** neither `C-7` nor `C-9` names `T-size-button`, and `C-9` does not name `T-spacing-rows`

#### Scenario: A token that is named and not read, and one that is read and not named

- **WHEN** the check runs on a catalogue whose `C-3` names `T-size-row` too, on one whose `C-3` leaves out `T-radius-control`, and on one whose `P-1` leaves out `T-size-list`
- **THEN** it fails and names `C-3` with `T-size-row`, `C-3` with `T-radius-control`, and `P-1` with `T-size-list`

### Requirement: A component goes into a slot that allows what it takes

A slot of a pattern or of a component has a name, the components that it holds, and the meanings that it allows. A component names in `takes` the meanings of the inputs that it takes, and each meaning that a component in one of its slots takes is among them. The check of entries fails on a component that a slot holds when the component takes a meaning that the slot does not allow, and on a component whose `takes` lack a meaning that a component in one of its slots takes, and names the entry of the slot, the slot, the component and the meaning. It reads the entries. That the code puts into a slot what the entry says is checked by the check of joined components of the spec `components`.

#### Scenario: The slots as committed

- **WHEN** the check reads the catalogue
- **THEN** each component that a slot holds takes only meanings that the slot allows, and each component takes what the components in its slots take

#### Scenario: A button in a slot that allows viewing alone

- **WHEN** the check reads a catalogue in which the slot `mark` of `C-1`, which allows no meaning, holds `C-3`, which takes `R-5`
- **THEN** it returns a fault that names `C-1`, `mark`, `C-3` and `R-5`

#### Scenario: A component that leaves out what its slot takes

- **WHEN** the check reads a catalogue in which the `takes` of `C-4` leave out `R-5`, while its slot `head` holds `C-10` and `C-11` and its slot `foot` holds `C-10`
- **THEN** it returns three faults that name `C-4` and `R-5`, one with `head` and `C-10`, one with `head` and `C-11`, and one with `foot` and `C-10`

### Requirement: The token layer is the tokens of `tokens.scm`

The list `tokens` holds one entry for each token of `tokens.scm` and no other, each with its `name` and with `use`, a text that says what the token is used for. An entry of a token of `color-text-` holds `standsOn`, and no other entry does. The check of entries fails on a token of `tokens.scm` without an entry, on an entry without such a token, on a `use` without a letter, and on a `standsOn` that is missing or misplaced, and names the token.

#### Scenario: The tokens as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** the list holds the 66 tokens of `tokens.scm`, each with a text of its use, and the six colours of text with what they stand on

#### Scenario: A token on one side alone

- **WHEN** the check reads the catalogue with a `tokens.scm` that holds one more token, `size-dial`, and then a catalogue with an entry `size-dial` with `tokens.scm` as committed
- **THEN** it returns a fault that names `size-dial` in each case

#### Scenario: A token without a use, and a misplaced `standsOn`

- **WHEN** the check reads three catalogues whose token `size-row` has the `use` `""`, `—` and `12` in turn, one whose `size-row` holds `standsOn`, and one whose `color-text-quiet` holds none
- **THEN** it returns a fault for each that names the token

### Requirement: A shared rule is about one thing, and one about accessibility names its criterion

The `about` of a shared rule is `input`, `meaning`, `accessibility`, `text` or `look`. A rule about accessibility holds `criterion`, the number of a success criterion of WCAG 2.2, such as `1.4.3`, and no other rule does. The check of entries fails on another `about`, on a rule about accessibility without a criterion or with one that WCAG 2.2 does not have, and on a criterion in another rule, and names the rule.

#### Scenario: Rules that are not so

- **WHEN** the check reads a catalogue whose `R-7` is about `colour`, one whose `R-7` has no `criterion`, one whose `R-7` has the `criterion` `9.9.9`, and one whose `R-4` holds a `criterion`
- **THEN** it returns a fault for each that names the rule

### Requirement: The catalogue holds the window, its scenarios and its components

The lists `services`, `screens`, `scenarios`, `patterns`, `components` and `joiningRules` hold these entries and no other, each standing as ready.

| Number | Name | What it is made of |
| --- | --- | --- |
| `G-1` | hanji (한지) | the screen `V-1` |
| `V-1` | Window (창) | the pattern `P-1` |
| `S-1` | Show another tab (다른 탭 보기) | a step on `C-1` with `R-4`, in `P-1` |
| `S-2` | Open a tab (새 탭 열기) | a step on `C-10` with `R-5`, in `P-1` |
| `S-3` | Rename a tab (탭 이름 바꾸기) | a step on `C-1` with `R-6`, in `P-1` |
| `S-4` | Open a tab in another folder (다른 폴더에 탭 열기) | a step on `C-11` with `R-5`, in `P-1` |
| `S-5` | Move a tab (탭 옮기기) | a step on `C-1` with `R-13`, in `P-1` |
| `S-6` | Choose an act for a tab (탭에 할 일 고르기) | a step on `C-1` with `R-14`, in `P-1` |
| `S-7` | Find a word (글 찾기) | a step on `C-6` with `R-15`, in `P-1` |
| `S-8` | Change a setting (설정 바꾸기) | a step on `C-7` with `R-5`, in `P-1` |
| `S-9` | Choose the folder of Claude (Claude 를 시작할 폴더 고르기) | a step on `C-12` and one on `C-13`, each with `R-5`, in `P-1` |
| `S-10` | Find a command (명령 찾기) | a step on `C-20` with `R-15` and one on `C-19` with `R-5`, in `P-1` |
| `P-1` | Window frame (창) | the slot `list`, which holds `C-4` and allows `R-4`, `R-5`, `R-6`, `R-13` and `R-14`, and the slots `terminal` and `drawer`, which hold no component and allow no meaning |
| `C-1` | Row of the list (목록의 줄) | the slot `mark`, which holds `C-2` and allows no meaning. It takes `R-4`, `R-6`, `R-13` and `R-14` |
| `C-2` | Mark of a state (상태의 표시) | no slot. It takes no meaning |
| `C-3` | Button (단추) | no slot. It takes `R-5` |
| `C-4` | Agent list (에이전트 목록) | the slot `rows`, which holds `C-1` and allows `R-4`, `R-6`, `R-13` and `R-14`, the slot `head`, which holds `C-10` and `C-11` and allows `R-5`, and the slot `foot`, which holds `C-10` and allows `R-5`. It takes `R-4`, `R-5`, `R-6`, `R-13` and `R-14` |
| `C-5` | Tab bar (탭 줄) | the slot `end`, which holds `C-3` and allows `R-5`. It takes `R-4` and `R-5` |
| `C-6` | Find bar (찾기 줄) | no slot. It takes `R-15` |
| `C-7` | Choice (고르는 칸) | no slot. It takes `R-5` |
| `C-8` | Row of a setting (설정의 줄) | the slot `control`, which holds `C-7`, `C-15` and `C-16` and allows `R-5`. It takes `R-5` |
| `C-9` | Settings (설정 화면) | the slot `head`, which holds `C-11` and allows `R-5`, the slot `sample`, which holds `C-18` and allows no meaning, and the slot `rows`, which holds `C-8` and `C-17` and allows `R-5`. It takes `R-5` |
| `C-10` | Line of the list (목록의 단추) | no slot. It takes `R-5` |
| `C-11` | Small button (작은 단추) | no slot. It takes `R-5` |
| `C-12` | Row of a folder (폴더의 줄) | no slot. It takes `R-5` |
| `C-13` | Main button (으뜸 단추) | no slot. It takes `R-5` |
| `C-14` | First start (처음 화면) | the slot `folders`, which holds `C-12` and allows `R-5`, the slot `other`, which holds `C-12` and allows `R-5`, and the slot `foot`, which holds `C-13` and allows `R-5`. It takes `R-5` |
| `C-15` | Switch (스위치) | no slot. It takes `R-5` |
| `C-16` | Steps of a size (크기 조절) | no slot. It takes `R-5` |
| `C-17` | Row that opens something (여는 줄) | no slot. It takes `R-5` |
| `C-18` | Sample of the terminal (터미널 견본) | no slot. It takes no meaning |
| `C-19` | Row of a command (명령의 줄) | no slot. It takes `R-5` |
| `C-20` | Command palette (명령 찾기) | the slot `rows`, which holds `C-19` and allows `R-5`. It takes `R-5` and `R-15` |
| `J-1` | Slot and meaning (자리와 입력의 뜻) | joins `P-1`, `C-1`, `C-4`, `C-5`, `C-8`, `C-9`, `C-14` and `C-20` |

The face on behavior of `P-1` says that the keys and the clicks in the regions of its slots `terminal` and `drawer` go to the program of that terminal, as the spec `window` says, because what is drawn there is no component, and that the app lays `C-6` over a terminal, `C-9` in the place of the terminals, `C-14` over the whole window and `C-20` over the upper half of it. The face on use of `C-5` says that the default window does not place it. The face on states of `C-1` names the row whose name is being edited and the row that is dragged and says that no example shows them. The face on content of `C-1` says that the row shows the name and the place text, before the place text the words of a state that asks for the person, and no words of another state, and its face on accessibility that the row is read with the name of the tab, its place text and the name of its state, in that order. The face on what the user of the part must keep of `C-2` says that the thing that holds the mark has the words of the state in its own name, because the mark shows none and the four kinds of waiting share one sign. The face on what the user of the part must keep of `C-3` and of `C-7` says that its words have to fit its width, that of `C-13` that a screen holds one at most, and that of `C-15` that a switch stands for a setting with two values that are read as on and off. The text of `J-1` says that a component goes into a slot only when the slot allows each meaning that the component takes.

#### Scenario: The entries as committed

- **WHEN** the six lists are read
- **THEN** they hold the 34 entries of the table and no other, each ready, with its two names and what the table says it is made of

#### Scenario: What the faces and the joining rule say

- **WHEN** the face on behavior of `P-1`, the face on use of `C-5`, the face on states of `C-1`, the face on what the user must keep of `C-3` and that of `C-7`, and the text of `J-1` are read
- **THEN** the first says of the terminal and of the drawer that the keys and the clicks in its region go to its program, and points to no component for either; the second says that the default window does not place the tab bar; the third names the row whose name is being edited and the row that is dragged and says that no example shows them; the fourth says that the words of a button have to fit its width, and the fifth the same of a choice; and the last says that a component goes into a slot only when the slot allows each meaning that it takes

#### Scenario: What the frame says of what the app lays over it

- **WHEN** the face on behavior of `P-1` is read
- **THEN** it points to `C-6` and says that the app lays it over a terminal, to `C-9` and says that the app lays it in the place of the terminals, to `C-14` and says that the app lays it over the whole window, and to `C-20` and says that the app lays it over the upper half of the window

#### Scenario: What the main button says

- **WHEN** the face on what the user must keep of `C-13` is read
- **THEN** it says that a screen holds one at most

#### Scenario: What the switch says

- **WHEN** the face on what the user must keep of `C-15` is read
- **THEN** it says that a switch stands for a setting with two values that are read as on and off, and points to `C-7` for a setting with other values

#### Scenario: What the faces of the row and of the mark say

- **WHEN** the faces on content and on accessibility of `C-1` and the face on what the user must keep of `C-2` are read
- **THEN** the first says that the row shows the name and the place text, before the place text the words of a state that asks for the person, and no words of another state; the second says that the row is read with the name, the place text and the words of the state, in that order; and the third says that the thing that holds the mark has the words of the state in its own name

### Requirement: The shared rules hold the inputs, the meanings, accessibility, text and look

The list `sharedRules` holds these rules and no other, each standing as ready.

| Number | Name | About |
| --- | --- | --- |
| `R-1` | Pointer and keys (포인터와 키) | input: a part takes a click, a double click, a secondary click, a drag and the pointer over it, and keys through the commands that the keys are bound to |
| `R-2` | A double click and a hover only add (두 번 누르기와 호버는 더하기만) | input: what a double click, a secondary click and a drag do, a key or a click does too, and the pointer over a node shows nothing that is told in no other way |
| `R-3` | A key goes to one place (키는 한 곳으로) | input |
| `R-4` | View (보기) | meaning: changes what the window shows, which are the shown tab and the scroll of a list |
| `R-5` | Run (실행) | meaning: runs a command that changes more than what the window shows |
| `R-6` | Start editing (편집 시작) | meaning: a text becomes a field |
| `R-7` | Contrast of text (글자의 대비) | accessibility, criterion `1.4.3` |
| `R-8` | More than colour (색만으로 말하지 않기) | accessibility, criterion `1.4.1` |
| `R-9` | Size of a target (누를 것의 크기) | accessibility, criterion `2.5.8` |
| `R-10` | Name of a target (누를 것의 이름) | accessibility, criterion `4.1.2` |
| `R-11` | Korean (한국어) | text: the words that the window shows are Korean |
| `R-12` | A new value moves nothing (새 값은 자리를 옮기지 않기) | look: a change of a state changes no place and no size of a node |
| `R-13` | Move (옮기기) | meaning: a drag puts a thing at another place among its neighbours |
| `R-14` | Open a menu (메뉴 열기) | meaning: a secondary click opens a menu of what can be done with a thing |
| `R-15` | Type (글 쓰기) | meaning: a field takes the keys |

#### Scenario: The shared rules as committed

- **WHEN** the list `sharedRules` is read
- **THEN** it holds `R-1` to `R-15` and no other, each ready, with the names and what each is about, and `R-7` to `R-10` with the criteria of the table

### Requirement: The check of entries returns every fault

The check of entries returns one fault for each thing that a requirement of this spec has it fail on, and does not stop at the first.

#### Scenario: Two faults in one catalogue

- **WHEN** the check reads a catalogue in which `C-2` has no Korean name and `C-3` points to `C-99`
- **THEN** it returns two faults, one that names `C-2` and one that names `C-3` and `C-99`
