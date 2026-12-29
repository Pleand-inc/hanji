# Design: releases of hanji, with an installer for Windows

## Context

- `Cargo.toml` gives the version of the workspace once, `0.3.0`, and each program prints it with the commit of its build. No tag and no release is there.
- `.github/workflows/windows.yml` builds the three programs with the profile `release` for a push to `develop`, puts the console host beside them, tests the libraries that they load, compares the commit that they print, and keeps six files as the artifact `hanji-for-windows`. In the run 52486599486 that build took 106 seconds.
- `Pleand-inc/spec-units` is released by a workflow that a push to `main` starts. The form of `release.yml` and of the step on the version is taken from there.
- hanji on Windows is a window program, an app and a holder. The holder goes on when the window is closed and holds the programs of the tabs, which end with it. An app attaches to a holder of another build whose protocol it speaks, and the app replaces no running holder on Windows (`crates/hanji-app/src/holder/installation_on_windows.rs`). When the holder is older than the app, the app says so in a notice.
- The holder reads its own path once, when it starts, and gives it to the programs of the tabs as `HANJI_HOLDER`. It loads `conpty.dll` from its folder when it opens its first tab and keeps it loaded, and `conpty.dll` starts the `OpenConsole.exe` beside it for each tab.
- Windows writes nothing over the file of a running program. It lets that file be renamed within its disk.
- The files of the holder are in `%LOCALAPPDATA%\hanji`, and the configuration in `%APPDATA%\hanji`.
- Read in the documentation of Inno Setup 7.1.1: `PrivilegesRequired=lowest` asks for no other rights also of an administrator; `CloseApplications`, which is on by default, closes the programs that use a file, and without a question in a run without pages; an installer whose preparation fails ends with 7; the uninstaller asks nothing with `/VERYSILENT`.
- An unsigned program meets SmartScreen at its first start after a download, and Smart App Control, where it is on, does not start it ([SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation), [Smart App Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview)).

## Decisions

### The version is the one of `Cargo.toml`, and a release needs a higher one than each before

Reason: each program prints that version, and the app compares it with the version of a holder. A release whose version was not raised would look to the app like the one before.

Rejected: a version that counts the commits. The spec `holder` ties the version of the protocol to the version of the programs, which a person raises.

A tag that is not `v` and three numbers with dots between them is not counted. Rejected: counting each tag that begins with `v`. A tag such as `vendor-1` sorts above every version, and no version would be new again.

Cost: a version below the highest one gets no release of its own. Two pull requests into `main` with one version can both pass, and the release of the second then fails after its merge.

### A push to `main` starts the release

Reason: `main` takes changes through a pull request from `develop` alone, so the merge is the act of releasing. A second act could be forgotten, and `main` and the newest release would then differ.

Rejected: a start by hand, and a push of a tag. Each is that second act.

### One release is made at a time

All runs of `release.yml` are of one group of concurrency, and a run that goes on is not cancelled.

Reason: of two runs that go on together the one of the older version could publish last, and the older version would then be the latest release.

Rejected: cancelling the run that goes on when a later commit is pushed. It could end in the middle of the publishing and leave a draft with some of its files.

Cost: GitHub keeps one waiting run of a group, and a later one takes its place. A version that waited while a later commit was pushed is not released, and the release of the later commit holds its changes. No check of the repository can show this, so the spec states what the workflow sets and not what follows from it.

### The version of a pull request is looked at by a workflow of its own

`version.yml` runs for a pull request into `main` and holds the one step, on Ubuntu.

Reason: the repository has no workflow that runs once for each pull request on Linux. The step takes seconds there.

Rejected: a step in `macos.yml`, where it would wait for a Mac, and in `windows.yml`, which a pull request that changes no program does not start.

Cost: the step stands in two files. A test holds the two copies to the same commands. The event names no type, so a pull request whose base is changed to `main` is looked at when it gets its next commit.

### Three jobs: the look, the build on Windows, and the publishing

The job that builds makes the programs, tests their libraries, makes the installer, tries it and hands it on. The job that publishes copies it under the second name, writes `SHA256SUMS` and makes the release with its files in one command. It alone may write to the repository.

Reason: a build or a test that fails leaves no release and no tag. `gh release create` makes a draft, adds the files and publishes it then.

Rejected: taking the artifact `hanji-for-windows` of the push to `develop`. Its programs print a commit of `develop`, while the tag names the merge commit on `main`. The artifact is also missing when the last push to `develop` changed no program.

Cost: the programs are built once more. The tests of the crates are not run again: the pull request ran them.

### The installer is `hanji-setup-<version>.exe`, and `hanji-setup.exe` beside it

Reason: in a folder of downloads the first name tells which version a file is. The second name makes the address of the newest installer stay the same.

Rejected: the second name alone, with which two downloads differ only by a number that the browser adds. A name with the processor: there is one installer for Windows, for x86_64.

Cost: each release holds the same bytes twice.

### One installer of Inno Setup, for one user

Inno Setup makes one file that installs, updates and removes. It runs with `PrivilegesRequired=lowest`, without a way to ask for more.

Reason: hanji serves one user, its holder and its files are those of a user, and a person can then install and update it without the password of an administrator.

Rejected: an installation for the computer under `Program Files`. It asks for an administrator at each update, and an update would have to look for the running holders of every user. MSIX: outside the Store, Windows installs one only with a signature that it trusts. A zip: it gives no entry in the start menu and no removal, and an update fails while hanji runs.

Cost: a program of the user can change the installed files, as it can change any program in a folder of the user.

### The programs are in `%LOCALAPPDATA%\Programs\hanji`, and the person chooses no other folder

Reason: this is the place that Windows has for the programs of one user. It lies on one computer and does not move with a roaming profile. It is another folder than `%LOCALAPPDATA%\hanji`, which holds the tabs, so a removal can take the one and leave the other. The path stays the same over updates, so an entry that a person pinned to the taskbar goes on working.

Rejected: a folder for each version, with the entry of the start menu led to the newest one. No file of a running program would be touched, and the holder of before would keep its whole folder. A pinned entry would start the old version, and then nothing once its folder is gone. Rejected: a page that asks for the folder. A person who chooses `%LOCALAPPDATA%\hanji` would mix the programs with the tabs.

### An installation makes the folder, the two entries and nothing else, and starts nothing

The installer puts no icon on the desktop, does not change `PATH`, has nothing start at the sign-in, and starts no program of hanji at its end.

Reason: the entry in the start menu is enough to start hanji, and what the installer does not make the uninstaller does not have to take away. An installation ends no program of hanji, so the window that a person has open goes on, and an installer that runs without pages shows no window that nobody asked for.

Rejected: a last page that offers to start hanji. After an update the window of before can still be open, and a second one would come beside it.

### An update moves the files of the running programs aside and ends nothing

Before it installs, the installer moves the seven files that are there into a new folder inside `replaced`. After it installed, it deletes from `replaced` what Windows lets it delete, which leaves the files that a program uses. `CloseApplications` is off, and the script names no `AppMutex`, with which Inno Setup would ask the person to close a running hanji ([AppMutex](https://jrsoftware.org/ishelp/topic_setup_appmutex.htm)).

Reason: the programs of the tabs are agents at work, and they end with the holder. The spec `window` says of a new build on macOS that the running programs go on and that the next start is the new build. The person gets the same on Windows. The new app attaches to the holder of before, as it does to one of another build today.

Rejected:

- Closing the programs, which Inno Setup does unless told otherwise. In a run without pages it ends every agent without a question.
- A page that asks the person to close hanji first. Closing the window does not end the holder, and hanji has nothing with which a person ends it, so the page could not be satisfied without signing out.
- Ending the holder after a question. The tabs come back with their sessions, and the work that an agent was in the middle of is lost, at each update.
- One folder for the files of every version before. The holder of before still runs from there at a second update before the sign-out, and the installed `hanji-holder.exe` could not be moved to the name that its file has.
- Installing the new files at the next restart of Windows. That needs the rights of an administrator.
- A holder of Windows that hands its tabs over, as on macOS. It is a unit of its own, and it changes the programs.

Cost:

- The holder of before runs on until the person signs out. The new app tells it at each start with its notice `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요`.
- When a later version no longer speaks the protocol of the holder that runs, the window shows `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` until the person signed out and in, although the newest version is installed. The programs of today speak the versions 2 and 3 of the protocol, so 0.3.0 and each later version that still speaks 3 do not meet it. The change that takes the version 3 out has to bring a way for the holder first.
- After an update that brings another release of the console host, the holder of before has the old `conpty.dll` loaded and starts the new `OpenConsole.exe` for a new tab. The two files promise nothing to each other across releases. The tabs that run keep their own process of the host. A change that takes another release of the console host has to try a new tab in the holder of before.

The readme gives the texts of the first two costs, says that signing out and in ends both, and says that neither tells of a failed update.

Reason: the first text reads as if the update had failed, and the second asks for an installation that the person has just made.

Rejected: other texts for Windows in the window. They change a program, which this unit does not.

### Either every file is moved or none

The installer moves the files in its preparation, before it writes anything. When one cannot be moved, it moves the others back, shows its text and ends. The person cannot cancel once the files are being installed.

Reason: a mixture of two versions could start and fail later. Before the first file is written, putting the files back is one rename each.

Rejected: moving each file right before its successor is written. A failure at the fourth file would leave three new ones.

Cost: an installer that Windows ends after the files were moved, or one that finds no room on the disk, leaves a folder without some files. The running programs go on. The next run of an installer puts all files there.

### An installer puts its version in place, also over a higher one

Reason: the person started that installer. When a release has a fault, the one before is the way back.

Rejected: refusing a lower version. The person would have to remove hanji first, which ends the tabs.

Cost: a lower app may not speak the protocol of the holder that runs, and then shows the text of the versions that do not fit.

### The uninstaller asks once, ends the programs of its folder, and leaves what the person made

It ends each process whose file lies in the installed folder, `replaced` among it, and no other process with one of the names. Its question takes the place of the one that Inno Setup asks. It asks at each start without `/VERYSILENT`, also when no program of hanji runs.

Reason: Windows deletes no file of a running program, and a holder without its files is of no use. Another copy of hanji, such as one that a person unpacked or built, is not what they remove. The tabs and the settings are the work of the person, and hanji finds them again when it is installed later.

Rejected: ending every process with the name `hanji-holder.exe`. It ends the tabs of the other copy. Rejected: refusing to remove while hanji runs. The person has no way to end the holder. Rejected: a second question on whether the tabs and the settings are deleted too. The readme names the two folders for who wants that. Rejected: asking only while a program of hanji runs. No other question is left, so one press in the start menu or among the installed apps would then take hanji away.

The key of the registry for the notifications is written by the window program and is of no use without it, so it goes too.

### The entry in the start menu names no identity for notifications

Reason: hanji names itself to the notifications with a key of the registry when it first needs it, and that works for a copy that nobody installed too.

Rejected: an entry that carries the identity `kr.co.salesmaker.hanji`. The name of hanji would then stand in two places, and what a click on a notification does while hanji does not run would have to be decided again.

### The installer refuses Windows on Arm and a Windows before 11

Reason: the spec `windows` promises hanji on Windows 11 on x86_64, and on neither of the others was hanji tried. Windows on Arm would run the installer by emulation.

Rejected: letting it install there. The person would find what does not work in their tabs.

One text of our own says it in both cases, in place of the texts that Inno Setup brings for them. It names the processor as `x64 기반 프로세서`, the words of Windows, and not `x86_64`.

### The pages are in Korean, and the three texts of our own are as the window speaks

Reason: every text of the window is in Korean. Inno Setup brings the Korean texts of its pages with it.

Rejected: Korean and English by the language of Windows. A person who reads English pages would get a window in Korean.

The three texts:

| Where | Text |
| --- | --- |
| Another processor, or a Windows before 11 | `hanji를 설치하지 못했어요. x64 기반 프로세서를 쓰는 Windows 11에서 설치해 주세요` |
| A file cannot be moved | `hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요` |
| Before the removal | `hanji를 제거할까요? 열린 탭의 프로그램이 모두 끝나요. 탭 기록과 설정은 남아요` |

Cost: the texts that Inno Setup brings end in another form of politeness than ours.

### One script makes the installer, and takes the compiler by its hash

`crates/hanji-window/installer/` holds the script of Inno Setup and a TypeScript script that takes the folder of the programs. It fetches Inno Setup 7.1.1 for x64 from the release `is-7_1_1` of `jrsoftware/issrc`, compares its hash, unpacks it into a folder of the run and makes the installer.

Reason: the console host and the distributions of the tests are taken in the same way, by an address and a hash that the repository names. The folder lies under `crates/`, whose files start the workflow for Windows, and `hanji-window` is the crate that is built for Windows alone.

Rejected: the Inno Setup that the computer of GitHub holds. It is another release, and it changes with the image without a change of the repository. Rejected: the package of Inno Setup that `choco` installs. A second host would stand between the repository and the file whose hash it names.

### The licenses of the libraries go with the programs, in one file

The script that makes the installer writes `THIRD-PARTY-NOTICES.txt` from what the three programs link: the libraries that `cargo tree` names for `x86_64-pc-windows-msvc`, without those of tests, of builds and of macros, and the standard library of Rust. For each it takes the texts of the license from the package of the library. The repository keeps the texts for the standard library, and for each version of a library whose package holds none.

Reason: the licenses of those libraries ask that their notices go with a copy of the programs in binary form, and the installer is such a copy. Read from what is linked, the file follows each change of `Cargo.lock`, and the run of the pull request that brings a library without a license text fails.

Rejected:

- A release without them. It breaks what the licenses ask.
- A list that is kept by hand. A new library would be missing from it, and nothing would tell.
- Every library that `Cargo.lock` names. It holds those of the tests and of macOS too, which no person gets with the installer.
- The file as a fourth file of a release. The programs reach a person with the installer alone, which carries the file, so a second copy adds nothing that the licenses ask. A release keeps its three files, and `SHA256SUMS` its two lines.

Cost: when this is written the programs link 108 packages on Windows, and one of them, `windows-permissions` 0.2.4 under the MIT license, holds no text of it. Its text has to be kept in the repository before the first installer is made, and a newer version of such a library needs its text again.

### Each run for Windows tries the installer, and a release tries the one that it publishes

`windows.yml` makes the installer from the programs that its tests use, built without the profile `release`, and runs the tests of the installer on its computer. `release.yml` runs the same tests with the released file.

Reason: a fault of the installer is then found in the pull request that brings it, and not when `main` was already changed. The tests install into the folder of the user and write into their registry, so they run on a computer of GitHub alone, and are marked as ignored like the other tests of that kind.

Rejected: trying the installer in the release alone. The first failure would come after the merge into `main`. Rejected: the profile `release` for each pull request, which adds about two minutes to a run for programs that nobody downloads.

### No signature

Reason: a signature that takes the warning away costs money each month or year and needs a checked identity, and the warning goes only after many installations. A signature that is added later changes nothing of the releases before it.

Rejected: a certificate that we make ourselves. Windows treats it like none until the person trusts it by hand.

Cost: SmartScreen warns for each version anew, because the reputation of an unsigned file is that of its bytes. Where Smart App Control is on, there is no way to start the installer, and the readme says so. `SHA256SUMS` stands beside the installer, so it shows a broken download and not an exchanged release.

## macOS

A release holds no file for macOS. Every build of `Hanji.app` is signed with the certificate `Hanji Build`, which `bundle/signing.ts` looks for in the keychain of the computer that builds. The requirement "Permissions outlive a build" of the spec `window` asks for the same certificate from build to build, because macOS ties the permissions that a person gave to it.

A release would build on a computer of GitHub, which is made new for each run and holds no certificate. A certificate made in each run would have macOS ask for every permission again after each update. The same certificate in each run has to be kept somewhere that the run can read, such as a secret of the repository, and where that is, is not decided.

Until it is decided, the readme leads a person with a Mac to the build that it gives today, and `bundle/` stays as it is.

## What the first release needs beyond this unit

- `main` is 41 commits behind `develop` when this is written. The pull request of `develop` into `main` that makes the first release carries all of them, the whole of hanji on Windows among them. Each of them has to be ready to be released.
- `main` has the version `0.1.0` and `develop` has `0.3.0`. No tag is there, so `0.3.0` is new, and the first release is `v0.3.0` unless the version is raised before.
- The step on the version runs for that pull request from its own files, although `main` does not hold them yet.
- The address of the newest installer answers from the first release on. The readme that names it reaches `main`, whose readme GitHub shows first, with the same merge, and the address gives nothing while that release is built.
- No secret and no setting of GitHub is needed. The job that publishes asks for the right to write in its own file.

## Details

- The step on the version takes the tags from `git ls-remote`, keeps those that are counted, orders them with `sort -V`, and reads the line `version = "…"` of `Cargo.toml`, which that file holds once.
- `AppId` of the installer is made once and never changed. Inno Setup finds the installed version by it.
- The entry of the start menu lies at the top of the programs of the user, without a folder around it.
- The checkout of the release keeps the ends of the lines as the repository has them, and takes the submodule, as `windows.yml` does.
- The tests that read the workflows, the script of the installer and the readme run with the tests of the crates on every system. The step on the version is run in a repository that the test makes.

## Design levels

This unit touches the levels code, architecture and content. The pages of the installer are those of Inno Setup.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The TypeScript script fetches the compiler and names the files and the version. The script of Inno Setup says what happens on the computer of a person | `installer-for-windows`: "The installer of a folder", "A first installation" |
| Code | Are external values kept apart? | The compiler is compared with a hash before it is started, each of the six files that the script is given is looked for, and so is the license of each library, before the installer is made | `installer-for-windows`: "Another file in the place of the compiler", "A file of hanji is missing", "Nobody has the text" |
| Code | Does success also hold on the combined path? | The tests run the installer itself with a running holder, and the release runs them with the file that it publishes | `installer-for-windows`: "A tab runs while hanji is updated", "The installer of a release" |
| Architecture | Who owns the data and the rules? | `Cargo.toml` owns the version, and a tag says which one was released. The installer owns `%LOCALAPPDATA%\Programs\hanji`. The holder and the person own the two folders of the tabs and the settings | `releases`: "A version that is not new"; `installer-for-windows`: "hanji is removed while a tab runs" |
| Architecture | Do the dependencies point in the intended direction? | The installer names the files of hanji. No program of hanji knows of the installer | `installer-for-windows`: "A holder of another folder runs" |
| Architecture | What is compatible? | A holder of before goes on with the app of after. The tabs, the settings and the artifact of `develop` keep their form | `installer-for-windows`: "A tab runs while hanji is updated", "A tab of before tells its place after the update" |
| Architecture | How far does a failure reach? | A file that cannot be moved leaves the installed version. A broken installation leaves the running programs, and the next run completes it. A step of the workflow that fails leaves no release | `installer-for-windows`: "Another program holds a file", "A folder that lacks files"; `releases`: "A program that is not one of the release" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | The installer completes a folder that lacks files, which is kept for an installation that Windows or the disk broke off. An installer without one of the six files is not made | `installer-for-windows`: "A folder that lacks files", "A file of hanji is missing" |
| Content | Do the texts say what happened and what the person can do? | The two of our own on an installation that was not made do, and the question before the removal says what ends and what stays. The readme explains the two texts of the window that a person can meet after an update | `installer-for-windows`: "Another program holds a file", "What the installer says on another Windows", "The person answers no"; `releases`: "What hanji shows until the person signed out" |

## Risks

- That a running program, its loaded `conpty.dll` and a running `OpenConsole.exe` can be moved and that the holder then goes on is taken from what is known of Windows, and was not run for this design. The build tries it first. When it does not hold, the decision on updates is made again, and with it the requirement "An installation ends no program of hanji".
- The artifact `hanji-for-windows` of a push to `develop` goes on without the licenses of the libraries. This unit does not change it.
- A scanner for malware can take an unsigned installer, or a file in it, for malware. The titles of two reports on WezTerm tell of that ([3980](https://github.com/wezterm/wezterm/issues/3980), [5198](https://github.com/wezterm/wezterm/issues/5198)). Nothing here finds it out.
- Two installers that run at once for one user are not kept apart.
- A person who starts hanji in the moment between the moving and the writing of the files finds a file missing, and starts it again.

## Not verified

| What is not known | What shows it |
| --- | --- |
| The premise of the first risk | The tests "A tab runs while hanji is updated" and "The window is open while hanji is updated" on a computer of GitHub |
| What a new tab does in the holder of before when the update brought another release of the console host | An update between two such releases, with a tab that runs |
| What SmartScreen and Smart App Control show for this installer, and the words of the warning and of its buttons on a Korean Windows | A download of the first release with a browser on a PC with Windows 11. The words are compared with the readme before the release |
| Whether a Korean Windows names the processor `x64 기반 프로세서` | The page of the settings of a Korean Windows 11 that tells the kind of the system |
| Whether the holder uses no other installed file than its own before it opened a tab | The test "One file of before is in use" |
| Whether the hash of Inno Setup 7.1.1 is the one that GitHub gives for `innosetup-7.1.1-x64.exe`, `8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0` | A download by the build |
| How long the tests of the installer take | The first run of the workflow |
| Whether the uninstaller can find the programs of its folder by their path without the rights of an administrator | The test "hanji is removed while a tab runs" |

## Scenario review

Searched: 28 requirements with 56 scenarios. The run returned 116 clauses, 20 of them not shown (8 with no scenario, 12 in part), and 8 behaviors.

Ended: 2026-12-29T11:23:43Z

Cut:

- `releases`, "Only a new version is released" was split: the sentences on two runs of the workflow are a behavior of their own, now "One release is made at a time", which took the scenario "A push while a release is built".
- Written before the search, when the licence texts of the libraries joined the unit: in `installer-for-windows` the requirements "The notices name each library that the installed programs link" and "No installer is made without the license of a library"; in `releases` the requirement "The readme says where the licenses of the libraries are". The requirements and scenarios that list the files of the installer were reworded for the seventh file.
- Nothing was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `releases`: the tag is made with the release and not before it, in part: a step that pushes the tag first | | "What makes the tag" says that no step pushes a tag and that the command that makes the release makes the tag |
| `releases`: a tag that does not begin with `v` is not counted | | "Tags that are not counted" |
| `releases`: a tag that begins with `v` and is no version, such as `vendor-1`, fails the step for every version | The requirement now says "No other tag is counted" | "Tags that are not counted" |
| `releases`: a run that waits gives way to the run of a later push, and its version is not released | | No check of the repository can show it. It left the requirement and stands in the costs of the proposal and in the decision "One release is made at a time" |
| `releases`: a pull request whose base is changed to `main` is looked at when it gets its next commit | | "The base of a pull request is changed to main" |
| `releases`: the console host loads no other library, in part | | "The build of the programs" and "A program that is not one of the release" name the files of the console host |
| `releases`: the readme names `SHA256SUMS` as what holds the checksum to compare with | | "The checksum to compare with" |
| `releases`: Windows shows a warning at the first start because the installer carries no signature | | "What the section says of the first start" |
| `releases`: the tabs go on in the holder of the version before, and the two folders stay, in part | | "An update", "A removal" |
| `releases`: the readme does not tell what hanji shows after an update until the person signed out | The requirement now says "It says what hanji shows until then" and "It says that neither text tells of a failed update" | "What hanji shows until the person signed out" |
| `releases`: the section "Building the app" loses what it says | The proposal: "keeps the build there as it is". The requirement now says "That section keeps what it says of the build on a Mac" | "What the section on the build keeps" |
| `installer-for-windows`: the installer puts an icon on the desktop, changes `PATH` or has hanji start at the sign-in | The requirement now says "the installer makes nothing: it puts no icon on the desktop, does not change `PATH`, and has nothing start at the sign-in" | "What the installer does not make" |
| `installer-for-windows`: the installer starts hanji at its end | The new requirement "The installer starts no program of hanji" | "The end of an installation", "The last page of the installer" |
| `installer-for-windows`: the installer asks for no program to be closed | | "Nobody is asked to close a program" |
| `installer-for-windows`: the files of the version before are moved into `replaced` | | "A tab runs while hanji is updated" |
| `installer-for-windows`: the unused files of a version before are deleted and the used ones stay, in part: one file in use beside others that are not | | "One file of before is in use" |
| `installer-for-windows`: a second update before the person signed out fails, because the first holder still runs under the name that a file would be moved to | The requirement now says "into a folder of its own inside the folder `replaced`" and "stands in the way of no later installation" | "The holder of before runs through two updates" |
| `installer-for-windows`: the installer says that it does not run on this Windows | | "What the installer says on another Windows", and the requirement holds the text |
| `installer-for-windows`: the uninstaller and the messages of the script are in Korean, in part | | "The language of the installer" |
| `installer-for-windows`: the logs stay after a removal, in part | | "hanji is removed while a tab runs" |
| `installer-for-windows`: the words of the question, and what "nothing changes" covers, in part | | "The person answers no" |
| `installer-for-windows`: started while no program of hanji runs, the uninstaller takes hanji away without a question | The proposal: "It asks first". The requirement now says "It asks each time that it is started without the word `/VERYSILENT`, also when no program of hanji runs" | "No program of hanji runs", under "The uninstaller asks before it ends the tabs" |
| `installer-for-windows`: the compiler comes from one release with one address and one hash; a script that uses an Inno Setup of the computer passes | The requirement now says "uses no Inno Setup that the computer holds" | "The compiler that makes the installer" |
| `installer-for-windows`: each run for Windows tries an installer of its own programs, in part: a push to `develop`, the programs of that run, and an installer that is not made | | "A run for a change of the installer", "An installer that fails its tests, or is not made" |

Asked:

- none

Dropped:

- Two pull requests into `main` with the same version are open at once, and both pass. `develop` alone is merged into `main`, so two such pull requests are not open at once, and the requirement "Only a new version is released" fails the release of a version that is not new.
- The tests of the programs fail for the pushed commit, and the release is published. A commit reaches `main` through a pull request whose checks passed. The proposal names a second run of those tests among what stays out.

Not searched:

- `releases`: the sentence "No other tag is counted", the sentences on what hanji shows until the person signed out, and the sentence that the section on the build keeps what it says; the scenarios "Tags that are not counted", "The base of a pull request is changed to main", "The checksum to compare with", "What hanji shows until the person signed out" and "What the section on the build keeps"
- `installer-for-windows`: the requirement "The installer starts no program of hanji"; the sentences on what the installer does not make, on a folder of its own for each installation inside `replaced`, on the folders inside `replaced` that are taken away, on the text for another Windows, on the question at each start, and on the Inno Setup of the computer; the scenarios "What the installer does not make", "The end of an installation", "The last page of the installer", "The holder of before runs through two updates", "Nobody is asked to close a program", "One file of before is in use", "What the installer says on another Windows", "No program of hanji runs" under "The uninstaller asks before it ends the tabs", and "The compiler that makes the installer"
- The scenarios that were reworded, which the table names, and "A run for a change of the installer" and "An installer that fails its tests, or is not made", which got new names
