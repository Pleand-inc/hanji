## RENAMED Requirements

- FROM: `### Requirement: hanji for Windows is three programs`
- TO: `### Requirement: hanji for Windows is four programs`
- FROM: `### Requirement: The three programs for Windows hold the icon of hanji`
- TO: `### Requirement: The four programs for Windows hold the icon of hanji`

## MODIFIED Requirements

### Requirement: hanji for Windows is four programs

The build for the target `x86_64-pc-windows-msvc` gives `hanji.exe`, the window program, `hanji-app.exe`, `hanji-holder.exe` and `hanji-enclave.exe`, the program of the keys. `hanji-app.exe` and `hanji-holder.exe` are built from the crates that give `hanji-app` and `hanji-holder` on macOS. `hanji-enclave.exe` answers the requests that `hanji-enclave` answers on macOS, and is a program of its own for Windows. Each of the four, started with `--version`, prints its name, the version of the crates and the commit of the build, and ends with 0.

#### Scenario: The programs of a build

- **WHEN** hanji is built for `x86_64-pc-windows-msvc` and each of the four programs is started with `--version`
- **THEN** each prints `<its name> <the version> <the commit>` and ends with 0

#### Scenario: The crates of the two programs

- **WHEN** the packages of the workspace that give `hanji-app.exe` and `hanji-holder.exe` are listed
- **THEN** they are `hanji-app` and `hanji-holder`, the packages that give the two programs on macOS

#### Scenario: The requests of the program of the keys

- **WHEN** `hanji-enclave.exe`, which a package of its own gives, gets each of the five requests that `hanji-enclave` gets on macOS, and bytes that are none of them
- **THEN** it answers each in the form of that program, and ends with the exit status that it has for each failure

### Requirement: hanji opens one window on Windows

Started without a console, such as from the Explorer, hanji shows its one window. The quick terminal of the spec `quick-terminal` is a second one, and a start does not show it. None of the four programs opens a console window.

#### Scenario: A start from the Explorer

- **WHEN** `hanji.exe` is started by a program without a console, for a folder for which no holder runs
- **THEN** `hanji.exe`, `hanji-app.exe` and `hanji-holder.exe` run, and the windows of their processes that are on screen are the one window of `hanji.exe`

#### Scenario: A start with a key of the quick terminal

- **WHEN** `hanji.exe` is started with a file of lines that holds `bind global:ctrl+opt+enter toggle-quick-terminal`, and the key is not pressed
- **THEN** the windows of the processes of hanji that are on screen are the one window of `hanji.exe`

#### Scenario: The first press

- **GIVEN** `hanji.exe` that was started by a program without a console, with the file of lines of the scenario before, and a holder without a quick shell
- **WHEN** the person presses the key
- **THEN** the second `hanji-app.exe` and the quick shell run, and the windows of the processes of hanji and of the quick shell that are on screen are the one window of `hanji.exe` and the quick terminal

#### Scenario: The program of the keys is started

- **WHEN** the app or the holder starts `hanji-enclave.exe`
- **THEN** it is started without a console, so that no window of it is on the screen

### Requirement: Each pull request is built, checked and tested on Windows

A workflow of the repository runs on a Windows computer of GitHub for each pull request and each push to `develop` that changes a file under `crates/` or `configuration/`, `Cargo.toml`, `Cargo.lock` or the file of the workflow. It builds the four programs, runs the check of the Rust code for Windows, and puts the two files of the console host beside the built holder. The step that does so and the step that puts them beside the programs to download run one script, which names one release of the package, its hash and the files for x64. A test of the app that starts the programs from a folder of its own has the two files in that folder. The workflow then runs the tests of the crates without system calls and the tests that are written for Windows, starts `hanji.exe` once with `cmd.exe` in its tab, types a command, and keeps a picture of the window with the run. It connects two sets of the programs over the relay of this repository, which runs on the same computer with a certificate that the workflow made and had that computer trust. In that test a program with keys in memory stands in the place of `hanji-enclave.exe`, because a computer of GitHub has neither a TPM nor Windows Hello. It then imports two distributions of WSL, and runs the tests of the holder that start a program in a distribution. The run fails when one of these fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the workflow runs on Windows, its run shows the check and the tests of both kinds with their results, and it holds a picture of the window that shows the typed command and its output

#### Scenario: The program of the picture

- **WHEN** the workflow starts `hanji.exe` for the picture
- **THEN** the command of its tab is `cmd.exe`, and the command that is typed is one of `cmd.exe`

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, the paths `crates/`, `configuration/`, `Cargo.toml`, `Cargo.lock` and its own, and `windows-latest`, a Windows computer of GitHub, as where it runs

#### Scenario: A run that fails

- **WHEN** a pull request holds code that does not compile for Windows, code that the check of the Rust code refuses, such as code with `unsafe`, a test of a crate without system calls that fails on Windows, such as one of `hanji-engine`, a test written for Windows that fails, a `hanji.exe` that shows no window, a screen that does not hold the output of the typed command, a picture that is not written, two sets of the programs that are not connected, a file of a distribution whose hash is not the one that the workflow names, a distribution that is not imported, a package of the console host that is not fetched, whose hash is not the one that the script names or that lacks one of the two files, or a test of a program in a distribution that fails, each in turn
- **THEN** each run of the workflow fails

#### Scenario: The distributions of a run

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the run imports two distributions of WSL from a file whose hash the workflow names, after the tests that need none and after the picture is kept, makes the second the default one, and shows the tests of the holder that start a program in a distribution, the one that reads the variables inside among them, with their results

#### Scenario: The console host of a run

- **WHEN** the steps of the workflow are read in their order
- **THEN** the step that puts the two files of the console host beside the built holder follows the build and stands before each step that runs a test

#### Scenario: The script of the console host

- **WHEN** the script that the two steps run is read
- **THEN** it names one release of the package and one hash, compares the hash of the fetched package with that one before it unpacks the package, and copies the two files for x64 into the folder that it is given

#### Scenario: The programs of a test of the app

- **WHEN** a test of the app puts the programs into a folder of its own
- **THEN** the folder holds `conpty.dll` and `OpenConsole.exe` beside the programs

#### Scenario: Two computers of a run

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the run shows the tests that connect two sets of the programs and that change what starts at the sign-in, with their results
- **AND** the relay of the run is the one of the folder `relay/` at the commit of the run, takes connections from that computer alone, and has a certificate for `localhost` that a step of the run made and had that computer trust

#### Scenario: The program of the keys in a run

- **WHEN** the run asks the built `hanji-enclave.exe` for a key
- **THEN** it answers that this computer cannot hold one, and the app shows the text for a computer without Windows Hello

### Requirement: The programs to download need nothing installed

The four programs of the artifact `hanji-for-windows`, and the two files of the console host in it, load no library but those that Windows 11 has without anything installed.

#### Scenario: The libraries of the three

- **WHEN** the libraries that each of the four programs of the artifact loads are listed
- **THEN** none of them is a library of the runtime of Visual C++, which a Windows 11 without anything installed lacks, and each of them is in the list of the libraries of Windows that the test holds

#### Scenario: The libraries of the console host

- **WHEN** the libraries that `conpty.dll` and `OpenConsole.exe` of the artifact load are listed
- **THEN** each of them is in the list of the libraries of Windows that the test holds for the four programs, is one of the six more libraries of Windows that the test holds for the console host alone, or is an API set of Windows, whose name begins with `api-ms-win-` or `ext-ms-win-`

### Requirement: The programs of develop are kept as a file to download

A run of the workflow that a push to `develop` starts builds the four programs with the profile `release` and keeps them as the artifact `hanji-for-windows` of the run. The artifact holds at its top `hanji.exe`, `hanji-app.exe`, `hanji-holder.exe` and `hanji-enclave.exe`, the two files of the console host for x64, `conpty.dll` and `OpenConsole.exe`, and the license of the console host, and nothing else. The artifact is kept only when every step before it passed. A run for a pull request keeps no such artifact.

#### Scenario: A push to develop

- **WHEN** a change of the code is pushed to `develop`
- **THEN** the run keeps the artifact `hanji-for-windows` with the four programs, the two files of the console host and its license at its top and no other file, the four programs are the files that the build with the profile `release` gave, and each of them prints the commit of the push with `--version`

#### Scenario: A change of the default configuration

- **WHEN** a push to `develop` changes a file of `configuration/` alone
- **THEN** a run starts, and the programs of its artifact hold the changed configuration

#### Scenario: A run whose tests fail

- **WHEN** a test, the check of the Rust code, the picture, the step of the console host, that of the packages or of the certificate of the relay, the connection of the two sets of the programs or the import of a distribution fails in the run of a push to `develop`, each in turn
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: A pull request

- **WHEN** the workflow runs for a pull request
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: The console host of the programs to download

- **WHEN** the steps of a push are read in their order
- **THEN** the step that puts the two files of the console host and its license beside the programs to download runs the script that the step of the tests runs, follows their build, and stands before the test of their libraries and before the step that keeps the artifact

### Requirement: The four programs for Windows hold the icon of hanji

`hanji.exe`, `hanji-app.exe`, `hanji-holder.exe` and `hanji-enclave.exe` each hold one icon and no other: the icon of hanji, with a picture of 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256 pixels. Windows gives that icon for the file of each program.

#### Scenario: The icon in the programs of a build

- **WHEN** hanji is built on Windows and the resources of each of the four programs are read
- **THEN** each holds one icon, whose ten pictures, with the sides 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256, are byte for byte those of the resource file of the repository

#### Scenario: Windows is asked for the icon of a file

- **GIVEN** a display with the scale 100 percent
- **WHEN** Windows is asked for the small and for the large icon of each of the four files
- **THEN** it gives the light sheet with the dark prompt sign, with 16 and with 32 pixels, and not the icon that it gives for a program without one

## ADDED Requirements

### Requirement: A computer with Windows opens other devices and is opened by them

`hanji-app.exe` and `hanji-holder.exe` do what the spec `remote` says of the app and of the holder, with `hanji-enclave.exe` of their own folder as the program of the keys and with the relay that the configuration names.

#### Scenario: Two computers of a person

- **GIVEN** two sets of the programs of hanji, each with a folder, with a `hanji-enclave.exe` beside its programs and with keys of its own, and a relay at a free port that the `hanjirc` of both names
- **WHEN** the person makes a personal group at the first, turns 다른 기기에서 열기 on there and shows a code, enters the code at the second, and confirms at both
- **THEN** the second lists the first, and choosing it shows the terminal of the first
- **AND** a line that is typed at the second runs in that terminal, and both windows show what it printed

### Requirement: Beside a holder without keys the app on Windows says to sign out

The holder of a hanji for Windows before the version 0.6.0 holds no keys and knows no relay, and an update leaves it running. Beside such a holder each press that makes a group, turns 다른 기기에서 열기 on, adds a device or enters a code says `터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. Windows에서 로그아웃했다가 다시 로그인해 주세요. 열려 있는 탭은 그때 끝나요`, and does nothing else.

#### Scenario: The first presses after an update

- **GIVEN** a holder that speaks the version 5 of the protocol
- **WHEN** the person presses 내 기기 만들기, 켜기, 기기 추가 and 코드 입력, each in turn
- **THEN** each says that text, and nothing is asked of the holder

### Requirement: The app on Windows names the file of Windows for a relay

Where a text of the app names the file for the line of a relay, it names `%APPDATA%\hanji\hanjirc` on Windows.

#### Scenario: No relay is named

- **WHEN** no configuration names a relay, and the person presses 코드 입력
- **THEN** the notice is the one of macOS with `%APPDATA%\hanji\hanjirc` in the place of `~/.config/hanji/hanjirc`
- **AND** the settings of a computer that is open to other devices show the same text

### Requirement: The device key on Windows is held by the TPM

The TPM of the computer, its chip for keys, makes the device key, and nothing but that chip can use the private part. What the files of hanji hold of the key works on that computer alone. The key signs without a question. A device key that was replaced stays in the TPM until Windows is asked to take it away, and hanji does not ask.

#### Scenario: Where a device key lies

- **WHEN** a computer with a TPM makes a device key
- **THEN** the TPM holds the private part, and the files of hanji hold what the TPM finds the key by, and not the key

#### Scenario: The computer is set up anew

- **WHEN** the person has the keys of a computer made anew
- **THEN** hanji signs with the new device key, and asks Windows to take none away

#### Scenario: A device key signs

- **WHEN** the device key of a computer signs a message
- **THEN** the signature verifies with its public key, and nobody was asked

#### Scenario: A key that the computer does not know

- **WHEN** `hanji-enclave.exe` is given, in the place of a key that it made, nothing, bytes that begin otherwise, and the name of a key that this TPM does not hold, each in turn
- **THEN** it answers that the key was not restored, and signs nothing

### Requirement: The approval key on Windows comes from Windows Hello each time

No file and no store holds the private part of the approval key on Windows. `hanji-enclave.exe` has Windows Hello sign 32 random bytes, which were drawn when the key was made and which the files of hanji hold. It makes the approval key from that signature, signs one statement with it, and ends. Windows Hello gives that signature only after the person confirmed with a PIN, a face or a finger, and it gives the same one for the same bytes on that computer alone. While the statement is signed, the private part is in the memory of `hanji-enclave.exe`, so it does not stay in a chip as on macOS. Another program of the same person that has Windows Hello sign the 32 bytes, with a person who confirms it, can make the approval key too.

#### Scenario: What the files hold

- **WHEN** two approval keys are made one after the other
- **THEN** the files of hanji hold 32 bytes and a public key for each, others for the second than for the first, and neither a private part nor a signature of Windows Hello

#### Scenario: Two statements

- **WHEN** the person signs two statements one after the other
- **THEN** the person is asked for each, both signatures verify with the public key that was given when the key was made, and each `hanji-enclave.exe` that signed has ended

#### Scenario: The person does not confirm

- **WHEN** the person closes the question while a statement is signed
- **THEN** the statement is not signed

#### Scenario: Windows Hello gives another signature

- **WHEN** Windows Hello signs the 32 bytes with another key than the one that it had when the approval key was made, or holds no key of hanji any more, each in turn
- **THEN** nothing is signed, and the program ends with the exit status of a key that is not restored

### Requirement: Making an approval key on Windows asks the person

On Windows the setting up of remote access asks the person, because the approval key is made from a signature of Windows Hello. The app and the holder wait for the answer as long as the person takes. The person is asked twice when Windows Hello holds no key for hanji yet: for that key, and for its first signature.

#### Scenario: The person closes the question

- **WHEN** a person presses 내 기기 만들기 on a computer without keys, and closes the question of Windows Hello
- **THEN** no approval key is made, and the terminals of the computer work as before
- **AND** the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`, and not that the computer has no Windows Hello

#### Scenario: The person takes longer than ten seconds

- **WHEN** the person confirms 12 seconds after Windows asked
- **THEN** the approval key is made, and the app has said nothing of an act that it could not learn of

#### Scenario: The count of the questions

- **WHEN** an approval key is made while Windows Hello holds no key of hanji, and then another one
- **THEN** the person is asked twice for the first and once for the second

### Requirement: A computer without Windows Hello or a TPM has no remote access

hanji sets up remote access on Windows only where a PIN of Windows Hello is set up and a TPM makes the device key. Where one of the two is missing, the result is `no secure enclave`, and no key takes its place that can be copied.

#### Scenario: Windows Hello is not set up

- **WHEN** a person presses 내 기기 만들기 on a computer without Windows Hello, and on one with Windows Hello and without a TPM, each in turn
- **THEN** the result is `no secure enclave`, and the app says `이 컴퓨터에서 Windows Hello나 보안 칩(TPM)을 쓸 수 없어서 다른 기기와 연결할 수 없어요. Windows 설정의 로그인 옵션에서 PIN을 만든 뒤 다시 시도해 주세요`
- **AND** no key is made, and the terminals of the computer work as before

### Requirement: The window of hanji names what Windows Hello asks for

The question of Windows Hello names neither an act nor a device. So `hanji-app.exe` shows a notice from the moment when it asks until it has the answer: `Windows의 확인 창에 답해 주세요. ` and after it the words that the question of macOS holds, which name the act and the device. While the keys of the computer are made, the words are `이 컴퓨터의 연결 설정 만들기`.

#### Scenario: The person turns 다른 기기에서 열기 on

- **WHEN** the person presses 켜기, and Windows asks
- **THEN** the window shows `Windows의 확인 창에 답해 주세요. 다른 기기에서 열기 켜기: ` with the name and the digits of this computer after it
- **AND** the notice is gone after the answer

#### Scenario: The person makes the first group

- **WHEN** the person presses 내 기기 만들기 on a computer without keys, and confirms each question
- **THEN** the window shows `Windows의 확인 창에 답해 주세요. 이 컴퓨터의 연결 설정 만들기`, and then `Windows의 확인 창에 답해 주세요. 내 기기 만들기: ` with the name and the digits of this computer after it

### Requirement: A question of Windows Hello comes in front of the window

Windows can open the question of Windows Hello behind the window that has the keyboard. While the app asks, `hanji.exe` gives each such question the front once, and only while a window of hanji is in front. At no other time does it touch a question. Windows does not tell which program a question is for, so one that another program asks while the app asks gets the front too.

#### Scenario: A question opens behind the window

- **WHEN** the app asks, and a question of Windows Hello is on the screen behind the window of hanji
- **THEN** the question gets the front

#### Scenario: The person goes back to hanji

- **GIVEN** a question that `hanji.exe` gave the front
- **WHEN** the person puts the window of hanji in front again
- **THEN** it stays there

#### Scenario: The person works in another program

- **WHEN** the app asks while the window of another program is in front, and the person then puts the window of hanji in front
- **THEN** the question is left where it is as long as the other window is in front, and gets the front after that

#### Scenario: Two questions one after the other

- **WHEN** a second question is on the screen after the first was answered, while the app still asks
- **THEN** the second one gets the front too

#### Scenario: A question of another program

- **WHEN** a question of Windows Hello is on the screen while the app does not ask, before its question and after the answer, each in turn
- **THEN** `hanji.exe` leaves it where it is

### Requirement: A computer that is open to other devices starts its holder at the sign-in

When 다른 기기에서 열기 is turned on, and when it starts with 다른 기기에서 열기 on, the holder of the folder `%LOCALAPPDATA%\hanji` writes the value `hanji` under `Software\Microsoft\Windows\CurrentVersion\Run` in the registry of the user, with the command of the start `"<the folder of the programs>\hanji.exe" "--start-the-holder"`. So Windows starts the holder at each sign-in of its person. When 다른 기기에서 열기 is turned off, by the person or because the computer joined a personal group or got new keys, the holder takes the value away, but not a value that holds another command. A holder of another folder leaves the value as it is. When Windows refuses a change, the holder logs `start-at-the-sign-in-not-changed` and goes on.

A person can turn that start off in the settings of Windows. hanji leaves that as it is and does not show it, and the computer is then reached after a restart only once its person opened hanji.

#### Scenario: The person turned the start off in the settings of Windows

- **WHEN** 다른 기기에서 열기 is turned on after the person turned the start `hanji` off there
- **THEN** the holder writes the value alone, and Windows does not start it at the next sign-in

#### Scenario: The value is gone or names another folder

- **GIVEN** a computer that is open to other devices, whose value was deleted, or holds the command of a hanji in another folder
- **WHEN** the holder starts
- **THEN** the value holds the command of the hanji of that holder

#### Scenario: Windows refuses the change

- **WHEN** 다른 기기에서 열기 is turned on, and Windows refuses to write the value
- **THEN** 다른 기기에서 열기 is on, and the log holds `start-at-the-sign-in-not-changed`

#### Scenario: The person opens the computer and closes it again

- **GIVEN** a computer without that value
- **WHEN** the person turns 다른 기기에서 열기 on, and later off
- **THEN** the value is there with that command after the first, and is not there after the second

#### Scenario: The computer is closed without a press

- **WHEN** a computer that is open to other devices joins a personal group, or gets new keys, each in turn
- **THEN** 다른 기기에서 열기 is off, and the value is not there

#### Scenario: Windows starts the holder

- **WHEN** the command of the value runs, and runs once more
- **THEN** one holder runs, no window opened, and a window that is opened later shows the tabs of that holder

#### Scenario: A value of another program

- **WHEN** 다른 기기에서 열기 is turned off while the value holds another command
- **THEN** the value is as it was

#### Scenario: A holder of a named folder

- **WHEN** 다른 기기에서 열기 is turned on, and later off, at a holder that was started for another folder
- **THEN** the value is as it was

## REMOVED Requirements

### Requirement: hanji on Windows connects to no relay

### Requirement: The holder that a person starts on Windows has no keys and no relay
