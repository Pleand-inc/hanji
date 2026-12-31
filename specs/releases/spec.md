# releases

## Purpose

States when a version of hanji is released, which files a release holds, which certificate signs the app for macOS, and what the readme says of taking a release. What the installer for Windows does on a computer is in the spec `installer-for-windows`, and what the package for macOS does is in the spec `installer-for-macos`.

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

A version is new when it is three numbers with dots between them and is higher than the version of each tag that is `v` and three such numbers. No other tag is counted. The workflow looks at that before it builds. For a version that is not new it fails, names the version, and changes no release and no tag. The job that publishes looks at it once more right before it publishes, so that a run whose failed jobs are started again after a higher version was released publishes nothing.

#### Scenario: A run that is started again after a higher version

- **GIVEN** a run of the release of the version `0.4.1` that failed before it published, and a release of the version `0.4.2` that was published after it
- **WHEN** the failed jobs of that run are started again
- **THEN** the job that publishes ends with a status other than 0 and names the version `0.4.1`, and no release and no tag of that version is there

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
- **THEN** they are the job of the step, the job that builds for Windows, the job that builds for macOS and the job that publishes; each of the two that build needs the job of the step, the job that publishes needs both of them, and no other job may write to the repository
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

### Requirement: A release holds the installer for Windows and the package for macOS, each under two names

A release holds five files: `hanji-setup-<version>.exe`, the installer for Windows, `hanji-setup-<version>.pkg`, the package for macOS, `hanji-setup.exe` and `hanji-setup.pkg`, the same two files under names that stay from release to release, and `SHA256SUMS`. When the build or the trial for one of the two systems fails, no release is published.

#### Scenario: The files of a release

- **WHEN** the files of a release are listed
- **THEN** they are those five and no other

#### Scenario: The two names

- **WHEN** both installers for Windows and both packages of a release are downloaded
- **THEN** the two installers have the same bytes, and so have the two packages

#### Scenario: The address of the newest installer

- **WHEN** a release was published and `https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.exe` is downloaded
- **THEN** the file has the bytes of the `hanji-setup-<version>.exe` of that release

#### Scenario: The address of the newest package

- **WHEN** a release was published and `https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.pkg` is downloaded
- **THEN** the file has the bytes of the `hanji-setup-<version>.pkg` of that release

#### Scenario: One of the two systems fails

- **WHEN** a step of the job for macOS fails and the job for Windows passes, and the other way round, each in turn
- **THEN** no release and no tag of that version is there

### Requirement: The released programs are built at the commit of the release

The workflow of the release builds the four programs for Windows at the pushed commit with the profile `release` and the versions of `Cargo.lock`, by the release of Rust that `.github/workflows/windows.yml` names, and puts the files of the console host beside them with the script that the workflow of the spec `windows` runs. The programs and the console host load no library but those that the requirement `The programs to download need nothing installed` of the spec `windows` allows. When a program does not name the version and the commit, or when the test of the libraries fails, no release is published.

#### Scenario: The build of the programs

- **WHEN** the job of `.github/workflows/release.yml` that builds for Windows is read
- **THEN** it puts on its runner the release of Rust that `RUST_RELEASE` of `.github/workflows/windows.yml` names, and builds the four programs with `cargo build --locked --release` and the same flags of the compiler as that workflow
- **AND** after the build and before the installer is made it runs the script of the console host, the comparison of the version and the commit that each program prints, and the test of the libraries that the four programs and the two files of the console host load, each over the files of that build

#### Scenario: The programs of a release

- **WHEN** the installer of a release has run and each of the four installed programs is started with `--version`
- **THEN** each prints `<its name> <the version of the release> <the commit of its tag>`

#### Scenario: A program that is not one of the release

- **WHEN** a built program prints another version, or another commit, a built program loads a library that Windows 11 lacks, or a file of the console host loads one, each in turn
- **THEN** no release and no tag of that version is there

### Requirement: A release tells the checksum of each file to install

`SHA256SUMS` holds one line for each of the two installers and each of the two packages, in the form that `sha256sum --check` reads.

#### Scenario: The installers of a release

- **WHEN** the files of a release are downloaded into one folder and `sha256sum --check SHA256SUMS` is run there
- **THEN** it ends with 0 and names the two installers and the two packages

#### Scenario: An installer with another byte

- **WHEN** one byte of a downloaded installer or package, each in turn, is changed and the same command is run
- **THEN** it ends with a status other than 0 and names that file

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

### Requirement: The readme says what an update and a removal leave on Windows

For Windows the section "Installing" gives the command that runs `hanji update` with the whole place of the program, `"$env:LOCALAPPDATA\Programs\hanji\hanji-app.exe" update`, says that it installs a newer version without a page of the installer, from 0.7.0 on, and that running the installer of the newer version installs it too, that the tabs that run go on in the holder of the version before, and that the holder of the new version runs after the person signed out of Windows and in again. It says what hanji shows until then: the tabs, with the notice `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` at each start, or, when the new version does not speak the protocol of that holder, `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` in the place of the terminals. It says that neither text tells of a failed update. It says that hanji is removed among the installed apps in the settings of Windows, that the programs of the open tabs end then, and that the two folders `%LOCALAPPDATA%\hanji` and `%APPDATA%\hanji` stay, with what each holds.

#### Scenario: An update

- **WHEN** the part of the section on Windows is read
- **THEN** it gives that command, says that no page of the installer comes and which version has the command first, then says that the installer of the newer version is run, that the tabs that run go on in the holder of the version before, and that signing out and in brings the new holder

#### Scenario: What hanji shows until the person signed out

- **WHEN** the part of the section on Windows is read
- **THEN** it holds the two texts, says when hanji shows each and that signing out and in ends both, and says that neither tells of a failed update

#### Scenario: A removal

- **WHEN** the part of the section on Windows is read
- **THEN** it says where hanji is removed and that the programs of the open tabs end, and that the two folders stay, the one with the tabs and the logs and the one with the configuration

### Requirement: The readme says where the licenses of the libraries are

The section "Licence" of `README.md` says that `THIRD-PARTY-NOTICES.txt` holds the licenses of the libraries that the programs link, and where it is: in `%LOCALAPPDATA%\Programs\hanji`, the folder of the installed programs, on Windows, and in `Contents/Resources` of `Hanji.app` on a Mac.

#### Scenario: What the readme says of the licenses

- **WHEN** the section "Licence" is read
- **THEN** it names the file, its folder on each of the two systems and what it holds

### Requirement: The readme keeps the way to build hanji on a Mac

The first sentence of `README.md` names macOS and Windows as the systems of hanji. The section "Installing" gives the package for a Mac and links to the section "Building the app" as the way of who builds hanji from the source. That section keeps what it says of the build on a Mac: the tools that it needs, its commands, and the macOS and the processors that the app runs on.

#### Scenario: What the readme says of macOS

- **WHEN** `README.md` is read
- **THEN** its first sentence names both systems, no sentence of it says that a release holds no file for macOS, and the section "Installing" gives the package for a Mac and links to the section "Building the app" as the way for who builds hanji from the source

#### Scenario: What the section on the build keeps

- **WHEN** the section "Building the app" is read
- **THEN** it names macOS, Git, Node 26, pnpm, rustup and a compiler for Swift 6.2 or later as what the build needs
- **AND** it gives `git clone --recursive https://github.com/Pleand-inc/hanji.git`, `pnpm install`, `pnpm run bundle --make-certificate` and `pnpm run bundle` in this order
- **AND** it says that the bundle runs on macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor

### Requirement: The released app for macOS is built at the commit of the release

The workflow of the release builds `Hanji.app` at the pushed commit with `pnpm run bundle`, the build of the spec `window`. When one of its five programs does not name the version of the release and that commit, no release is published.

#### Scenario: The build of the released app

- **WHEN** the job for macOS of `.github/workflows/release.yml` is read
- **THEN** it checks out the pushed commit and builds the app with `pnpm run bundle`, and with no other command

#### Scenario: The programs of a release

- **WHEN** the package of a release is installed and each of the five programs of `/Applications/Hanji.app` is started with `--version`
- **THEN** each prints `<its name> <the version of the release> <the first 12 digits of the commit of its tag>`

#### Scenario: A program of the app that is not one of the release

- **WHEN** a program of the built app prints another version, another commit or a commit with `-dirty` behind it, each in turn
- **THEN** no release and no tag of that version is there

### Requirement: Every release is signed with the certificate of the releases

The five programs of the released app are signed with the certificate that `HANJI_BUILD_CERTIFICATE` holds. The workflow of the release compares it with the certificate of the package of the release before, which is the release of the highest version among those that hold `hanji-setup.pkg`, and fails when they differ. Where no release holds a package, there is nothing to compare, and the workflow goes on. When GitHub gives neither the list of the releases nor that package, the workflow fails.

#### Scenario: The certificate of the released programs

- **WHEN** the job of the release for macOS built the app after its step took the certificate of `HANJI_BUILD_CERTIFICATE` in
- **THEN** the certificate that each of the five programs of the app names has the fingerprint of that certificate

#### Scenario: The certificate of the release before

- **WHEN** the comparison runs with an app that is signed with the certificate of the package of the release before
- **THEN** it ends with 0

#### Scenario: Another certificate

- **WHEN** the comparison runs with an app that is signed with another certificate of the same name
- **THEN** it ends with an error that says that macOS would ask each person for the permissions again, and no release is published

#### Scenario: The first release with a package

- **WHEN** the comparison runs while no release of the repository holds `hanji-setup.pkg`
- **THEN** it ends with 0 and says that no release has a package yet

#### Scenario: The newest release holds no package

- **WHEN** the comparison runs while the release of the highest version holds no `hanji-setup.pkg` and an earlier one holds it, with an app that is signed with another certificate than that earlier package
- **THEN** it ends with the error of another certificate, and no release is published

#### Scenario: GitHub does not answer

- **WHEN** the comparison runs while the list of the releases or the package answers with the status 500, does not answer, or the package is a file that is no package, each in turn
- **THEN** it ends with an error, and no release is published

### Requirement: One step of the release alone reads the certificate

`HANJI_BUILD_CERTIFICATE` and `HANJI_BUILD_CERTIFICATE_PASSWORD` are secrets of the environment `release` of the repository on GitHub, which only a run for the branch `main` may use. The job of the release for macOS names that environment, and its one step that takes the certificate into a keychain gets the two values. No other step, no other job and no other workflow names the environment or reads one of the secrets. The repository and the organization hold no secret of one of the two names outside that environment.

#### Scenario: Where the secrets are kept

- **WHEN** the secrets of the repository, of the organization and of the environment `release` are listed on GitHub
- **THEN** the environment holds both names, and neither the repository nor the organization holds one of them

#### Scenario: Who reads the secrets

- **WHEN** every file of `.github/workflows` is read
- **THEN** one job names an environment, the job of `.github/workflows/release.yml` that builds for macOS, and the environment is `release`
- **AND** each of the two secrets is read once, for a variable of the one step that takes the certificate in, and no step and no job is given all secrets

#### Scenario: A run for another branch

- **WHEN** a workflow of another branch than `main` holds a job that names the environment `release`
- **THEN** GitHub does not start that job, and the job gets neither value

### Requirement: A release without its certificate publishes nothing

When one of the two secrets is missing or cannot be used, the job for macOS fails before it builds the app, and the workflow publishes no release and makes no tag, for Windows neither. When the secrets are set after that, the failed jobs of the same run can be started again and publish that version.

#### Scenario: The secrets are not set

- **WHEN** a commit with a new version reaches `main` while the environment `release` holds neither secret, one of the two alone, or a certificate that its password does not open, each in turn
- **THEN** the step that takes the certificate in fails and names each secret that is missing or what cannot be used, the app is not built, and no release and no tag of that version is there

#### Scenario: The secrets are set afterwards

- **GIVEN** a run of the release that failed because the secrets were not set
- **WHEN** they are set and the failed jobs of that run are started again
- **THEN** the release of that version is published with its five files

### Requirement: The readme says how hanji is installed on a Mac

For macOS the section "Installing" gives the address of the newest package, `https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.pkg`, and names macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor, as what it runs on. It says that the package puts `Hanji.app` into `/Applications` and asks for the password of an administrator. It gives the command that prints the checksum of the downloaded file, and names `SHA256SUMS`, which holds the one to compare it with.

#### Scenario: The address of the package and the Mac

- **WHEN** the section is read
- **THEN** it gives that address, names macOS 14 and later and both processors, and says where the app is put and that the password of an administrator is asked for

#### Scenario: The checksum of the package

- **WHEN** the command of the section is run in a terminal of macOS in the folder of a downloaded `hanji-setup.pkg`
- **THEN** it prints the checksum that `SHA256SUMS` of that release holds for `hanji-setup.pkg`, and the section names `SHA256SUMS` beside the command

### Requirement: The readme says how the package without a signature of Apple is opened

The section "Installing" says that the package carries no signature of Apple and was not checked by Apple, and that macOS therefore does not open it when it is opened for the first time after the download. It gives the way to open it then: after that first try, in the system settings under `Privacy & Security` press `Open Anyway`, and press `Open` in the warning that comes again. It gives each of these names in English and in Korean. It says that the button is there for about an hour after the try.

#### Scenario: What the section says of the first opening

- **WHEN** the section is read
- **THEN** it says that the package carries no signature of Apple and was not checked by Apple, and that macOS therefore does not open it at the first try
- **AND** it gives the steps in this order: the try, `Privacy & Security` (`개인정보 보호 및 보안`), `Open Anyway` (`그래도 열기`), `Open` (`열기`), and says how long the button is there

### Requirement: The readme says what a newer package does on a Mac

For macOS the section "Installing" gives the command that runs `hanji update` with the whole place of the program, `/Applications/Hanji.app/Contents/MacOS/hanji-app update`, says that it installs a newer version without a page of an installer and without a password of an administrator, from 0.7.0 on, and that a newer version is installed too by opening its package, in the way of the first one, through the system settings, because each downloaded package carries no signature of Apple. It says that hanji and the programs of its tabs go on meanwhile, and that the new version runs when hanji is quit and opened again, with the same tabs. It says that hanji can be missing from `/Applications` after an installation that broke off, and that opening the package again puts it there.

#### Scenario: A newer package

- **WHEN** the part of the section on macOS is read
- **THEN** it gives that command, says that neither a page of an installer nor a password of an administrator comes and which version has the command first, then says that the package of the newer version is opened, that hanji and the programs of the tabs go on, and that quitting hanji and opening it again brings the new version with the same tabs

#### Scenario: An installation that broke off

- **WHEN** the part of the section on a newer package is read
- **THEN** it says that hanji can be missing from `/Applications` after an installation that broke off, and that opening the package again puts it there

#### Scenario: The opening of a newer package

- **WHEN** the part of the section on a newer package is read
- **THEN** it says that each newer package is opened through the system settings as the first one was, and no sentence of the section says that a later package opens without that way

### Requirement: The readme says when macOS asks for the permissions again

The section "Installing" says that a person who built hanji on their Mac and moves to the package is asked by macOS for each permission once more, because the releases are signed with another certificate than their build, and that after that no newer package has macOS ask again.

#### Scenario: From a build to the package

- **WHEN** the part of the section on macOS is read
- **THEN** it says that macOS asks once more for each permission after the move from a build of one's own to the package, names the other certificate as the reason, and says that a newer package does not have macOS ask again
