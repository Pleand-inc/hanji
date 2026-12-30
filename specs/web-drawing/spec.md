# web-drawing

## Purpose

A module for WebAssembly draws the examples of a configuration of hanji where the app does not run, such as in a server of a website. `pnpm run web:build` writes it with its JavaScript and its types. This spec says what the module takes, what it gives and what it does not reach. What a document of an example looks like is said by "A document shows what the app would draw" of `lisp`.

"The files of the repository" are those of the folder `configuration/`, which are shipped with the app.

## Requirements

### Requirement: The module draws each example of the files that it is given

The function `drawings` of the module SHALL take a list of names and a list of texts, the first name with the first text, which are the files of a shipped configuration. It SHALL give one drawing for each example that these files declare, in the order in which `hanji draw --list` lists them, each with the name of the example, its document in light and its document in dark.

#### Scenario: The files of the repository

- **WHEN** `drawings` is called with the names and the texts of the files of the repository
- **THEN** it gives a drawing for each name that `hanji draw --list` prints for a folder without a configuration of the user, in the same order, each with the light colors of the terminal in its light document and the dark ones in its dark document

#### Scenario: A changed file

- **WHEN** `drawings` is called with these files and another value of `:color-background-shown` in `tokens.scm`, and in another case with one more example in `examples.scm`
- **THEN** the documents that hold a shown row bear the other color, and the second call gives one drawing more

#### Scenario: One call after another

- **WHEN** `drawings` is called with a changed file and then with the files as they are
- **THEN** the second call gives what it gives as the first call of a module

### Requirement: A drawing of the module is the document of `hanji draw`

The document of a drawing SHALL be, letter by letter, the one that `hanji draw --appearance light <name>`, and for the dark one `hanji draw --appearance dark <name>`, writes when the same files are shipped. The text of a `log-message` SHALL be left out.

#### Scenario: Each example in both appearances

- **WHEN** each example of the files of the repository is drawn by the module and by `hanji draw`, light and dark
- **THEN** the two documents of each are the same

#### Scenario: A changed copy

- **WHEN** another value of `:size-row` stands in `tokens.scm`, and in another case the function of an example calls `log-message`, and the examples are drawn by the module and by a program of the app that ships these files
- **THEN** the two documents of each are the same, and the module gives the text of the message nowhere

### Requirement: Files that do not hold give no drawing and say where

When the files do not load, `drawings` SHALL give no drawing and SHALL fail with the lines that `hanji draw` prints for the faults, each with the file, the line, the column and what is wrong. When examples fail to build, it SHALL do so with the lines for the first of them.

#### Scenario: A value of a wrong kind and an unknown name

- **WHEN** `drawings` is called with a `tokens.scm` whose token of a color holds a number, in another case with a `window.scm` that calls a function that is not there, and in a third with one that leaves a parenthesis open
- **THEN** each call fails with the lines that `hanji draw` prints when these files are shipped, and gives no drawing

#### Scenario: Two examples that fail

- **WHEN** the files load, and the functions of the third and of the fifth of their examples read a name that their table does not have
- **THEN** the call fails with the lines for the third, and gives none of the other drawings

### Requirement: Lists that do not fit are refused

When the two lists differ in their length, or when a name stands in the list twice, `drawings` SHALL give no drawing, and SHALL fail and say which of the two it is, with the name that stands twice.

#### Scenario: Lists of another length and a name twice

- **WHEN** `drawings` is called with 15 names and 14 texts, in another case with 14 names and 15 texts, and in a third with `tokens.scm` twice
- **THEN** the first two calls fail and say that the lists differ in their length, and the third fails and names `tokens.scm`

### Requirement: The module ends at the limits of the app

A function of the files that does not end, that calls itself deeper than the app allows, or that takes more memory than an evaluation may hold SHALL be stopped at the limits that the app has for the loading of a file and for the building of an example. `drawings` SHALL then fail as for any other fault. A later call SHALL not be touched by it.

#### Scenario: What does not end while an example is built

- **WHEN** `drawings` is called with a file by which an example goes round without an end, in other cases by which it calls itself inside its own call without an end, and makes a list longer without an end
- **THEN** each call fails with the lines that `hanji draw` prints when these files are shipped, which name the place and the limit, and gives no drawing

#### Scenario: What does not end while a file is loaded

- **WHEN** `drawings` is called with a file that goes round without an end at its top, and then with the files as they are
- **THEN** the first call fails with the lines that `hanji draw` prints, and the second gives each drawing

### Requirement: The module reaches nothing outside

The module SHALL import nothing but the functions of its own JavaScript that hand over texts, lists and failures. None of them SHALL open a file, ask a network, start a program, read a clock, give a random number or write to a console.

#### Scenario: What the module imports

- **WHEN** the imports of the built module are listed
- **THEN** they are those of a list that the test holds, each from the JavaScript that was built with it, and none does one of these things

### Requirement: The module starts from the bytes that a caller gives

The JavaScript SHALL start the module from the bytes that a caller gives it, in Node and in a browser. With them it SHALL read no file and ask no network.

#### Scenario: Node and a page

- **WHEN** a script of Node, and in another case a script of a page in a browser, starts the module with its bytes and calls `drawings` with the files of the repository
- **THEN** both get the same drawings, and from the start on neither read a file nor asked the network

### Requirement: The built files name no folder of the person who built them

No file that `pnpm run web:build` writes SHALL hold the path of the home folder of the person who ran it, of the folder in which cargo keeps its crates, or of the checkout.

#### Scenario: A build on a Mac

- **WHEN** `pnpm run web:build` ended, and each file that it wrote is searched for these three paths
- **THEN** none of them is found

### Requirement: Who builds the app needs nothing of the build for the web

The packages that the build for the web takes SHALL be locked in the lock file of `web/`. The app and its tests SHALL be built from none of the packages that are needed for the web alone, neither on macOS nor on Windows. The build of the app SHALL read nothing that the build for the web writes. No file outside `web/` SHALL ask the toolchain for a target for the web, but for a workflow that tests what is built for the web.

Cargo locks what a package takes on every system, also on those for which hanji is not built. The lock file of the app may therefore name a package for the web that no build of the app takes.

#### Scenario: The two lock files

- **WHEN** Cargo builds for the web by the lock file of `web/` and may not change it, and Cargo lists, by the lock file of the app, what the app and its tests are built from on macOS with each of the two processors and on Windows
- **THEN** the build for the web ends with 0, its lock file holds `wasm-bindgen` and `wasm-bindgen-cli-support`, and none of the lists holds a package for the web

#### Scenario: The app is built where the web never was

- **WHEN** the app and its tests are built from a checkout in which the build for the web never ran
- **THEN** the build ends with 0

#### Scenario: The target

- **WHEN** each file of the repository outside `web/` is read, but for the workflows, the documents and the lock files
- **THEN** none names a target for the web, and the workspace at the root holds no package of `web/`
