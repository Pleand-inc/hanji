# installer-for-macos

## Purpose

States what the installer of hanji for macOS puts on a Mac, what it does to an installed hanji and to one that runs, and how it, the certificate of the releases and its trial are made. The installer is a package of macOS, a file `.pkg`, and is called the package here. When it is released and under which names is in the spec `releases`. What `Hanji.app` holds and does is in the spec `window`.

A computer of GitHub is one that GitHub makes for one job of a workflow and throws away after it.

## Requirements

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

### Requirement: The package installs into the folder of the apps wherever another Hanji.app is

A `Hanji.app` in another folder than `/Applications`, such as one that a person built or moved, stays as it is, and the package puts its app into `/Applications` all the same.

#### Scenario: A build in another folder

- **GIVEN** a Mac without a `Hanji.app` in `/Applications`, on which another folder holds a `Hanji.app` with the same identifier: `target/bundle` of a clone, once with a lower and once with a higher version than that of the package, and in one more case `~/Applications`, where a person moved the app to
- **WHEN** the package is installed
- **THEN** `/Applications/Hanji.app` is the app of the package, and the `Hanji.app` in the other folder has the bytes that it had

### Requirement: The package starts nothing

The package runs one script of its own, after its files stand in `/Applications`. The script gives `Hanji.app` to the group of the administrators and gives that group the right to write it, and does nothing else. The package starts no program of hanji and offers to start none. The person opens hanji.

#### Scenario: The end of an installation

- **WHEN** the package was installed on a Mac on which no program of hanji ran
- **THEN** no program of hanji runs, and `~/Library/LaunchAgents` holds what it held before

#### Scenario: The scripts of the package

- **WHEN** the package is unpacked and read
- **THEN** its component holds one script, which macOS runs after the files were put in place and which holds two commands and no third, one that gives `Hanji.app` with what is in it to the group `admin` and one that gives the group of these files, and nobody else, the right to write them, neither of which names another place, and the one script of its file `Distribution` is the check of the version of macOS
- **AND** the file `Distribution` names no program to start and no page that offers to open hanji after the installation

### Requirement: The app that a downloaded package installed carries no mark of the download

A package that a browser downloaded carries the attribute `com.apple.quarantine`. The app that it installs does not.

#### Scenario: A package with the mark

- **WHEN** the package carries `com.apple.quarantine` and is installed with `sudo installer -pkg hanji-setup.pkg -target /`
- **THEN** the command ends with 0, and neither `/Applications/Hanji.app` nor a file in it carries that attribute

### Requirement: The package replaces the installed app whole

The package puts its app in the place of the `Hanji.app` in `/Applications`, whichever of the two versions is higher, and whether a package or a person put that app there. No file of the app before stays in the bundle. The installation takes the app from before away and then puts the app of the package there as a whole: for a moment the folder holds no whole app, and at no moment a file of the one beside a file of the other. An installation that breaks off after it took the app from before away leaves no whole app, and the package installed again puts the whole app there.

#### Scenario: The app during an installation

- **GIVEN** an installed hanji of a lower version
- **WHEN** the package is installed, and the files of `/Applications/Hanji.app` are listed again and again, each with the file that stands at its path, from before the installation starts until after it ended
- **THEN** the listings hold files of the app from before alone, all of them at first and then fewer or none, until one holds a file of the package
- **AND** each listing that begins after that one holds the files of the package, all of them and no other

#### Scenario: An app that lacks files

- **GIVEN** an installed hanji from which files were taken away, as an installation that broke off leaves it, and in a second case a Mac from which the whole `Hanji.app` was taken away while the record of its installation stayed
- **WHEN** the package is installed
- **THEN** `/Applications/Hanji.app` holds the files of the package and no other

#### Scenario: A higher version

- **GIVEN** an installed version 0.0.1 that holds a file which the package lacks
- **WHEN** the package is installed
- **THEN** `/Applications/Hanji.app` holds the files of the package and no other, and its property list names the version of the package

#### Scenario: A lower version

- **WHEN** the package of the version 0.0.1 is installed over a higher version
- **THEN** the installation ends without an error, and `/Applications/Hanji.app` is the app of the version 0.0.1

#### Scenario: An app that a person put there

- **WHEN** a person copied a `Hanji.app` that they built into `/Applications`, so that it belongs to them, and the package is installed
- **THEN** `/Applications/Hanji.app` holds the files of the package and no other, and belongs to root

### Requirement: An installation ends no program of hanji

The window, `hanji-app`, the holder and the programs of the tabs that run while the package is installed go on, and the package asks for none of them to be closed. The package writes into no file of the app from before: each file of the installed app is a new one, so a program that runs keeps the files that it has open, as it does after a new build of the spec `window`. A program of the version before that starts another program of the app after the installation, as `hanji` starts `hanji-enclave` for one request, starts the one of the installed version, as it does after a new build. The next start of hanji is the installed app, and the requirement `The app brings the newer holder` of the spec `holder` says when its holder takes the tabs over.

#### Scenario: hanji runs while it is updated

- **GIVEN** an installed hanji whose window is open and shows a tab that runs a shell
- **WHEN** the package of another version is installed
- **THEN** `hanji`, `hanji-app`, `hanji-holder` and the shell are the same processes as before
- **AND** `/Applications/Hanji.app` is another folder than the one that `hanji` was started from, and each file of it is another file than the one at its path before the installation

#### Scenario: A file that a program has open

- **GIVEN** a program that opened a file of the installed app and holds it open
- **WHEN** the package of another version is installed
- **THEN** the program reads from the open file the bytes that the file had before the installation

#### Scenario: The start after an update

- **GIVEN** an installed hanji that was updated while it ran with a tab
- **WHEN** hanji is ended and opened from `/Applications`
- **THEN** the `hanji` and the `hanji-app` that run are the files of the installed app, the window shows the tab, and the program of the tab is the same process as before

#### Scenario: Nobody is asked to close a program

- **WHEN** the package is unpacked and read
- **THEN** neither its file `Distribution` nor the description of its component names an app that has to be closed, and neither asks for a restart or a logout at the end of the installation

### Requirement: The package refuses a macOS before 14

On a macOS before 14 the package installs nothing and says `hanji를 설치하지 못했어요. macOS 14 이상에서 설치해 주세요`.

#### Scenario: The version of macOS

- **WHEN** the check of the version in the file `Distribution` of the package runs for macOS 13.7, and in two more cases for 14.0 and 27.2
- **THEN** it refuses the installation in the first case with that text, and lets it go on in the two others

### Requirement: The package needs no Rosetta

The package names both processors as those that it is for, so that a Mac with an Apple processor installs it without a translation.

#### Scenario: The processors of the package

- **WHEN** the file `Distribution` of the package is read
- **THEN** its `hostArchitectures` names `arm64` and `x86_64`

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

### Requirement: One command makes the certificate of the releases

`pnpm run bundle --make-certificate-of-the-releases <folder>` makes a new certificate in the form that the build of the bundle signs with: the name `Hanji Build`, a key of RSA with 2048 bits, the use for signing code alone, issued by itself, valid for 3,650 days. It writes two files into the folder, `HANJI_BUILD_CERTIFICATE`, the certificate with its key as PKCS #12 in base64 on one line, and `HANJI_BUILD_CERTIFICATE_PASSWORD`, the password of it, which is new each time. Each file holds the value of the secret with its name and nothing after it, and the user alone can read it. The command reads and changes no keychain, and prints neither value. When one of the two files is there it ends with an error and changes nothing.

#### Scenario: The two files

- **WHEN** the command is run with an empty folder
- **THEN** the folder holds those two files alone, each with the mode 600 and without a line end
- **AND** the first one, decoded and opened with the second one as its password, holds one certificate with its key, whose subject and issuer are both `CN=Hanji Build`, whose key is of RSA with 2048 bits, and which is valid for 3,650 days and names the signing of code as its one use

#### Scenario: Two runs of the command

- **WHEN** the command is run twice, each time with an empty folder
- **THEN** the two certificates have different keys, and the two passwords differ

#### Scenario: What the command does not touch

- **WHEN** the command is run on a Mac whose keychain holds a certificate `Hanji Build`
- **THEN** it ends with 0, it started no `security`, and its output holds neither of the two values

#### Scenario: A certificate is there

- **WHEN** the folder holds one of the two files, each in turn
- **THEN** the command ends with an error that names the file, and the folder holds what it held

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

### Requirement: The certificate is gone before the package is tried

The workflow of the release and the workflow of a pull request take the keychain of the run away after the last package was made and before the first one is installed, so that the app is tried on a Mac without its certificate, as that of a person is.

#### Scenario: The order of the steps

- **WHEN** the job for macOS of each of the two workflows is read
- **THEN** its steps take the certificate in, build the app, make the package, take the keychain away and try the package, in this order, and no step after the taking away signs or packs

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

### Requirement: A pull request that changes the package makes it and tries it

The workflow `.github/workflows/installer-for-macos.yml` runs for a pull request that changes a file of `bundle/`, of `swift/` or of `crates/hanji-window/installer/`, `Cargo.toml`, `Cargo.lock`, or one of the workflows `installer-for-macos.yml` and `release.yml`. Its one job goes the way of the job of the release for macOS with the same commands, from the certificate to the trial. It makes the certificate in its run and reads no secret. It does not compare the certificate with that of a release, and hands no package on.

#### Scenario: What starts the workflow

- **WHEN** `.github/workflows/installer-for-macos.yml` is read
- **THEN** its one event is a pull request, into whatever branch, and the event names those files and no other
- **AND** a pull request that raises the version in `Cargo.toml`, as each one into `main` does, is among those that start it

#### Scenario: The same way as a release

- **WHEN** the steps of its job are compared with those of the job for macOS of `.github/workflows/release.yml`
- **THEN** each step of the one is in the other with the same commands and in the same order, but for four: the pull request makes a certificate, and the release alone looks at the commit that the programs print, compares the certificate with that of the release before and hands the package on

#### Scenario: The workflow names no secret

- **WHEN** `.github/workflows/installer-for-macos.yml` is read
- **THEN** it names no secret and no environment

#### Scenario: A pull request without a secret

- **WHEN** a pull request from a fork changes a file of `bundle/`
- **THEN** the workflow builds the app with a certificate that it made, and shows the trial of the package with its result

#### Scenario: A change that breaks the package

- **WHEN** a pull request holds a Swift program that does not compile for one of the two processors, or a script that makes no package, each in turn
- **THEN** the run of the workflow fails
