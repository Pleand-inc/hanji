## MODIFIED Requirements

### Requirement: The installer is tried before it reaches a person

Each run of the workflow of the spec `windows` makes an installer from the programs that it built, and runs the tests of the installer with it on its computer. The workflow of the release runs the same tests with the installer that it publishes. The run fails when the installer is not made or one of the tests fails, and the workflow of the release then publishes nothing. The files that the installer is made of lie under `crates/`, so a pull request that changes one of them starts the workflow of the spec `windows`.

#### Scenario: A run for a change of the installer

- **WHEN** a pull request, and a push to `develop`, each in turn, changes the script of the installer
- **THEN** the workflow of the spec `windows` runs, makes the installer from the programs that this run built, and shows the tests of the installer with their results

#### Scenario: An installer that fails its tests, or is not made

- **WHEN** a pull request, a push to `develop` and a push to `main`, each in turn, holds an installer that leaves out one of the seven files, or a script that makes no installer
- **THEN** the runs of the pull request and of the push to `develop` fail, and the run of the push to `main` publishes no release and makes no tag

#### Scenario: The installer of a release

- **WHEN** the job of `.github/workflows/release.yml` that builds for Windows is read
- **THEN** it runs the tests of the installer that the workflow of the spec `windows` runs, with the file that it then hands to the job that publishes
