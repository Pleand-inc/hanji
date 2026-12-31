# Design

## Context

What was read or run on 2026-12-31:

| What | How it is known |
| --- | --- |
| The release v0.5.0 holds the package and the installer, each under two names, and `SHA256SUMS` with a line for each of the four | The file was downloaded and read |
| On a Windows of GitHub the installer of v0.5.0, downloaded with `curl.exe`, has no mark of a download, installs without a page with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, and does so again over itself, each time with the status 0 | A run |
| The installer for Windows moves files in use aside, and puts them back when one cannot be moved | The spec `installer-for-windows`, whose tests run on each pull request |
| On a Mac of GitHub with macOS 26 an administrator without the rights of root exchanged an app that a package had installed for a new one in one step, and could delete nothing of the one from before. It belonged to `root:wheel`, and the right of its group to write changed nothing, because an administrator is not in that group | A run with small apps |
| `pkgbuild` packs a file of the one who runs it as `root:wheel`, with the option `--ownership preserve-other` too, and keeps the mode | A run, and the list that `lsbom` prints |
| The package of v0.5.0 that `curl` brought is unpacked with `pkgutil --expand-full` without the rights of root, and the app in it passes `codesign --verify --strict` | The same run on the Mac of GitHub |
| The requirement by which macOS knows the app stays the same from release to release, because one certificate signs each | The specs `releases` and `installer-for-macos` |

## Decisions

### The command installs what a release holds today

The command takes the package and the installer that a person opens. So one file is made, signed, tried and named in `SHA256SUMS`, and the command and a person install the same bytes. A file of its own for the command, such as an archive of the app, would be a third thing to make and to try for each release.

### The installed app stays at its place

A folder for each version, with a link that points to the one in use, suits a program without a window. hanji is an app: its permissions, its place in the Dock and its service hang on `/Applications/Hanji.app` and on the signature. On Windows the start menu and the job at the sign-in name the folder of the installer. So the command changes what stands at that place, and the way back is the same command with a lower version, which downloads it again.

### On a Mac two folders are exchanged in one step

macOS has a rename that exchanges two names (`RENAME_SWAP`). `hanji-system` links `rustix`, which offers it. With two renames the app would be missing for a moment, and a command that ends there would leave no app. The program that runs keeps its files, because the exchange changes names and no file.

### The app of the package can be changed by an administrator

An app that belongs to root alone can be exchanged by an administrator and not deleted by them, so each first update would leave the app from before in `/Applications` under another name. An app that a person drags into `/Applications` belongs to them, so who may change an app there is wider for most apps than for the hanji of today. A user who is no administrator can change neither.

### A script of the package gives the app to the administrators

`pkgbuild` names no other group than `wheel` for a file of the one who runs it. The package holds a script of two commands, which macOS runs as root after the files stand in `/Applications`: one gives the app to the group `admin`, and one gives that group the right to write.

Rejected:

- Packing files that belong to root on the disk, with `--ownership preserve`. Whoever makes the package would need the rights of root, also for its tests.
- Writing the group into the list and the contents of the finished package. The code would know the inner form of a package, which macOS makes and reads by itself.

The unit that made the package gave it no script, because a script that moves the app from before aside would have to keep and remove a folder as root by a rule of its own. This one moves and removes nothing.

Cost: a person who reads the package finds a script that runs as root.

### The signature decides on a Mac, and the checksum on both

The checksum finds a file that broke on the way. It does not find a release that somebody exchanged, because `SHA256SUMS` lies beside the file. On a Mac the new app has to meet the requirement of the installed one, which nobody meets without the certificate. This also keeps the permissions that the person gave. A hanji that was built on the Mac meets no release by it, and the command then points to the README. On Windows the installer carries no signature, and the command promises no more than the checksum.

### `--from` takes a release from a folder

A version can be tried on a computer before it is released, and a computer without a connection can be updated. The tests and the trial of the command use the same way, so no hidden address stands in the program.

### The command neither looks for a version by itself nor starts hanji again

A person chooses the moment. The window holds what they type, so the command says what brings the new version and leaves the moment to them.

### The lock is the one that hanji has

`hanji-system` has a lock on a file that the system lets go when its process ends, so an update that was ended holds back no later one. The files of an update stand in one folder beside it, and the next update empties that folder.

## Where the parts are

| Part | Its place |
| --- | --- |
| Which release is asked for, and the order of the steps | `crates/hanji-app/src/update.rs` |
| The release: its address or its folder, `SHA256SUMS`, the download | `crates/hanji-app/src/update/release.rs` |
| The exchange on a Mac | `crates/hanji-app/src/update/on_unix.rs` |
| The start of the installer | `crates/hanji-app/src/update/on_windows.rs` |
| The one step that exchanges two folders | `exchange` in `crates/hanji-system/src/unix/files.rs` |

## Accepted

- A version before 0.7.0 has no `hanji update`. The step to 0.7.0 is made by the package or the installer.
- After a step to a lower version the holder of the higher one goes on, as the spec `holder` says of an app without a newer version. The command names it. When the two share no version of the protocol, the window says that the versions do not fit.
- On Windows an installer that a command started can go on after that command was ended, and a second `hanji update` can start another beside it. What an installer leaves that is ended in the middle is in the spec `installer-for-windows`.
- On Windows the holder of the new version runs after the next sign-in, as after the installer.

## Scenario review

One run searched 18 requirements, the 3 modified ones only where they differ from the main specs: 88 clauses, 27 of them not shown or shown in part, and 14 behaviors.

Ended: 2026-12-31T11:37:37Z

A second run searched the two requirements of the package that the script changed, "The package starts nothing" and "The package is tried before it reaches a person", where they differ from the main spec: 9 clauses, 4 of them not shown or shown in part, and 2 behaviors.

Ended: 2026-12-31T12:08:59Z

Cut:

- The scenario "The new app cannot take the place" of "On a Mac the installed app is exchanged as a whole" was taken out, because one step exchanges the two apps and no second rename can fail. "The command is ended while it runs" was written in its place.
- "The installed app cannot be renamed" was reworded to "The installed app cannot be exchanged", for the same reason.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The version is learned from `SHA256SUMS` | "It learns the version of the newest release from the names in its `SHA256SUMS`" | "No newer release" |
| A version that is higher and not the newest | "installs the release of that version" | "A higher version that is not the newest" |
| The name with the version, the text for a file that lacks, the same version, no other computer | "`hanji update --from <folder>` installs the version whose files the folder holds" | "A folder with a release", "A folder that lacks a file" |
| No line names the file | "or no line names the file" | "A release without a file for this system" |
| 30 seconds without bytes, a failure of the server, 404 for the newest release | "or because the server answers with a failure" | "The connection breaks in the middle", "The server fails" |
| A file that cannot be read, a disk without room | A requirement that this review added | "Each other failure is told with its cause" |
| The installed hanji is updated, and a build downloads nothing | "The command updates the hanji whose program carries it out" | "The hanji of an installer", "A build in another folder" |
| Who can write the app after an update, a second administrator | "An administrator can change the app that the package for macOS installs without a password" of the proposal | "The app after an update", "A second administrator" |
| A tab that is opened after the update | "The window, the holder and the programs of the tabs go on" of the proposal | "A tab is opened after the update" |
| An older app of the same certificate under a newer name | "On a Mac the signature and the version of the app find that" of the proposal | "An older app under a newer name" |
| The app from before cannot be taken away | A requirement that this review added | "On a Mac an app from before that stays is named" |
| The command is ended while the installer runs | "and goes on to its end when the command is ended meanwhile" | "The command is ended while the installer runs" |
| The moment of the lines after the change, hanji is not started, a lower version on a Mac | "the command says what brings the new version" of the proposal | "The lines of an update", "hanji does not run", "A lower version on a Mac" |
| No question at the screen, the same with an open window | "The command asks no question, neither in the shell nor by the system" | "At the screen" |
| A second update while the first installs, two users of one Mac | "The updates of two users of one Mac take nothing of each other away" | "A second update", "Two users of one Mac" |
| Files after each other end, and after an end at another moment | "nothing that it downloaded or unpacked is left on the computer" | "After the end", "What a broken-off update left" |
| A package over an app that root alone can write | "An administrator can change it without a password" | "Over an app that root alone can write" |
| No page and no password in the readme, and the place of the program | "gives the command that runs `hanji update` with the whole place of the program" | "An update", "A newer package" |
| The script "does nothing else" | "gives that group the right to write it, and does nothing else" | "The scripts of the package" names the two commands, no third, and no other place |
| The trial updates with `--from` and the given package, twice, without the rights of root | "It then has the installed app update itself" | "The updates of the trial" |
| An update by the command that ends the window or the program of a tab passes the trial | "The window, the holder and the programs of the tabs go on" of the proposal | "The updates of the trial", "A package that fails its trial" |
| An update by the command that leaves the app with other rights passes the trial | The spec `update-command`, "The app after an update" | "The updates of the trial", "A package that fails its trial" |

Asked:

- none. What nothing written settled was decided in this review: the text and the status of each other failure, the app from before that stays, the second user of a Mac, and the line on the program that keeps the tabs after a lower version.

Dropped:

- "It ends no program of hanji" of the requirement on the lines: "The programs that run" shows it, under the exchange on a Mac and under the installer on Windows.
- "puts it beside the installed app under another name": "Two users of one Mac" and "What a broken-off update left" name that app.
- "No administrator password is asked for": "Over a connection of SSH" ends without a person.
- A build that a person copied into the folder of the installer: the requirement now speaks of the folder, and the proposal too.
- "or with the computer": what the end of the computer leaves is what SIGKILL leaves, a file without its holder and the folders of the update.

Not searched: what this review added
