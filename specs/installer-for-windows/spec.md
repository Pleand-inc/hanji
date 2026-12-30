# installer-for-windows

## Purpose

States what the installer of hanji for Windows puts on a computer, what an update and a removal do while hanji runs, and how the installer is made and tried. When it is released and under which names is in the spec `releases`. What the installed programs do is in the spec `windows`.

## Requirements

### Requirement: The installer puts hanji into a folder of the user

The installer puts `hanji.exe`, `hanji-app.exe`, `hanji-holder.exe`, `hanji-enclave.exe`, `conpty.dll`, `OpenConsole.exe`, `LICENSE-of-the-console-host.txt` and `THIRD-PARTY-NOTICES.txt` into `%LOCALAPPDATA%\Programs\hanji`, beside the files of its uninstaller. It asks for no rights of an administrator, offers no other folder, and installs nothing for the other users of the computer. Windows then lists hanji with its version among the installed apps of the user. Beside that folder, that entry and the one in the start menu, the installer makes nothing: it puts no icon on the desktop, does not change `PATH`, and has nothing start at the sign-in. The holder adds a start of its own when the person opens the computer to other devices, as the spec `windows` says.

#### Scenario: A first installation

- **WHEN** the installer is run for a user without hanji
- **THEN** the folder holds those eight files with the bytes that the installer was made from, the files of the uninstaller and no other file
- **AND** the installed apps of the user hold `hanji` once, with the version of the installer

#### Scenario: The other users

- **WHEN** a user who is an administrator has run the installer
- **THEN** neither the installed apps of the computer nor the start menu of all users holds hanji

#### Scenario: What the installer asks

- **WHEN** the script of the installer is read
- **THEN** it asks for the lowest rights and lets nobody ask for others, and it leaves out the page that asks for a folder

#### Scenario: What the installer does not make

- **WHEN** the installer was run for a user without hanji
- **THEN** the desktop of the user and that of all users hold what they held before, and `PATH` of the user and of the computer has the value that it had
- **AND** no program is added to those that Windows starts at the sign-in, whether by the registry, by the folder of the start menu for it or by a task

### Requirement: The installer starts no program of hanji

The installer starts none of the programs that it installed and offers to start none. The person starts hanji from the start menu.

#### Scenario: The end of an installation

- **WHEN** the installer was run without pages for a user for whom no program of hanji ran, and has ended
- **THEN** no program of hanji runs

#### Scenario: The last page of the installer

- **WHEN** the script of the installer is read
- **THEN** it names no program that is started or offered for a start at the end

### Requirement: The notices name each library that the installed programs link

`THIRD-PARTY-NOTICES.txt` names each library that one of the four programs of the installer links on Windows, the standard library of Rust among them, with its version and the texts of its license. It names no library that only a test, a build or another system uses.

#### Scenario: A library that a program links

- **WHEN** the `THIRD-PARTY-NOTICES.txt` of an installer is compared with the libraries that each of the four programs links on Windows
- **THEN** it names each of them once, the standard library of Rust among them, with its version and the texts of its license

#### Scenario: A library that no program links on Windows

- **WHEN** the same file is searched for `cap`, which a test alone uses, for `syn`, which a build alone uses, and for `nix`, which hanji links on macOS alone
- **THEN** it names none of the three

### Requirement: hanji has an entry in the start menu

After an installation the start menu of the user holds one entry `hanji`, which starts the installed `hanji.exe`.

#### Scenario: The entry is opened

- **WHEN** hanji was installed twice, and the entry is opened while no holder runs for the user
- **THEN** the start menu of the user holds one entry `hanji`, the window of hanji is shown, and the `hanji.exe`, the `hanji-app.exe` and the `hanji-holder.exe` that run are those of the installed folder

### Requirement: An installer replaces the installed version in its folder

Run for a user who has hanji, the installer puts its files in the places of the installed ones, whichever of the two versions is higher. One hanji is installed afterwards. A start at the sign-in that the holder wrote stays.

#### Scenario: A higher version

- **WHEN** the version 0.3.0 is installed and the installer of 0.4.0 is run
- **THEN** the eight files in the folder are those of 0.4.0, and the installed apps hold `hanji` once, with 0.4.0

#### Scenario: A lower version

- **WHEN** the version 0.4.0 is installed and the installer of 0.3.0 is run
- **THEN** the eight files in the folder are those of 0.3.0, and the installed apps hold `hanji` once, with 0.3.0

#### Scenario: A computer that is open to other devices is updated

- **GIVEN** an installed hanji with a start at the sign-in
- **WHEN** the installer of another version has run
- **THEN** that start has the command that it had

### Requirement: An installation ends no program of hanji

The window, the app, the holder and the programs of the tabs that run while the installer runs go on, and the installer asks for none of them to be closed. It moves the installed files, also those of a running program, into a folder of its own inside the folder `replaced` of the installed folder, and puts its own files in their places. So a file that a program still uses there stands in the way of no later installation. The next start of hanji is the installed version, which attaches to the holder that runs as the requirement `An app without a holder starts one on Windows` of the spec `windows` says.

#### Scenario: A tab runs while hanji is updated

- **GIVEN** an installed hanji whose tab runs `cmd.exe`, in which `echo before-the-update` was typed with Enter, and whose window was closed
- **WHEN** the installer of another version is run, and hanji is then opened
- **THEN** the installer ended with 0, the holder and the `cmd.exe` are the same processes as before, and the window shows the line `before-the-update`
- **AND** the `hanji.exe` and the `hanji-app.exe` that run are those of the installed version, and the `hanji-holder.exe`, the `conpty.dll` and the `OpenConsole.exe` of the version before, which the holder and its tab use, lie in a folder inside `replaced`

#### Scenario: The holder of before runs through two updates

- **GIVEN** an installed hanji that was updated while its holder ran with a tab, so that the holder runs from a folder inside `replaced`
- **WHEN** the installer of a third version is run
- **THEN** it ends with 0, the holder and the program of the tab are the same processes as before both updates, and the eight files of the installed folder are those of the third version

#### Scenario: Nobody is asked to close a program

- **WHEN** the script of the installer is read
- **THEN** it has Inno Setup look neither for programs that use an installed file, with `CloseApplications=no`, nor for a running hanji, with no `AppMutex`, so that no page asks to close a program, also while one runs
- **AND** no message that the script itself holds asks to close a program

#### Scenario: The window is open while hanji is updated

- **WHEN** the installer of another version is run while the window of the installed hanji shows a tab with `cmd.exe`, and `echo after-the-update` is then typed in that window with Enter
- **THEN** the window, the app and the holder are the same processes as before, and the window shows the line `after-the-update`

#### Scenario: A tab is opened in the holder of before

- **WHEN** the holder of the version before still runs after an update, and a new tab with the command `cmd.exe` is opened
- **THEN** that holder starts the `cmd.exe`, and the window shows its prompt

#### Scenario: A tab of before tells its place after the update

- **WHEN** the holder of the version before still runs after an update, and a program in the agent terminal of a tab from before the update runs the program that its `HANJI_HOLDER` names with `tell` and the input `{"place": "shop"}`
- **THEN** the command ends with 0, and the place text of the tab is `shop`

#### Scenario: A holder of another folder runs

- **WHEN** a holder that was started from another folder than the installed one runs with a tab, and hanji is installed for the first time and opened from the start menu
- **THEN** the holder is the same process as before, its file is where it was, and the window shows its tab

### Requirement: The files of a version before stay while a program uses them

An installer deletes from the folder `replaced` each file that no running program uses, also one that an installation before put there. It takes away each folder inside `replaced` that is then empty, and `replaced` itself when it holds nothing.

#### Scenario: No program of hanji runs

- **WHEN** hanji is updated while none of its programs runs
- **THEN** the installed folder holds no folder `replaced`

#### Scenario: One file of before is in use

- **WHEN** hanji is updated while its holder runs without a tab and no other of its programs runs
- **THEN** `replaced` holds one folder, and that folder holds the `hanji-holder.exe` of the version before and none of the six other files

#### Scenario: The holder of before has ended

- **GIVEN** an update that left the file of a running holder in a folder inside `replaced`
- **WHEN** that holder has ended, and an installer is run
- **THEN** the installed folder holds no folder `replaced`

### Requirement: A file that cannot be moved leaves the installed version whole

When one of the installed files cannot be moved, the installer puts back those that it moved, changes nothing else, says `hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요`, and ends with a status other than 0.

#### Scenario: Another program holds a file

- **GIVEN** an installed hanji, and a program that holds its `OpenConsole.exe` open and shares it with nobody
- **WHEN** the installer of another version is run
- **THEN** it says that text and ends with a status other than 0, the eight files are at their places with the bytes that they had, and the installed apps hold the version of before

### Requirement: An installer completes an installation that was broken off

An installer that is run after an earlier one ended before all its files were in their places puts all of its files in their places.

#### Scenario: A folder that lacks files

- **GIVEN** an installed folder that holds the files of the version before in a folder inside `replaced`, and that lacks `hanji-app.exe` and `conpty.dll`
- **WHEN** the installer is run
- **THEN** it ends with 0, and the folder holds its eight files

### Requirement: The installer runs on Windows 11 on x86_64 alone

On a Windows for another processor, one that can run programs for x86_64 among them, and on a Windows before Windows 11, the installer says `hanji를 설치하지 못했어요. x64 기반 프로세서를 쓰는 Windows 11에서 설치해 주세요` and installs nothing.

#### Scenario: What the installer asks of Windows

- **WHEN** the script of the installer is read
- **THEN** it allows a Windows for x86_64 alone, without those that run its programs by emulation, and names the build 22000, the first one of Windows 11, as the lowest

#### Scenario: What the installer says on another Windows

- **WHEN** the messages in the script of the installer are read
- **THEN** the one for another processor and the one for a Windows before Windows 11 are both that text

### Requirement: The pages of the installer are in Korean

The installer and the uninstaller speak Korean, as the window of hanji does, in whatever language Windows is.

#### Scenario: The language of the installer

- **WHEN** the script of the installer is read
- **THEN** it names Korean as its one language, which the pages of the installer and those of the uninstaller take, and each message that the script itself holds is in Korean

### Requirement: The uninstaller takes hanji away and leaves the tabs and the settings

The uninstaller ends each program that runs from the installed folder, and the programs of the tabs end with the holder. It then takes away the installed files, the folder `replaced`, the entry in the start menu, hanji among the installed apps, the start at the sign-in that the holder wrote, and the key `Software\Classes\AppUserModelId\kr.co.salesmaker.hanji` that the window program writes in the registry of the user. The folders `%LOCALAPPDATA%\hanji`, with the tabs and the logs, and `%APPDATA%\hanji`, with the configuration, stay. A program of hanji that runs from another folder goes on. The start at the sign-in goes also when it names a hanji of another folder, whose holder writes it again when it starts. What lies outside the files stays: the keys in the TPM and in Windows Hello, and the place of the computer in its groups. So a hanji that is installed later is the same device, open to others as it was.

#### Scenario: hanji is removed while a tab runs

- **GIVEN** an installed hanji with an open window and a tab that runs `cmd.exe`, whose holder is one from before an update, a start of hanji at the sign-in, and a file `hanjirc` of the user
- **WHEN** the uninstaller has ended
- **THEN** no program of the installed hanji and not that `cmd.exe` runs, and the installed folder, the entry in the start menu, the entry among the installed apps, that start and that key are not there
- **AND** `%APPDATA%\hanji\hanjirc` has the bytes that it had, and `%LOCALAPPDATA%\hanji` holds the records of the tab and the logs

#### Scenario: hanji is installed again on a computer of a group

- **WHEN** hanji is removed from a computer that is open to the devices of a group, and installed and opened again
- **THEN** the computer is in that group with the keys that it had, and is open to its devices

#### Scenario: A holder of another folder

- **WHEN** the uninstaller is run while a holder that was started from another folder runs with a tab
- **THEN** that holder and the program of its tab are the same processes as before

### Requirement: The uninstaller asks before it ends the tabs

Before it ends a program or takes anything away, the uninstaller asks `hanji를 제거할까요? 열린 탭의 프로그램이 모두 끝나요. 탭 기록과 설정은 남아요`. It asks each time that it is started without the word `/VERYSILENT`, also when no program of hanji runs. When the person answers no, nothing changes. Started with that word, it does not ask.

#### Scenario: The person answers no

- **WHEN** the uninstaller is started while the window of hanji shows a tab that runs, and the person answers no to its question
- **THEN** the question was `hanji를 제거할까요? 열린 탭의 프로그램이 모두 끝나요. 탭 기록과 설정은 남아요`
- **AND** the window, the app, the holder and the program of the tab are the same processes as before, and the installed files, the entry in the start menu, hanji among the installed apps, the start at the sign-in and the key that the window program wrote in the registry are as they were

#### Scenario: No program of hanji runs

- **WHEN** the uninstaller is started without `/VERYSILENT` while no program of hanji runs
- **THEN** it asks the same question, and the installed files are at their places as long as nobody has answered

#### Scenario: No question is asked for

- **WHEN** the uninstaller is started with `/VERYSILENT` while a tab runs
- **THEN** it shows no question, ends with 0, and hanji is not installed

### Requirement: One script makes the installer from the programs that it is given

One script of the repository makes `hanji-setup-<version>.exe`, with the version of the workspace in `Cargo.toml`, from a folder that holds the four programs, the two files of the console host and its license. It writes the eighth file, `THIRD-PARTY-NOTICES.txt`, itself. When one of the seven files of the folder is missing it fails and makes no installer. The workflow of the spec `windows` and the workflow of the release both run it.

#### Scenario: The installer of a folder

- **WHEN** the script is run with a folder that holds the seven files and others beside them, such as the files that a build leaves and a `THIRD-PARTY-NOTICES.txt` with another text
- **THEN** it writes one installer whose name holds the version of `Cargo.toml`, and that installer puts the seven files of that folder and the `THIRD-PARTY-NOTICES.txt` that the script wrote on a computer, and none of the others

#### Scenario: A file of hanji is missing

- **WHEN** the folder lacks one of the seven files, each in turn
- **THEN** the script fails, names that file, and makes no installer

#### Scenario: What the workflows run

- **WHEN** `.github/workflows/windows.yml` and `.github/workflows/release.yml` are read
- **THEN** each makes the installer with that script and in no other way

### Requirement: No installer is made without the license of a library

When the package of a library that a program links holds no text of its license, the script takes the text that the repository keeps for that version of the library. When the repository keeps none, the script fails, names the library and its version, and makes no installer.

#### Scenario: The repository keeps the text

- **WHEN** the package of a linked library holds no text of its license, as that of `windows-permissions` 0.2.4, and the repository keeps one for that version
- **THEN** the `THIRD-PARTY-NOTICES.txt` of the installer names the library with the kept text

#### Scenario: Nobody has the text

- **WHEN** the package of a linked library holds no text of its license, and the repository keeps one for another version of it alone
- **THEN** the script fails, names the library and its version, and makes no installer

### Requirement: The compiler of the installer is taken by its hash

The script that makes the installer takes the compiler of Inno Setup from one release, whose address and hash it names, and uses no Inno Setup that the computer holds. It refuses a file with another hash before it starts it, and then makes no installer.

#### Scenario: The compiler that makes the installer

- **WHEN** the script is read
- **THEN** it names one address, that of a file of one release of Inno Setup, and one hash
- **AND** the compiler that it starts comes from the file that it took from that address, and it looks for no Inno Setup on the computer

#### Scenario: Another file in the place of the compiler

- **WHEN** the file that arrives for the compiler has another hash than the one that the script names
- **THEN** the script fails, does not start the file, and makes no installer

### Requirement: The installer is tried before it reaches a person

Each run of the workflow of the spec `windows` makes an installer from the programs that it built, and runs the tests of the installer with it on its computer. The workflow of the release runs the same tests with the installer that it publishes. The run fails when the installer is not made or one of the tests fails, and the workflow of the release then publishes nothing. The files that the installer is made of lie under `crates/`, so a pull request that changes one of them starts the workflow of the spec `windows`.

#### Scenario: A run for a change of the installer

- **WHEN** a pull request, and a push to `develop`, each in turn, changes the script of the installer, or a program alone
- **THEN** the workflow of the spec `windows` runs, makes the installer from the programs that this run built, and shows the tests of the installer with their results
- **AND** each file that the script puts into the installer, or is made from, lies under `crates/` or comes from the build

#### Scenario: An installer that fails its tests, or is not made

- **WHEN** a pull request, a push to `develop` and a push to `main`, each in turn, holds an installer that leaves out one of the eight files, or a script that makes no installer
- **THEN** the runs of the pull request and of the push to `develop` fail, and the run of the push to `main` publishes no release and makes no tag

#### Scenario: The installer of a release

- **WHEN** the job of `.github/workflows/release.yml` that builds for Windows is read
- **THEN** it runs the tests of the installer that the workflow of the spec `windows` runs, with the file that it then hands to the job that publishes
