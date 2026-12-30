## MODIFIED Requirements

### Requirement: The released app for macOS is built at the commit of the release

The workflow of the release builds `Hanji.app` at the pushed commit with `pnpm run bundle`, the build of the spec `window`. When one of its five programs does not name the version of the release and that commit, no release is published.

#### Scenario: The build of the released app

- **WHEN** the job for macOS of `.github/workflows/release.yml` is read
- **THEN** it checks out the pushed commit and builds the app with `pnpm run bundle`, and with no other command

#### Scenario: The four programs of a release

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
