# update-command

## Purpose

A person who has hanji installed takes another version of it with one command in a shell, without a page of an installer. The command is `hanji update`, where `hanji` stands for the program that the README names. This spec says which version the command takes, what it refuses, what it changes on the computer and what it prints.

What a release holds is in the spec `releases`. What the installer for Windows and the package for macOS do is in the specs `installer-for-windows` and `installer-for-macos`. When the holder of the new version takes the tabs over is in the spec `holder`.

The version in use is that of the program that carries out the command.

## Requirements

### Requirement: `hanji update` takes the newest release when it is newer

`hanji update` installs the newest release when its version is higher than the version in use. Otherwise it changes nothing, says "지금 쓰는 <the version in use> 버전보다 새 버전이 없어요" and ends with 0. It learns the version of the newest release from the names in its `SHA256SUMS`, and downloads nothing else before it knows that version to be higher.

#### Scenario: A newer release

- **GIVEN** the version in use is 0.8.0, and the newest release is 0.10.0
- **WHEN** a person runs `hanji update`
- **THEN** the installed hanji is that of 0.10.0, and the command ends with 0

#### Scenario: No newer release

- **GIVEN** the newest release is 0.8.0
- **WHEN** a person runs `hanji update` while the version in use is 0.8.0, and in another case while it is 0.9.0
- **THEN** the command says the text with the version in use and ends with 0, the installed hanji is as it was, and the command asked for no other address than that of `SHA256SUMS` of the newest release

### Requirement: `hanji update <version>` takes the release of that version

`hanji update <version>`, with three numbers such as `0.8.0`, installs the release of that version, also when it is lower than the version in use. When it is the version in use, the command changes nothing, says "이미 <version> 버전을 쓰고 있어요" and ends with 0. When there is no release of it, the command says "<version> 버전은 없어요" on its standard error and ends with 1.

#### Scenario: A lower version

- **GIVEN** the version in use is 0.9.0
- **WHEN** a person runs `hanji update 0.8.0`
- **THEN** the installed hanji is that of 0.8.0, and the command ends with 0

#### Scenario: A higher version that is not the newest

- **GIVEN** the version in use is 0.8.0, and the newest release is 0.10.0
- **WHEN** a person runs `hanji update 0.9.0`
- **THEN** the installed hanji is that of 0.9.0, and the command ends with 0

#### Scenario: The version in use

- **WHEN** a person runs `hanji update` with the version in use
- **THEN** the command says that text and ends with 0, and nothing is downloaded and nothing changes

#### Scenario: A version without a release

- **WHEN** a person runs `hanji update 0.0.9`, and GitHub answers that there is no such file
- **THEN** the command says "0.0.9 버전은 없어요" on its standard error and ends with 1, and nothing changes

### Requirement: `hanji update --from <folder>` takes a release from a folder

`hanji update --from <folder>` installs the version whose files the folder holds as a release holds them, `SHA256SUMS` and the package or the installer of this system under its name with the version, whichever of the two versions is higher, and also when they are the same. It reaches no other computer. When the folder lacks one of the two files, the command says "<folder>에 <the file> 파일이 없어요" on its standard error and ends with 1.

#### Scenario: A folder with a release

- **GIVEN** a folder with the files of 0.9.0
- **WHEN** a person runs `hanji update --from` with that folder, while the version in use is 0.8.0, and in other cases while it is 0.10.0 and 0.9.0
- **THEN** the installed hanji is that of 0.9.0, the command ends with 0, and it started no program that downloads

#### Scenario: A folder that lacks a file

- **WHEN** the folder holds no `SHA256SUMS`, and in another case `SHA256SUMS` and the package or the installer of this system under its name without the version alone
- **THEN** the command says that text with the folder and the name of the file that it lacks, `SHA256SUMS` or the name with the version, and ends with 1, and nothing changes

#### Scenario: The files of the folder

- **WHEN** an update from a folder ended, with 0 or with 1
- **THEN** the folder holds the files that it held, with the same bytes

### Requirement: Only a file with the checksum of its release is installed

The command compares the checksum of the file to install with the line for it in `SHA256SUMS`, and installs from the bytes that it compared. When they differ, or no line names the file, it changes nothing, says "받은 파일이 릴리스에 적힌 파일과 달라서 설치하지 않았어요" on its standard error and ends with 1.

#### Scenario: A file with another byte

- **WHEN** one byte of the package or of the installer differs from that of the release
- **THEN** the command says that text and ends with 1, no program of the file was started, and the installed hanji is as it was

#### Scenario: A release without a file for this system

- **WHEN** `SHA256SUMS` of the release holds no line for a package, on a Mac, or for an installer, on Windows
- **THEN** the command says that text and ends with 1, and nothing changes

#### Scenario: The file changes after it was compared

- **GIVEN** an update from a folder whose file has the checksum of `SHA256SUMS`
- **WHEN** another program writes into the file of that folder after the command compared it
- **THEN** what is installed is what was compared

### Requirement: A release that cannot be downloaded changes nothing

When a file of the release cannot be downloaded, because no connection is there, because the connection stays without bytes for 30 seconds, or because the server answers with a failure, the command changes nothing, says "새 버전을 받지 못했어요. 인터넷 연결을 확인한 뒤 다시 실행해 주세요" on its standard error and ends with 1. One answer is told in another way: that there is no release of a version that the person named. The files come over HTTPS alone, from the releases of `github.com/Pleand-inc/hanji`, also after the server sends the command on to another address.

#### Scenario: No connection

- **WHEN** a person runs `hanji update` on a computer without a connection
- **THEN** the command says that text and ends with 1, and the installed hanji is as it was

#### Scenario: The connection breaks in the middle

- **WHEN** the connection ends after a part of the package or of the installer came, and in another case stays without bytes
- **THEN** the command says that text and ends with 1, in the second case 30 seconds after the last byte, and nothing is installed

#### Scenario: The server fails

- **WHEN** the server answers `hanji update` with 500, and in other cases with 404 for `SHA256SUMS` of the newest release and with 404 for the file that it names
- **THEN** the command says that text and ends with 1, and nothing is installed

#### Scenario: Another address

- **WHEN** the program that downloads is read as it is started
- **THEN** it is the `curl` of the system, the address begins with `https://github.com/Pleand-inc/hanji/releases/`, and it may follow an answer to an address with HTTPS alone

### Requirement: Each other failure is told with its cause

When the command cannot go on for a reason that this spec gives no text for, it changes nothing, says "hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요" on its standard error, with what the system or the program that failed said in the line after it, and ends with 1.

#### Scenario: A file that cannot be read

- **WHEN** a person runs `hanji update --from` with a folder whose `SHA256SUMS` the system does not let them read
- **THEN** the command says that text and then what the system said, and ends with 1, and nothing changes

#### Scenario: No room

- **WHEN** the disk has no room for the unpacked app of a package
- **THEN** the command says that text and then what the system said, and ends with 1, and the installed hanji is as it was

### Requirement: Only a hanji in the folder of an installer is updated

The command updates the hanji whose program carries it out: on a Mac when that program lies in `/Applications/Hanji.app`, and on Windows when it lies in the folder of the installer, `%LOCALAPPDATA%\Programs\hanji`. Elsewhere it changes nothing and downloads nothing, says "이 hanji는 설치 파일로 설치한 것이 아니라서 바꾸지 않았어요" on its standard error and ends with 1.

#### Scenario: A build in another folder

- **GIVEN** an installed hanji, and beside it a build in another folder
- **WHEN** the program of the build is run with `update`
- **THEN** it says that text and ends with 1, it started no program that downloads, and neither the build nor the installed hanji changed

#### Scenario: The hanji of an installer

- **WHEN** the installed `hanji-app` is run with `update` by its path in the folder of the installer, while a newer release is there
- **THEN** that hanji is updated

### Requirement: On a Mac the installed app is exchanged as a whole

On a Mac the command takes `Hanji.app` out of the package, puts it beside the installed app under another name, and then exchanges the two in one step. At every moment the installed app is the whole app from before or the whole new one. After the exchange the command takes the app from before away. The new app belongs to the person who ran the command and to the group of the administrators, who can change it without a password as they can change that of a package. No password of an administrator is asked for.

#### Scenario: The app during an update

- **WHEN** the files of `/Applications/Hanji.app` are listed again and again while the command runs, each with the file that stands at its path
- **THEN** each listing that no exchange fell into holds the files of the app from before, all of them and no other, or those of the new one, all of them and no other

#### Scenario: The app after an update

- **WHEN** the command ended with 0
- **THEN** `/Applications/Hanji.app` holds the files of the app of the package and no other, `codesign --verify --strict` passes for it, it carries no mark of a download, each user of the Mac can open it, and the person and the group `admin` alone can write each file and folder of it
- **AND** `/Applications` holds nothing else that it did not hold before

#### Scenario: The command is ended while it runs

- **WHEN** the command is ended with SIGKILL, right before the exchange and in another case right after it
- **THEN** `/Applications/Hanji.app` is the whole app from before in the first case and the whole new one in the second

#### Scenario: The programs that run

- **GIVEN** an installed hanji whose window is open and shows a tab that runs a shell
- **WHEN** the command ended with 0, and the person then types in that tab
- **THEN** `hanji`, `hanji-app`, `hanji-holder` and the shell are the same processes as before, and the tab shows what was typed

#### Scenario: A tab is opened after the update

- **GIVEN** an update while the window is open
- **WHEN** the person opens a new tab in that window
- **THEN** the tab shows its prompt

#### Scenario: A second administrator

- **GIVEN** one administrator updated the installed app
- **WHEN** another administrator of the Mac runs `hanji update` with another version
- **THEN** the installed hanji is that of the other version, and the command ends with 0

### Requirement: On a Mac an app from before that stays is named

When the system refuses to take the app from before away after the exchange, the command says "이전 버전을 지우지 못했어요. 이 폴더를 지워 주세요: <its place>" on its standard error after its other lines, and ends with 0, because the new version is installed.

#### Scenario: The app from before cannot be deleted

- **GIVEN** an installed app with a folder that belongs to another user and that no other user can write
- **WHEN** the command exchanged it
- **THEN** the installed hanji is the new one, and the command says that text with the place and ends with 0

#### Scenario: The next update after it

- **GIVEN** the app from before still stands at that place, and the person can still not delete it
- **WHEN** the person runs `hanji update` with another version
- **THEN** the command says that text and ends with 1, and the installed app is as it was

### Requirement: On a Mac only an app with the signature of the installed one takes its place

On a Mac the command exchanges the installed app only for one whose signature holds and that meets the designated requirement of the installed app, by which macOS gives the new app the permissions of the one before. Otherwise it changes nothing, says "받은 앱의 서명이 지금 쓰는 앱과 달라서 바꾸지 않았어요. README의 방법으로 설치해 주세요" on its standard error and ends with 1.

#### Scenario: An app that another certificate signed

- **GIVEN** a folder with a package whose app was signed with another certificate, and whose checksum stands in the `SHA256SUMS` of that folder
- **WHEN** a person runs `hanji update --from` with that folder
- **THEN** the command says that text and ends with 1, and the installed app is as it was

#### Scenario: An app that was changed after it was signed

- **GIVEN** a folder with a package whose app holds a file that was changed after the signature, and whose checksum stands in `SHA256SUMS`
- **WHEN** a person runs `hanji update --from` with that folder
- **THEN** the command says that text and ends with 1, and the installed app is as it was

### Requirement: On a Mac the app has the version that the release names

On a Mac the command installs no app whose property list names another version than the name of its package. It then says the text for a file that is not that of the release, and ends with 1. So a release whose package was exchanged for one with an older app of the same certificate is found.

#### Scenario: An older app under a newer name

- **GIVEN** a folder with a package of the name of 0.10.0 that holds the app of 0.8.0 with its signature, and whose checksum stands in `SHA256SUMS`
- **WHEN** a person runs `hanji update --from` with that folder
- **THEN** the command says "받은 파일이 릴리스에 적힌 파일과 달라서 설치하지 않았어요" and ends with 1, and the installed app is as it was

### Requirement: On a Mac a version for a newer macOS is refused

On a Mac the command changes nothing when the property list of the new app names a higher macOS than that of the computer as the oldest one that it runs on. It then says "<version> 버전은 macOS <the oldest one>부터 쓸 수 있어요" on its standard error and ends with 1.

#### Scenario: A version that this macOS cannot run

- **GIVEN** a Mac with macOS 14.5, and a release whose app names 15.0 as its oldest macOS
- **WHEN** a person runs `hanji update`
- **THEN** the command says the text with that version and 15.0 and ends with 1, and the installed app is as it was

### Requirement: On a Mac a person who may not change the installed app is told so

On a Mac, when the system refuses the command to write into `/Applications` or to exchange the installed app, the command changes nothing, says "macOS가 hanji를 바꾸지 못하게 했어요. 관리자로 실행했는지, 시스템 설정의 개인정보 보호 및 보안 > 앱 관리에서 이 터미널을 허용했는지 확인해 주세요" on its standard error and ends with 1.

#### Scenario: A user who is no administrator

- **WHEN** a user who is no administrator runs `hanji update` while a newer release is there
- **THEN** the command says that text and ends with 1, and the installed app is as it was

#### Scenario: The installed app cannot be exchanged

- **WHEN** the system lets the command write into the folder of the apps and refuses the exchange
- **THEN** the command says that text and ends with 1, the installed app is as it was, and the folder holds nothing of the new app

### Requirement: On Windows the installer of the release runs without a page

On Windows the command starts the installer of the release with the options that have it show no page and no question, and waits for its end. The installer does the rest as the spec `installer-for-windows` says, and goes on to its end when the command is ended meanwhile. When it ends with another status than 0, the command says "hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요" on its standard error and ends with 1.

#### Scenario: An update without a window

- **WHEN** a person runs `hanji update` in a shell of Windows, and in another case over a connection of SSH
- **THEN** no window of the installer opens, the installed files are those of the release, the installed apps of Windows name its version, and the command ends with 0

#### Scenario: The programs that run

- **GIVEN** an installed hanji whose window is open and shows a tab with `cmd.exe`
- **WHEN** the command ended with 0, and `echo after-the-update` is typed in that window with Enter
- **THEN** the window, the app, the holder and the `cmd.exe` are the same processes as before, and the window shows the line `after-the-update`

#### Scenario: The installer fails

- **GIVEN** a program that holds the installed `OpenConsole.exe` open and shares it with nobody
- **WHEN** a person runs `hanji update` while a newer release is there
- **THEN** the command says that text and ends with 1, and the installed files are those of before

#### Scenario: The command is ended while the installer runs

- **WHEN** the process of the command is ended after it started the installer
- **THEN** the installer goes on, and the installed files are then those of the release

### Requirement: The command says each step and what brings the new version

The command prints "<version> 버전을 받고 있어요" before it downloads the file to install, and "<version> 버전을 설치하고 있어요" before it changes the installed hanji, each on its standard output at that moment. After the change it prints "hanji를 <version> 버전으로 바꿨어요" and "hanji를 종료했다가 다시 열면 <version> 버전으로 열려요. 탭은 그대로 있어요". One line on the program that keeps the tabs follows where that program does not change with the app: on Windows "탭을 맡은 프로그램은 Windows에서 로그아웃했다가 다시 로그인하면 바뀌어요", and on a Mac, after a step to a lower version, "탭을 맡은 프로그램은 <the version in use> 버전 그대로예요". The command ends no program of hanji and starts none.

#### Scenario: The lines of an update

- **WHEN** a program runs `hanji update` and reads its standard output through a pipe
- **THEN** it reads the first line while the file is downloaded and the second before the installed hanji changes
- **AND** the lines after them are read when the installed hanji has changed, are those of this requirement, in its order, and end on Windows with the line on the program that keeps the tabs

#### Scenario: A lower version on a Mac

- **WHEN** a person takes a lower version on a Mac, and in another case a higher one
- **THEN** the last line names the version in use as that of the program that keeps the tabs in the first case, and no line speaks of that program in the second

#### Scenario: hanji does not run

- **WHEN** the command ended with 0 while no program of hanji ran before it
- **THEN** none runs after it

#### Scenario: From a folder

- **WHEN** a person runs `hanji update --from` with a folder
- **THEN** the command prints no line on a download, and the others as above

### Requirement: The command asks nothing and needs no window

The command asks no question, neither in the shell nor by the system, and does the same whether a window of hanji is open or not. When it was called in another way than this spec says, it prints how it is called and ends with 2, and does nothing else.

#### Scenario: Over a connection of SSH

- **WHEN** `hanji update` is run over a connection of SSH without an input, while no window of hanji is open
- **THEN** it ends without waiting for a person

#### Scenario: At the screen

- **WHEN** `hanji update` is run in a tab of the open window of hanji, whose shell could take an answer
- **THEN** it prints the same lines and ends without waiting for a person, and no dialog of the system comes

#### Scenario: The command is called wrongly

- **WHEN** a person runs `hanji update now`, `hanji update 0.8`, `hanji update v0.8.0`, `hanji update 0.8.0 0.9.0`, `hanji update --from` or `hanji update 0.8.0 --from release`
- **THEN** each ends with 2 and prints on its standard error how the command is called, and nothing is downloaded and nothing changes

### Requirement: One update goes on at a time

While an update of a user goes on, another `hanji update` of that user changes nothing, says "다른 업데이트가 진행 중이에요. 끝난 뒤 다시 실행해 주세요" on its standard error and ends with 1. An update that was ended before its end, by a signal or with the computer, holds back no later one. The updates of two users of one Mac take nothing of each other away, and the app that was exchanged last stays.

#### Scenario: A second update

- **WHEN** `hanji update` is run while another one downloads, and in another case while it installs
- **THEN** the second says that text and ends with 1, and the first goes on to its end

#### Scenario: After an update that was ended

- **GIVEN** an update that was ended with SIGKILL, or whose process was ended on Windows, while it downloaded
- **WHEN** `hanji update` is run again
- **THEN** it installs the release and ends with 0

#### Scenario: Two users of one Mac

- **GIVEN** the update of one administrator has put its new app beside the installed one
- **WHEN** the update of another administrator begins and ends meanwhile, and the first one then goes on
- **THEN** both end with 0, and the installed hanji is that of the first

### Requirement: An update leaves none of its files

When the command ends, with 0 or with 1, nothing that it downloaded or unpacked is left on the computer. What an update of a user left that was ended before its end is taken away by the next one of that user.

#### Scenario: After the end

- **WHEN** an update ended with 0, and in other cases with a download that broke off, with a file of another checksum, with an app of another signature, with a version for a newer macOS and with an installer that failed
- **THEN** the folder in which it keeps its files holds no file of a release, and on a Mac the folder of the apps holds no app of the update but the installed one

#### Scenario: What a broken-off update left

- **GIVEN** an update that was ended with SIGKILL while it downloaded, and in other cases after it had put the new app beside the installed one and right after the exchange
- **WHEN** the next update ended
- **THEN** neither of the two left a file
