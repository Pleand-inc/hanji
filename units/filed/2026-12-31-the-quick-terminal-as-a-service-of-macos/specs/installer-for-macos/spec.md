## MODIFIED Requirements

### Requirement: The package puts Hanji.app into the folder of the apps

The package puts `Hanji.app` into `/Applications`, for each user of the Mac, with the files that it was made from. The app belongs to root, and a user who is no administrator can open it and cannot change it. Beside the app and the record that macOS keeps of an installation, the package makes and changes nothing.

#### Scenario: A first installation

- **WHEN** the package is installed on a Mac without hanji
- **THEN** `/Applications/Hanji.app` holds the files of the app that the package was made from, with the same bytes, and no other file, and `codesign --verify --strict` passes for it and for each of its five programs
- **AND** each file and folder of it belongs to root, can be read by each user, and can be written by root alone, and each folder of it can be entered and each of its five programs can be run by each user

#### Scenario: What stands beside the app

- **WHEN** `/Applications` holds another app, and the package is installed
- **THEN** the other app has the files that it had, and `/Applications` has the owner, the group and the mode that it had

#### Scenario: Nothing outside the app

- **WHEN** the package was installed on a Mac without hanji
- **THEN** each file that `pkgutil --files kr.co.salesmaker.hanji.package` lists is `Hanji.app` or a file of it
- **AND** `/Library/LaunchAgents`, `/Library/LaunchDaemons`, `/usr/local/bin` and `~/Library/LaunchAgents` of the user who installed hold what they held before

#### Scenario: What the package holds

- **WHEN** the package is unpacked and read
- **THEN** it holds one component, whose place is `/Applications` and whose one entry at the top is `Hanji.app`

### Requirement: One script makes the package from the app that it is given

One script of `bundle/` makes `hanji-setup-<version>.pkg` from a finished `Hanji.app`, with the version that the property list of the app names. The identifier of the package is `kr.co.salesmaker.hanji.package`, the same for each version. The script changes no file of the app. It makes no package from an app that lacks one of the five programs or whose signature does not hold, and names what it found.

#### Scenario: The package of an app

- **WHEN** the script is run with a finished `Hanji.app` whose property list names the version 1.2.3
- **THEN** it writes one file, `hanji-setup-1.2.3.pkg`, whose component names the version 1.2.3 and the identifier `kr.co.salesmaker.hanji.package`, and the app has the bytes that it had

#### Scenario: An app that is not whole

- **WHEN** the app lacks one of the five programs, or a byte of a file was changed after the signing, each in turn
- **THEN** the script ends with an error that names the program or the file, and writes no package

#### Scenario: What the workflows run

- **WHEN** `.github/workflows/release.yml` and `.github/workflows/installer-for-macos.yml` are read
- **THEN** each builds the app with `pnpm run bundle` and makes the package with that script, and in no other way

### Requirement: One script takes a certificate into a keychain of the run

One script of `bundle/` takes the certificate that the variables `HANJI_BUILD_CERTIFICATE` and `HANJI_BUILD_CERTIFICATE_PASSWORD` hold into a keychain that it makes, so that the build of the bundle finds exactly one certificate `Hanji Build` and signs with it without a question. The key cannot be taken out of that keychain again. The keychains that the computer had stay in use beside the new one. The script leaves no other file with the certificate, and prints neither value. It runs on a computer of GitHub alone.

#### Scenario: The certificate is taken in

- **WHEN** the script was run on a computer of GitHub with the two values that the command for the certificate of the releases wrote, and the bundle is then built there
- **THEN** the build ends with 0, and the five programs name that certificate
- **AND** the list of the keychains holds the new one and each that it held before, no file with the certificate is left beside the keychain, in the folder of the run or in the folder for temporary files, the output of the script holds neither value, and `security dump-keychain` names the one key of the new keychain as one that cannot be exported

#### Scenario: A value that cannot be used

- **WHEN** one of the two variables is not set or empty, the certificate is not base64, the password is another one, or the certificate has another name than `Hanji Build`, each in turn
- **THEN** the script ends with an error that says which of these it met, and names the variable where one is missing
- **AND** its output holds neither value, and no keychain that it made and no file with the certificate is left

#### Scenario: The computer of a person

- **WHEN** the script is run where `GITHUB_ACTIONS` is not `true`
- **THEN** it ends with an error, and it started no `security`

### Requirement: The package is tried before it reaches a person

The job of a release for macOS installs its package on its computer and tries what this spec says of an installation, before it hands the package to the job that publishes. The trial installs the package on a Mac without hanji, beside a build in another folder, over a lower version while hanji runs, and has a lower version installed over it. It checks that the installed app of both versions names one identifier and one certificate as what macOS knows it by. The lower version is made in the run from the same app, and is not handed on. The trial changes `/Applications` with the rights of root, so it runs on a computer of GitHub alone.

#### Scenario: The trial of a release

- **WHEN** the job for macOS of `.github/workflows/release.yml` is read
- **THEN** it runs the trial with the file that it then hands to the job that publishes, and hands on no other package

#### Scenario: The installations of the trial

- **WHEN** the trial runs with a package
- **THEN** it makes a package of the version 0.0.1 from the same app in its run, and installs the given package on the computer without hanji, beside a build in another folder, and over the version 0.0.1 while hanji runs with a tab, and then the version 0.0.1 over the given package
- **AND** the folder that the job hands on holds no package of the version 0.0.1

#### Scenario: What macOS knows the app by

- **WHEN** the trial reads what `codesign --display --requirements -` prints for each of the five programs, first of the lower version and then of the package
- **THEN** both name the same identifier and the same certificate for each program, and each program of the package meets what the lower version printed

#### Scenario: A package that fails its trial

- **WHEN** the package of a run puts the app elsewhere, leaves a program out, ends the running hanji, gives a file of the app another owner than root or lets another user write it, leaves a file of the version before in the bundle, leaves the mark of the download on the app, or installs an app whose start after the update does not show the tab, each in turn
- **THEN** the trial fails, and so does the run

#### Scenario: The trial on the computer of a person

- **WHEN** the trial is started where `GITHUB_ACTIONS` is not `true`
- **THEN** it ends with an error before it installs or changes anything
