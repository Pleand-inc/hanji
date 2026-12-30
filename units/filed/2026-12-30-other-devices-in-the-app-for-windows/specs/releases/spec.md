## MODIFIED Requirements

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
