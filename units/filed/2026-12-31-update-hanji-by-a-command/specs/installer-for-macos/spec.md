## MODIFIED Requirements

### Requirement: The package puts Hanji.app into the folder of the apps

The package puts `Hanji.app` into `/Applications`, for each user of the Mac, with the files that it was made from. The app belongs to root and to the group of the administrators. An administrator can change it without a password, as they can change an app that they dragged into `/Applications`, and a user who is no administrator can open it and cannot change it. Beside the app and the record that macOS keeps of an installation, the package makes and changes nothing.

#### Scenario: A first installation

- **WHEN** the package is installed on a Mac without hanji
- **THEN** `/Applications/Hanji.app` holds the files of the app that the package was made from, with the same bytes, and no other file, and `codesign --verify --strict` passes for it and for each of its five programs
- **AND** each file and folder of it belongs to root and to the group `admin`, can be read by each user, and can be written by root and by that group alone, and each folder of it can be entered and each of its five programs can be run by each user

#### Scenario: Over an app that root alone can write

- **GIVEN** an installed hanji whose files root alone can write, as the packages up to 0.6.0 left them
- **WHEN** the package is installed
- **THEN** each file and folder of the installed app belongs to root and to the group `admin`, and can be written by root and by that group alone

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

### Requirement: The package starts nothing

The package runs one script of its own, after its files stand in `/Applications`. The script gives `Hanji.app` to the group of the administrators and gives that group the right to write it, and does nothing else. The package starts no program of hanji and offers to start none. The person opens hanji.

#### Scenario: The end of an installation

- **WHEN** the package was installed on a Mac on which no program of hanji ran
- **THEN** no program of hanji runs, and `~/Library/LaunchAgents` holds what it held before

#### Scenario: The scripts of the package

- **WHEN** the package is unpacked and read
- **THEN** its component holds one script, which macOS runs after the files were put in place and which holds two commands and no third, one that gives `Hanji.app` with what is in it to the group `admin` and one that gives the group of these files, and nobody else, the right to write them, neither of which names another place, and the one script of its file `Distribution` is the check of the version of macOS
- **AND** the file `Distribution` names no program to start and no page that offers to open hanji after the installation

### Requirement: The package is tried before it reaches a person

The job of a release for macOS installs its package on its computer and tries what this spec says of an installation, before it hands the package to the job that publishes. The trial installs the package on a Mac without hanji, beside a build in another folder, over an app that root alone can write, over a lower version while hanji runs, and has a lower version installed over it. It then has the installed app update itself with `hanji update --from` and the given package, twice, as an administrator without a password. It checks that the installed app of both versions names one identifier and one certificate as what macOS knows it by. The lower version is made in the run from the same app, and is not handed on. The trial changes `/Applications` with the rights of root, so it runs on a computer of GitHub alone.

#### Scenario: The trial of a release

- **WHEN** the job for macOS of `.github/workflows/release.yml` is read
- **THEN** it runs the trial with the file that it then hands to the job that publishes, and hands on no other package

#### Scenario: The installations of the trial

- **WHEN** the trial runs with a package
- **THEN** it makes a package of the version 0.0.1 from the same app in its run, and installs the given package on the computer without hanji, beside a build in another folder, over an app whose files root alone can write, and over the version 0.0.1 while hanji runs with a tab, and then the version 0.0.1 over the given package
- **AND** the folder that the job hands on holds no package of the version 0.0.1

#### Scenario: The updates of the trial

- **GIVEN** the version 0.0.1 that a package installed while hanji runs with a tab
- **WHEN** the trial runs with a package
- **THEN** it runs `hanji update --from` of the installed app with a folder that holds the given package, without the rights of root, and then once more that of the updated app
- **AND** it looks after each of the two whether the installed app is that of the given package, belongs to the user who ran the command and to the group `admin`, and can be written by them alone, whether `/Applications` holds what it held before, and whether the window, the app, the holder and the shell of the tab are the same processes and no other program of hanji runs

#### Scenario: What macOS knows the app by

- **WHEN** the trial reads what `codesign --display --requirements -` prints for each of the five programs, first of the lower version and then of the package
- **THEN** both name the same identifier and the same certificate for each program, and each program of the package meets what the lower version printed

#### Scenario: A package that fails its trial

- **WHEN** the package of a run puts the app elsewhere, leaves a program out, ends the running hanji, gives a file of the app another owner than root or another group than `admin`, keeps the administrators from writing it, lets a user who is no administrator write it, leaves a file of the version before in the bundle, leaves the mark of the download on the app, installs an app whose start after the update does not show the tab, or installs an app whose `hanji update` leaves the app from before in `/Applications`, gives the new app to another group than `admin`, ends the holder or ends the shell of the tab, each in turn
- **THEN** the trial fails, and so does the run

#### Scenario: The trial on the computer of a person

- **WHEN** the trial is started where `GITHUB_ACTIONS` is not `true`
- **THEN** it ends with an error before it installs or changes anything
