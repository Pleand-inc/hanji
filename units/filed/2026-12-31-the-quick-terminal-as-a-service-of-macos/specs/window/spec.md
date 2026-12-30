## RENAMED Requirements

- FROM: `### Requirement: Hanji.app holds its four programs`
- TO: `### Requirement: Hanji.app holds its five programs`

## MODIFIED Requirements

### Requirement: Hanji.app holds its five programs

The bundle `Hanji.app` holds the programs `hanji`, `hanji-app`, `hanji-holder`, `hanji-enclave` and `hanji-service` of the same build, and `hanji-app` holds the configuration that hanji ships. macOS starts `hanji`, which has the window, and `hanji` starts `hanji-app`. The app of this spec is these two programs together. When one of the two ends, the other ends within 1 s. The quick terminal has a second `hanji-app`, whose start and end are in the spec `quick-terminal`. It is of the same build as the `hanji` that runs: where a new build was put in place meanwhile, no `hanji-app` of it serves the quick terminal, which shows the text that the spec `quick-terminal` has for this. `hanji-enclave` reaches the Secure Enclave for the keys of the spec `remote`, and runs only while it answers a request. `hanji-service` offers macOS the service of the spec `quick-terminal`. It is the program of a bundle of its own, `Contents/Helpers/hanji-service.app`, and the other four stand in `Contents/MacOS`. When `hanji-enclave` cannot be started or ends without an answer while a person sets up remote access, the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`, and the person can start the setting up again.

#### Scenario: The programs are of one build

- **WHEN** each of the five programs of one bundle runs with `--version`
- **THEN** the five print the same version and the same commit

#### Scenario: The places of the programs

- **WHEN** the programs in `Hanji.app` are listed
- **THEN** `Contents/MacOS` holds `hanji`, `hanji-app`, `hanji-holder` and `hanji-enclave`, and `Contents/Helpers/hanji-service.app/Contents/MacOS` holds `hanji-service`

#### Scenario: The programs of an opened bundle

- **WHEN** the bundle is opened
- **THEN** `hanji` runs and has the window, and `hanji-app` runs as a child of `hanji`

#### Scenario: A new build is in place at the first press

- **GIVEN** `hanji` that runs with its window, whose quick terminal was not shown yet, and a new build that was put in the place of its bundle since
- **WHEN** the person presses a key of the quick terminal
- **THEN** the quick terminal shows `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요`, the one `hanji-app` that runs then is that of the window, and the window shows its tabs as before

#### Scenario: The program that decides ends

- **WHEN** `hanji-app` is ended from outside while the window shows tabs whose agents work
- **THEN** the window closes and `hanji` ends within 1 s, and the agents work on in the holder

#### Scenario: The program of the window ends

- **WHEN** `hanji` is ended from outside while the window shows tabs whose agents work
- **THEN** `hanji-app` ends within 1 s, and the agents work on in the holder

#### Scenario: The keys are made through the program of the enclave

- **WHEN** a person sets up remote access on a computer with a Secure Enclave
- **THEN** `hanji-enclave` of the bundle was started, and it has ended when the app shows the result

#### Scenario: A signature is made through the program of the enclave

- **GIVEN** a computer on which remote access is set up and `hanji-enclave` does not run
- **WHEN** the computer answers a challenge of the relay with its device key, or its person approves another device
- **THEN** `hanji-enclave` of the bundle was started for that signature, and it has ended when the signature is sent

#### Scenario: The program of the enclave gives no answer

- **WHEN** a person sets up remote access on a computer with a Secure Enclave, and `hanji-enclave` cannot be started or crashes
- **THEN** the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`
- **AND** when the person starts the setting up again and `hanji-enclave` answers, the keys are made

#### Scenario: The bundle is all that a computer has of hanji

- **WHEN** the bundle is opened on a Mac that has no other file of hanji
- **THEN** the window opens with the configuration that hanji ships in force

#### Scenario: The program that decides without the rest of the bundle

- **WHEN** `hanji-app` runs from a folder that holds no other file of the bundle, and the user has no configuration
- **THEN** the configuration that hanji ships is in force

### Requirement: Permissions outlive a build

The five programs of the bundle are signed with a certificate of our own, which no authority issued, so that macOS does not ask again for a permission that the user gave. The certificate is the same for each build on one computer. The releases have one of their own, which is the same for each release. So a person who built hanji on their Mac and moves to a release is asked for each permission once more, and after that not again from release to release.

#### Scenario: The signatures of two builds

- **WHEN** the signatures of the five programs are read in two builds of one computer
- **THEN** the ten name the same certificate, whose issuer is its subject

#### Scenario: The second build

- **WHEN** the user allowed access to the Documents folder and to the microphone with one build, and the next build is installed and started
- **THEN** macOS asks for neither again

#### Scenario: The signatures of two releases

- **WHEN** the signatures of the five programs are read in the packages of two releases
- **THEN** the ten name the same certificate, whose issuer is its subject

#### Scenario: From a build of the person to the releases

- **GIVEN** a Mac on which the user allowed access to the Documents folder and to the microphone with a build that they made there
- **WHEN** the package of a release is installed and hanji uses both, and the package of the next release is installed and hanji uses both again
- **THEN** macOS asks for each of the two once after the first package, and for neither after the second

### Requirement: The product does not name herdr

No program of the bundle holds the name of herdr. The names of its processes stand in the command that compares the memory alone.

#### Scenario: The product does not know herdr

- **WHEN** the files of the five programs of hanji are searched for the name `herdr`
- **THEN** none of them holds it

#### Scenario: The code of the repository is searched

- **WHEN** the files of code of the repository, apart from the tests, are searched for the names of the processes of herdr
- **THEN** the files of the command that compares the memory hold them, and no other file does

### Requirement: One bundle runs on a Mac of either processor

Each of the five programs of the bundle holds the code for a Mac with an Apple processor, `arm64`, and the code for a Mac with an Intel processor, `x86_64`. On a Mac of either processor the bundle opens its window, starts its holder and runs the program of a tab.

#### Scenario: The programs of a build

- **WHEN** the processors that each of the five programs of a build is made for are read
- **THEN** each program names `arm64` and `x86_64`, and no other processor

#### Scenario: A Mac with an Intel processor

- **WHEN** the bundle is opened from the Finder on a Mac with an Intel processor, and a tab is opened whose command is a shell
- **THEN** the window opens, the holder runs, and the tab shows the prompt of the shell

### Requirement: The build takes its Rust tools from rustup

The build of the bundle asks rustup, in the folder `bundle/`, for its `cargo`, and compiles the Rust programs with that `cargo` and with the compiler that stands beside it, once for the target `aarch64-apple-darwin` and once for the target `x86_64-apple-darwin`. It starts no other `cargo`, also for what it reads of the workspace. Libraries of a target that rustup lacked before it was asked do not end the build. When no rustup is found, or rustup ends with an error, the build ends with an error that names rustup, and leaves the bundle from before in place.

#### Scenario: The tools of a build

- **WHEN** the bundle is built on a Mac whose first `cargo` on the path is not that of rustup
- **THEN** the build asks rustup for its `cargo` in the folder `bundle/`, and starts that `cargo` for `hanji-app` and for `hanji-holder`, each for each of the two targets, with the compiler of the same folder named in `RUSTC`

#### Scenario: A path without `cargo`

- **WHEN** the bundle is built on a Mac that has rustup and no `cargo` on the path
- **THEN** the build ends without an error

#### Scenario: A library is missing

- **WHEN** the bundle is built on a Mac whose rustup has the version of Rust that the file names, without the libraries of `x86_64-apple-darwin`
- **THEN** the build ends without an error, and each of the five programs names `arm64` and `x86_64`

#### Scenario: rustup gives no `cargo`

- **WHEN** the bundle is built into a folder that holds a bundle, once where no rustup is found and once where rustup ends with an error when it is asked for its `cargo`
- **THEN** each build ends with an error that names rustup, and the bundle from before is in place

### Requirement: A bundle that lacks a processor is not put in place

Before the build puts the finished bundle in place, it reads the processors of each of the five programs. When a program does not name exactly `arm64` and `x86_64`, because it lacks one of them or names another one, the build ends with an error that names the program and the processors that it found, and leaves the bundle from before in place.

#### Scenario: A program with other processors

- **WHEN** one of the five programs of the finished bundle, each of the five in turn, names `arm64` alone, `x86_64` alone, or `arm64`, `x86_64` and `arm64e`, in a build into a folder that holds a bundle
- **THEN** each such build ends with an error that names that program and the processors that it found, and the bundle from before is in place

### Requirement: A key goes to one place

A pressed key goes to the first of these that takes it, and to no other:

1. a drag of a tab that goes on, which takes Escape alone;
2. an open menu of a command, an open question or an open text field of the app, of which the field of the find bar takes the keys that the spec `finding` names;
3. a binding of the configuration;
4. the menu, when Command is held;
5. the open settings, which take every key that is left and do something for Escape alone, and the open find bar, which does nothing with it;
6. the program, when Control is held;
7. the input method, except for a key with Option that stands for Alt while no composition is open;
8. the program.

On macOS the key that the person gave to the service of hanji comes before all of these, as the spec `quick-terminal` says.

A key with Command that nothing takes does nothing, and no program gets a key with Command.

#### Scenario: A question is open

- **WHEN** the app asks whether to paste several lines, and the user presses Escape
- **THEN** the question closes as if `취소` was pressed, and the program gets nothing

#### Scenario: A text field is open

- **WHEN** the field for the name of a tab is open, and the user presses `a`
- **THEN** the field takes the `a`, and no program gets it

#### Scenario: The configuration binds a key that the field uses

- **WHEN** the configuration binds Option with the left arrow, and the user presses it in the field for the name of a tab
- **THEN** the cursor of the field goes back by a word, and the command does not run

#### Scenario: The configuration binds a key of the menu

- **WHEN** the configuration binds Command-C to an action of its own, and the user presses it
- **THEN** that action runs, and nothing is copied

#### Scenario: The configuration binds keys of the program and of the input method

- **WHEN** the configuration binds Control-G and Option-Return, and the user presses the first, and the second while the composition is `한`
- **THEN** the command of each runs, the program gets `한` and neither key, and no choice of Hanja opens

#### Scenario: The menu takes a key

- **WHEN** Command-C is not bound by the configuration, and the user presses it with a selection
- **THEN** the selection is copied, and the program gets nothing

#### Scenario: A Command key that nothing is bound to

- **WHEN** the user presses Command-U, which neither the configuration nor the menu knows, while the program uses the kitty keyboard protocol
- **THEN** the program gets no byte

#### Scenario: Control goes past the input method

- **WHEN** the input source is Korean and the user presses Control-C
- **THEN** the program gets Control-C, and the input method gets no key

#### Scenario: Option goes past the input method

- **WHEN** Option stands for Alt, the input source is Korean, no composition is open, and the user presses Option-B
- **THEN** the program gets the key, and the input method gets none

#### Scenario: The input method takes a key

- **WHEN** the input source is Korean and the user presses the key `ㅎ`
- **THEN** a composition begins, and the program gets nothing

#### Scenario: The input method leaves a key

- **WHEN** no composition is open and the user presses the up arrow
- **THEN** the program gets the up arrow once

#### Scenario: The settings are open

- **WHEN** the settings are open, and the user presses `a`, Control-C, Return and the key `ㅎ`, and then `cmd+t`
- **THEN** no program gets a byte and no composition begins for the first four, and `cmd+t` opens a tab

#### Scenario: Escape while the settings are open

- **WHEN** the settings are open, and the user presses Escape
- **THEN** the settings close, and no program gets a byte

#### Scenario: Keys during a drag

- **WHEN** the user drags a row while the settings are open and presses Escape, and in another drag beside a terminal with the keyboard presses `a` and then Escape
- **THEN** each Escape ends the drag, the settings stay open after the first, and the program of the terminal gets the `a` and no byte for Escape

#### Scenario: The find bar is open

- **WHEN** the find bar is open, and the user presses `a` and then Control-C
- **THEN** the field of the find bar holds `a`, nothing happens for Control-C, and no program gets a byte

### Requirement: hanji takes keys only while it is active

While another app is active, no key does anything in hanji, except a key of the quick terminal and each key that the person presses while the quick terminal has the keyboard, of which the spec `quick-terminal` tells. No key of the whole system shows the window of this spec. While the window is closed or minimised, no program in it gets a key.

#### Scenario: A bound key in another app

- **WHEN** another app is active, the quick terminal does not have the keyboard, and the user presses a key that the configuration of hanji binds without `global:`
- **THEN** the other app gets the key, no command of hanji runs, and the window of hanji does not come to the front

#### Scenario: A key with `global:` in another app

- **GIVEN** a window of hanji behind the window of another app that is active
- **WHEN** the user presses a key that the configuration binds with `global:`
- **THEN** the window of hanji stays behind that window, and the program of its tab gets no byte

#### Scenario: Other keys in another app

- **WHEN** another app is active, the quick terminal does not have the keyboard, and the user presses `a` and then Option-Space, which the configuration does not bind
- **THEN** no program in hanji gets a byte, and the window of hanji does not come to the front

#### Scenario: hanji is active without a window in view

- **WHEN** hanji is the active app, its window is closed or minimised, and the user types `ls` and Enter
- **THEN** no program gets a byte, also after the window is shown again
