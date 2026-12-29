# Releases of hanji, with an installer for Windows

## Why

hanji has no release. On Windows a person gets it from the artifact `hanji-for-windows` of a run of the workflow: they need an account of GitHub, find the run, unpack six files into a folder of their choice and start `hanji.exe` there. The artifact expires after 90 days, no address leads to the newest one, and nothing puts hanji into the start menu, updates it or takes it away. The readme names no way to get hanji on Windows at all.

An update by hand fails while hanji runs. The holder goes on after the window is closed, and Windows writes no new file over the file of a running program.

## What Changes

- **A push to `main` starts a release under the version of `Cargo.toml`.** A workflow builds the three programs for Windows, makes the installer, tries it and publishes it with a file of checksums. It makes one release at a time, releases a version once, and changes no file of a released one.
- **A pull request into `main` whose version is not higher than each released one fails its check**, so a forgotten version is found before the merge.
- **An installer for Windows.** It puts the files of today's artifact into one folder of the user, with an entry in the start menu and an uninstaller, and asks for no rights of an administrator. It puts no icon on the desktop, does not change `PATH`, has nothing start at the sign-in, and starts no program of hanji.
- **The licenses of the libraries come with the installer.** It puts `THIRD-PARTY-NOTICES.txt` beside the programs, with each library that they link on Windows and the text of its license. The readme says where the file is.
- **An update ends no tab.** The installer moves the files of the running programs aside and puts the new ones in their places. The programs of the tabs go on, and the next start of hanji is the new version.
- **The uninstaller ends hanji and leaves the tabs and the settings.** It asks first, each time that a person starts it, and says that the programs of the open tabs end with hanji.
- **One address gives the newest installer.** Each release holds the installer a second time under a name without the version.
- **Each pull request that changes hanji for Windows tries the installer**, so a fault is found before the release.
- **The readme says how hanji is installed**: the address, what Windows shows at the first start of an installer without a signature and how it is started then, what an update and a removal do, and what hanji shows after an update until the person signed out. It says that a release holds nothing for macOS, and keeps the build there as it is.

## What it costs

- A version whose run waits while another release is built is not released when a later commit is pushed to `main` in that time. The release of the later commit holds its changes.
- A person sees the warning of SmartScreen at the first start of each version, and has to choose to run the installer. Where Smart App Control is on, hanji cannot be installed.
- After an update the holder of the version before goes on until the person signs out of Windows. The app says in its notice `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` at each start until then. When an app no longer speaks the protocol of that holder, its window shows that the versions do not fit until the person signed out and in.
- The files of the version before that a running program uses stay in the folder `replaced` until an installation after the end of that program, or the removal.
- An installation that Windows ends in its middle, or that finds no room on the disk, leaves a folder without some of its files. The programs that run go on, hanji may not start, and the installer has to be run again.
- Each run of the workflow for Windows takes the time to make an installer and to run its tests.

## What stays out

- A file for macOS in a release. The design says what it waits for.
- A second run of the tests of the programs. The release runs the tests of the installer, and those of the programs ran before the commit reached `main`.
- A signature of the installer.
- A new version that looks for itself and installs itself.
- A holder of Windows that hands its tabs over to a newer one, and a request to a holder to end by itself.
- An installer for Windows on Arm, and one for all users of a computer.
- An icon of hanji for Windows. The programs have none, so the entry in the start menu shows the one that Windows gives a program without an icon.
- The artifact `hanji-for-windows` of a push to `develop`. It stays as it is, without the licenses of the libraries.

## Capabilities

### New Capabilities

- `releases`: when a version is released, which files a release holds, and what the readme says of taking one.
- `installer-for-windows`: what the installer puts on a computer, what an update and a removal do, and how the installer is made and tried.

### Modified Capabilities

- none

## Impact

- `.github/workflows/release.yml` and `.github/workflows/version.yml` are new.
- `.github/workflows/windows.yml` gets the steps that make the installer from the programs of its tests and try it. What starts it, what it tests today and what it keeps stay.
- `crates/hanji-window/installer/`: the script of Inno Setup, the TypeScript script that fetches the compiler, writes the licenses of the libraries and makes the installer, and the license texts that the repository keeps. New.
- `crates/hanji-app/tests/`: tests of the installer on Windows, and tests that read the two new workflows, the script of the installer and the readme.
- `README.md`: the first sentence, the section "Installing", and a sentence in the section "Licence".
- No code of a program changes, no secret is added, and no setting of GitHub is changed.
- After a merge into `main` the release and its tag are public, and a copy that someone took of it stays.
