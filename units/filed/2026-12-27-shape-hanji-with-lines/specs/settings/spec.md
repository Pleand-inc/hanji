## MODIFIED Requirements

### Requirement: The guide says how the configuration is changed

`AGENTS.md` says in Korean what the folder is for, that a value, a colour, a size and a key go into `hanjirc` as a line of the spec `lines`, that a function, a part and a command go into `init.scm` and the files that it loads, that `settings.scm` belongs to the settings, how `hanji lines` lists the lines, `hanji names` the names of the Lisp and `hanji check` tests a change, each with the path of the program that runs, and that a saved file is applied at once. `CLAUDE.md` points to `AGENTS.md`.

#### Scenario: The guide is written

- **GIVEN** a folder of the configuration without the two files
- **WHEN** the person opens an agent in it
- **THEN** `AGENTS.md` names in Korean what the folder is for, `hanjirc` as the place of a value, a colour, a size and a key, `init.scm` and the files that it loads as the place of a function, a part and a command, `settings.scm` as the file of the settings, that the command `lines` lists the lines that can be written, `names` the names of the Lisp and `check` tests a change, each with the path of the running program, and that a saved file is applied at once
- **AND** `CLAUDE.md` holds the line `@AGENTS.md`

### Requirement: A guide for the agent lies in the folder

Before it opens the file or the agent, the app writes `AGENTS.md` and `CLAUDE.md` into the folder of the configuration, each only when it is missing. An `AGENTS.md` that holds exactly what hanji wrote, for another path of the program or in an earlier version, is written anew with the text of this version and the path of the program that runs. A guide that a person changed is left as it is.

#### Scenario: The folder has no guide

- **GIVEN** a folder of the configuration without the two files
- **WHEN** the person opens the file, or an agent
- **THEN** the folder holds `AGENTS.md` and `CLAUDE.md`

#### Scenario: The person changed the guide

- **GIVEN** an `AGENTS.md` that the person wrote, and no `CLAUDE.md`
- **WHEN** they open an agent in the folder
- **THEN** `AGENTS.md` has the bytes that it had, and the folder holds a `CLAUDE.md`

#### Scenario: The guide is there before anything opens

- **GIVEN** a folder of the configuration without the two files, and a start command that prints the names of the files of its folder when it starts
- **WHEN** the person opens an agent, or opens the file
- **THEN** the first output of the agent names `AGENTS.md` and `CLAUDE.md`, or both are in the folder when the app for plain text is asked to open `init.scm`

#### Scenario: The app was moved after it wrote the guide

- **GIVEN** an `AGENTS.md` that hanji wrote while `Hanji.app` was in another folder, and that nobody changed
- **WHEN** the person opens the file, or an agent
- **THEN** `AGENTS.md` names the commands `names` and `check` with the path of the program that runs, and the old path no more

#### Scenario: An earlier version wrote the guide

- **GIVEN** an `AGENTS.md` that an earlier version of hanji wrote, which names `init.scm` and the files that it loads as the place of each change, and that nobody changed
- **WHEN** the person opens the file, or an agent
- **THEN** `AGENTS.md` names `hanjirc` and the command `lines`

#### Scenario: The app was moved after the person added to the guide

- **GIVEN** an `AGENTS.md` that hanji wrote while `Hanji.app` was in another folder, and to which the person added a line
- **WHEN** the person opens the file, or an agent
- **THEN** `AGENTS.md` has the bytes that it had

