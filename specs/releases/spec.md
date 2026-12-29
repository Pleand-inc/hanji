# releases

## Purpose

States when a version of hanji is released, which files a release holds, and what the readme says of taking one. What the installer for Windows does on a computer is in the spec `installer-for-windows`.

## Requirements

### Requirement: A commit that reaches main is released under its version

A push to `main` starts `.github/workflows/release.yml`, and nothing else starts it. The workflow publishes one release, as the latest one, whose tag is `v` and the version of the workspace in `Cargo.toml`, at the pushed commit. The tag is made with the release and not before it.

#### Scenario: A push to main with a new version

- **WHEN** a commit whose version is new is pushed to `main` while no other run of the workflow goes on
- **THEN** one release more than before is there, it is the latest one, its tag is `v` and that version, and the tag names that commit

#### Scenario: What starts the workflow

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** its one event is a push, the one branch of that event is `main`, and the event names no path, so a push that changes any file starts it

#### Scenario: What makes the tag

- **WHEN** the steps of `.github/workflows/release.yml` are read
- **THEN** the one step that writes to the repository is the one that publishes the release with its files
- **AND** no step pushes a tag, and the one command that makes the release makes the tag too, at the pushed commit

### Requirement: Only a new version is released

A version is new when it is three numbers with dots between them and is higher than the version of each tag that is `v` and three such numbers. No other tag is counted. The workflow looks at that before it builds. For a version that is not new it fails, names the version, and changes no release and no tag.

#### Scenario: A version that is new

- **WHEN** the step that looks at the version runs with the version `0.10.0`, once where no tag is there and once where the tags are `v0.2.0` and `v0.9.1`
- **THEN** it ends with 0 both times

#### Scenario: A version that is not new

- **WHEN** the step runs where the tags are `v0.2.0` and `v0.9.1`, with each of the versions `0.9.1`, `0.2.0`, `0.3.0` and `1.0.0-rc.1`
- **THEN** each run ends with a status other than 0 and names the version

#### Scenario: Tags that are not counted

- **WHEN** the step runs with the version `0.10.0` where the tags are `v0.9.1`, `0.11.0`, which does not begin with `v`, and `vendor-1`, which begins with `v` and is no version
- **THEN** it ends with 0

#### Scenario: Tags that cannot be read

- **WHEN** the step runs where the remote of the repository does not answer
- **THEN** it ends with a status other than 0

#### Scenario: What waits for the look

- **WHEN** the jobs of `.github/workflows/release.yml` are read
- **THEN** the job that builds needs the job of the step, the job that publishes needs the job that builds, and no other job may write to the repository
- **AND** none of those jobs and no step of them holds a condition or `continue-on-error`, so a step that fails ends the run before a release is made

### Requirement: One release is made at a time

All runs of the workflow of the release are of one group of concurrency, so that two of them do not go on at the same time. A run that goes on is not cancelled.

#### Scenario: A push while a release is built

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** all its runs are of one group of concurrency, and a run that goes on is not cancelled

### Requirement: A pull request into main brings a new version

The workflow `.github/workflows/version.yml` runs the same step for a pull request into `main`, and fails when it fails. No pull request into another branch starts it. A pull request whose base is changed to `main` is looked at when it gets its next commit.

#### Scenario: The step of the check

- **WHEN** `.github/workflows/version.yml` and `.github/workflows/release.yml` are read
- **THEN** the one event of the first is a pull request into `main`, whatever files it changes, and its one job holds the step with the same commands as the workflow of the release, without a condition and without `continue-on-error`

#### Scenario: The base of a pull request is changed to main

- **WHEN** `.github/workflows/version.yml` is read
- **THEN** its event names no type, so that a change of the base starts no run and the next commit of the pull request starts one

### Requirement: A release holds the installer for Windows under two names

A release holds three files: `hanji-setup-<version>.exe`, the installer for Windows, `hanji-setup.exe`, the same file under a name that stays from release to release, and `SHA256SUMS`. It holds no file for macOS.

#### Scenario: The files of a release

- **WHEN** the files of a release are listed
- **THEN** they are those three and no other

#### Scenario: The two names

- **WHEN** both installers of a release are downloaded
- **THEN** they have the same bytes

#### Scenario: The address of the newest installer

- **WHEN** a release was published and `https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.exe` is downloaded
- **THEN** the file has the bytes of the `hanji-setup-<version>.exe` of that release

### Requirement: The released programs are built at the commit of the release

The workflow of the release builds the three programs at the pushed commit with the profile `release` and the versions of `Cargo.lock`, by the release of Rust that `.github/workflows/windows.yml` names, and puts the files of the console host beside them with the script that the workflow of the spec `windows` runs. The programs and the console host load no library but those that the requirement `The programs to download need nothing installed` of the spec `windows` allows. When a program does not name the version and the commit, or when the test of the libraries fails, no release is published.

#### Scenario: The build of the programs

- **WHEN** the job of `.github/workflows/release.yml` that builds is read
- **THEN** it puts on its runner the release of Rust that `RUST_RELEASE` of `.github/workflows/windows.yml` names, and builds the three programs with `cargo build --locked --release` and the same flags of the compiler as that workflow
- **AND** after the build and before the installer is made it runs the script of the console host, the comparison of the version and the commit that each program prints, and the test of the libraries that the three programs and the two files of the console host load, each over the files of that build

#### Scenario: The programs of a release

- **WHEN** the installer of a release has run and each of the three installed programs is started with `--version`
- **THEN** each prints `<its name> <the version of the release> <the commit of its tag>`

#### Scenario: A program that is not one of the release

- **WHEN** a built program prints another commit, a built program loads a library that Windows 11 lacks, or a file of the console host loads one, each in turn
- **THEN** no release and no tag of that version is there

### Requirement: A release tells the checksum of each installer

`SHA256SUMS` holds one line for each of the two installers, in the form that `sha256sum --check` reads.

#### Scenario: The installers of a release

- **WHEN** the files of a release are downloaded into one folder and `sha256sum --check SHA256SUMS` is run there
- **THEN** it ends with 0 and names the two installers

#### Scenario: An installer with another byte

- **WHEN** one byte of a downloaded installer is changed and the same command is run
- **THEN** it ends with a status other than 0 and names that installer

### Requirement: The readme says how hanji is installed on Windows

`README.md` holds a section "Installing" before its section "Building the app". For Windows the section gives the address of the newest installer, `https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.exe`, and names Windows 11 on an x86_64 processor as what it runs on. It gives the command that prints the checksum of the downloaded file, and names `SHA256SUMS`, which holds the one to compare it with.

#### Scenario: The address and the computer

- **WHEN** the section is read
- **THEN** it stands before the section "Building the app", gives that address, and names Windows 11 and x86_64

#### Scenario: The checksum of the download

- **WHEN** the command of the section is run in PowerShell in the folder of a downloaded `hanji-setup.exe`
- **THEN** it prints the checksum that `SHA256SUMS` of that release holds for `hanji-setup.exe`

#### Scenario: The checksum to compare with

- **WHEN** the section is read
- **THEN** it says beside that command that `SHA256SUMS` of the release holds the checksum to compare the printed one with

### Requirement: The readme says how the unsigned installer is started

The section "Installing" says that the installer carries no signature, and that Windows therefore shows a warning when it is started for the first time after the download. It names the warning and the two buttons that start the installer then, in English and in Korean. It says that Windows does not start the installer where Smart App Control is on.

#### Scenario: What the section says of the first start

- **WHEN** the section is read
- **THEN** it says that the installer carries no signature and that Windows therefore shows a warning when it is started for the first time after the download, names the warning `Windows protected your PC` and the buttons `More info` and `Run anyway`, each with the text that a Korean Windows shows, and says that the installer does not start where Smart App Control is on

### Requirement: The readme says what an update and a removal leave

The section "Installing" says that a newer version is installed by running its installer, that the tabs that run go on in the holder of the version before, and that the holder of the new version runs after the person signed out of Windows and in again. It says what hanji shows until then: the tabs, with the notice `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` at each start, or, when the new version does not speak the protocol of that holder, `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` in the place of the terminals. It says that neither text tells of a failed update. It says that hanji is removed among the installed apps in the settings of Windows, that the programs of the open tabs end then, and that the two folders `%LOCALAPPDATA%\hanji` and `%APPDATA%\hanji` stay, with what each holds.

#### Scenario: An update

- **WHEN** the section is read
- **THEN** it says that the installer of the newer version is run, that the tabs that run go on in the holder of the version before, and that signing out and in brings the new holder

#### Scenario: What hanji shows until the person signed out

- **WHEN** the section is read
- **THEN** it holds the two texts, says when hanji shows each and that signing out and in ends both, and says that neither tells of a failed update

#### Scenario: A removal

- **WHEN** the section is read
- **THEN** it says where hanji is removed and that the programs of the open tabs end, and that the two folders stay, the one with the tabs and the logs and the one with the configuration

### Requirement: The readme says where the licenses of the libraries are

The section "Licence" of `README.md` says that `THIRD-PARTY-NOTICES.txt` in `%LOCALAPPDATA%\Programs\hanji`, the folder of the installed programs, holds the licenses of the libraries that the programs for Windows link.

#### Scenario: What the readme says of the licenses

- **WHEN** the section "Licence" is read
- **THEN** it names the file, its folder and what it holds

### Requirement: The readme leads a person with a Mac to the build

The first sentence of `README.md` names macOS and Windows as the systems of hanji. The section "Installing" says that a release holds no file for macOS and leads to the section "Building the app". That section keeps what it says of the build on a Mac: the tools that it needs, its commands, and the macOS and the processors that the app runs on.

#### Scenario: What the readme says of macOS

- **WHEN** `README.md` is read
- **THEN** its first sentence names both systems, and the section "Installing" says that a release holds no file for macOS and links to the section "Building the app"

#### Scenario: What the section on the build keeps

- **WHEN** the section "Building the app" is read
- **THEN** it names macOS, Git, Node 26, pnpm, rustup and a compiler for Swift 6.2 or later as what the build needs
- **AND** it gives `git clone --recursive https://github.com/Pleand-inc/hanji.git`, `pnpm install`, `pnpm run bundle --make-certificate` and `pnpm run bundle` in this order
- **AND** it says that the bundle runs on macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor
