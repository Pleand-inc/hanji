## MODIFIED Requirements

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
