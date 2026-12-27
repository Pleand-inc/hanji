## ADDED Requirements

### Requirement: One bundle runs on a Mac of either processor

Each of the four programs of the bundle holds the code for a Mac with an Apple processor, `arm64`, and the code for a Mac with an Intel processor, `x86_64`. On a Mac of either processor the bundle opens its window, starts its holder and runs the program of a tab.

#### Scenario: The programs of a build

- **WHEN** the processors that each of the four programs of a build is made for are read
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
- **THEN** the build ends without an error, and each of the four programs names `arm64` and `x86_64`

#### Scenario: rustup gives no `cargo`

- **WHEN** the bundle is built into a folder that holds a bundle, once where no rustup is found and once where rustup ends with an error when it is asked for its `cargo`
- **THEN** each build ends with an error that names rustup, and the bundle from before is in place

### Requirement: The file of the Rust tools of the bundle names both targets

`bundle/rust-toolchain.toml` names the targets `aarch64-apple-darwin` and `x86_64-apple-darwin`, and the version of Rust that `web/rust-toolchain.toml` names.

#### Scenario: The file of the tools

- **WHEN** `bundle/rust-toolchain.toml` and `web/rust-toolchain.toml` are read
- **THEN** both name the same version of Rust, and `bundle/rust-toolchain.toml` names the targets `aarch64-apple-darwin` and `x86_64-apple-darwin`

### Requirement: A bundle that lacks a processor is not put in place

Before the build puts the finished bundle in place, it reads the processors of each of the four programs. When a program does not name exactly `arm64` and `x86_64`, because it lacks one of them or names another one, the build ends with an error that names the program and the processors that it found, and leaves the bundle from before in place.

#### Scenario: A program with other processors

- **WHEN** one of the four programs of the finished bundle, each of the four in turn, names `arm64` alone, `x86_64` alone, or `arm64`, `x86_64` and `arm64e`, in a build into a folder that holds a bundle
- **THEN** each such build ends with an error that names that program and the processors that it found, and the bundle from before is in place
