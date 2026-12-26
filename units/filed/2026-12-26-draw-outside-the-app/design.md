# Design

## Context

`hanji-app` is one crate with a program and a library. Its module `configuration` and the shapes of `pipe` read a configuration, lay a tree out and write a document. The others open the window, draw the terminals, speak with the holder and keep files.

The code that reads and draws leans on the others at four places:

| Module | What it takes | From |
| --- | --- | --- |
| `configuration::options` | the table `Description`, with the options of the fonts, the appearances and the cursor | `app`, `fonts`, `drawing::scene` and `drawing::screen` |
| `configuration::shapes`, `drawn_node` and `document` | the `Shape` that a node is drawn with | `drawing::scene` |
| `configuration::layout` and the colors | the whole part of a number, and what the color of a cell is | `drawing::numbers` and `drawing::look` |
| `configuration::draw` | the list `APPEARANCES` | `configuration::check` |

Twelve modules of `configuration` touch the system or serve a command: `check`, `copy`, `draw`, `folder`, `format`, `guide`, `log`, `on_disk`, `tools`, `utc`, `watching` and `whole_files`.

`Shipped` holds the names and the texts of the shipped files, and `layers_of` builds a configuration from it with or without files of a user. Nothing of it asks where the texts came from, so a caller can give others.

## Decisions

### The drawing gets a crate of its own

`hanji-configuration` holds what reads a configuration and draws it. `hanji-app` takes it and keeps the twelve modules, the ends of the pipe and the drawing of the terminals. The things of the table move into the new crate, which gives them to the app: `description`, `drawn_shape`, `terminal::colors`, `terminal::look`, `whole_numbers` and `drawn_example`. The last one makes the document of one example, and both `hanji draw` and the module call it.

The tests that go through a folder, a command or the window stay in `hanji-app`.

Reason: what a crate does not list among its packages it cannot call, so each build of the app shows that the drawing needs nothing of the system. The build for the web then has no list of what to leave out.

Rejected: conditions in the code of `hanji-app` that leave modules out for the web. Fewer files move, but nothing on a Mac shows a new call of the system in the drawing until the web is built, and each new module needs its condition. A copy of the drawing code for the web, which differs from the app after the first change.

### `wasm-bindgen` hands the texts over

`web/drawing` is a library with one exported function, which gives plain objects of JavaScript through `js-sys`. `web/bindings` is a small program that calls `wasm-bindgen-cli-support` and writes the JavaScript and the types.

Reason: a function that takes texts from JavaScript without it has to deal in pointers, which is `unsafe` code, and the checks refuse that. The library is the usual one for this, and its version is pinned with that of the tool, because the two have to be the same.

A struct that is exported would come out as a class whose memory the caller has to free, and its code holds shared ownership, which the checks refuse too.

Rejected: a program for WASI that reads its input and writes its output, as `hanji draw` does. It needs no package, but Node calls its own support for WASI unstable, and each host would have to bring one.

### The packages of the web are locked apart

`web/` is a workspace of its own, which the workspace at the root leaves out, as it does with the folders of the fuzzing.

Reason: the tool that writes the JavaScript brings a reader and a writer of WebAssembly. The lock file of the app names what the app is built from, and a person who reads it looks for nothing of that.

### One call gives every example, light and dark

`drawings(names, texts)` gives a list. Each entry has `name`, `light` and `dark`.

Reason: who asks wants to know whether a changed file holds, and it holds only when each example can be drawn. The files are read once for both appearances, and a caller needs no second call for the list.

Rejected: one function for the list and one for a drawing, as the two forms of the command. Each call would read the files again, and a fault in one example would show only when it is asked for.

Cost: 92 documents are made for one that is looked at. By the times above that is a third of a second.

### The commands of Claude Code are stood in for

`Shipped` also holds the commands that start Claude Code, which the app makes from the place of the holder. The module gives `claude` alone.

Reason: no drawing shows a command. An empty list is refused as a wrong option, as the trial showed.

### The caller gives the bytes of the module

Reason: a server has the file on its disk, a page gets it over the network, and a test holds it in memory. JavaScript that loads the file by itself would have to know which of them it is in, and it would open a file or ask the network, which the module is not to do.

### A fault of the first example ends the call

Reason: `hanji draw` prints the faults of the files, or that of the one example that it draws. A caller that mends the first finds the next with the next call. Cost: a change that breaks several examples is mended one after another.

### No path of a computer stays in the built files

`web/build.ts` gives the compiler the folder of cargo and the checkout to be replaced by short names, and a test searches the built files for the paths.

Reason: Rust writes the path of a source file into the text of a panic, and a built file is handed on.

### The build asks rustup for its tools

`web/toolchain.ts` asks rustup which cargo belongs to `web/rust-toolchain.toml`, and starts that one.

Reason: on a Mac that has the Rust of Homebrew too, the cargo that a shell finds first may be that one, which has no target for the web.

### The tests ask the app itself

`web/app-with-other-files` is a program for the tests. It runs the code of `hanji draw` with the files that it is given in place of the shipped ones.

Reason: the spec says that a drawing of the module is that of the app, also for changed files, and `hanji draw` knows only the files that it was built with. Cost: the lock file of `web/` also holds the packages of the app.

## What is not decided here

Whether the module is published as a package, and whether it takes the files of a user. Both can be added without a change of `drawings`.

## Domains

The domains `rust`, `webassembly`, `lisp` and `configuration-languages` were read.

## Scenario review

7 requirements with 11 scenarios were searched. The run returned 20 clauses, 9 of them not shown, whole or in part, and 6 behaviors.

Ended: 2026-12-26T07:14:10Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A light and a dark document of each example | | "The files of the repository" names the colors of both |
| The JavaScript runs in Node alone | "in Node and in a browser", in "The module starts from the bytes that a caller gives" | "Node and a page" |
| A name that stands in the list twice | "when a name stands in the list twice", in "Lists that do not fit are refused". A folder holds a name once | "Lists of another length and a name twice" |
| The same document for a changed copy of the files | | "A changed copy" |
| The text of a `log-message` is lost | "SHALL be left out", which allows it, as the proposal says | "A changed copy" |
| The failure holds the lines that `hanji draw` prints | | "A value of a wrong kind and an unknown name" |
| More texts than names | | "Lists of another length and a name twice" |
| Several examples fail | "the lines for the first of them", as the proposal says | "Two examples that fail" |
| The limits for the loading of a file, for calls inside calls, and that they are those of the app | | "What does not end while an example is built" and "What does not end while a file is loaded" |
| A call that was stopped fails as any other and gives no drawing | | the same two |
| An import from the JavaScript of the module for another purpose | "None of them SHALL open a file, ask a network, start a program, read a clock, give a random number or write to a console" | "What the module imports" |
| The JavaScript fetches the module itself | "With them it SHALL read no file and ask no network" | "Node and a page" |
| What the lock file of `web/` holds, and packages of the web by other names | | "The two lock files" |
| The app asks for the target of the web | "No file outside `web/` SHALL ask the toolchain for a target for the web" | "The target" |

Asked:

- none

Dropped:

- none

Not searched: the requirements "Lists that do not fit are refused" and "The module starts from the bytes that a caller gives", and the scenarios of the table.

