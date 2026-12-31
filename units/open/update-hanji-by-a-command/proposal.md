# Proposal

## Why

A newer version of hanji is installed by opening an installer each time. On a Mac each downloaded package is refused at the first try, is then opened through the system settings, and asks for the password of an administrator. On Windows a warning stands before the pages of the installer. A person who works in a terminal wants one command that takes the newer version, without a page of an installer, and wants to choose the moment: hanji is not to update itself.

## What Changes

- `hanji update` takes the newest release, and `hanji update <version>` takes the release of that version, also a lower one, which is the way back.
- The command downloads the file to install that a release holds today, compares it with `SHA256SUMS` of the release, and puts hanji into its place: on Windows it runs the installer without a page, and on a Mac it takes the app out of the package and exchanges the installed app for it.
- `hanji update --from <folder>` takes the files of a release from a folder of the computer in place of GitHub.
- The window, the holder and the programs of the tabs go on, and the command says what brings the new version.
- An administrator can change the app that the package for macOS installs without a password, as they can change an app that they dragged into `/Applications`, so that the command can take the app from before away.
- `README.md` gives the command first for a newer version, on both systems, and the installer after it.

Not in this change:

- hanji looks for no newer version by itself, and tells of none.
- The first installation, which stays the package and the installer.
- A new file in a release.
- An update of a hanji outside the folder into which an installer puts it, such as a build.
- A signature of Apple or of Microsoft.

## Capabilities

### New Capabilities

- `update-command`: what `hanji update` takes, what it refuses, what it leaves as it was, and what it prints.

### Modified Capabilities

- `installer-for-macos`: who can change the installed app.
- `releases`: what the readme says of a newer version on each system.

## Impact

- `crates/hanji-app`: the command, in a module of its own. No new library.
- `bundle/`: the rights of the files of the package, and the trial of an update by the command on a Mac of GitHub. `.github/workflows/`: the same trial on Windows.
- The versions up to the one that brings the command do not have it. The step to that version is one more installation in the way of today.
- `SHA256SUMS` lies beside the files that it names. Who can exchange the files of a release can exchange it too. On a Mac the signature and the version of the app find that; on Windows nothing does, as nothing does today.
