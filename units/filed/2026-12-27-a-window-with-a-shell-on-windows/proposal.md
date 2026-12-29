# A window with a shell on Windows

## Why

hanji runs on macOS alone. A person who works on Windows and on Macs wants the same hanji on each of them, with the same features.

- The window program is written for AppKit, and `hanji-app` and `hanji-holder` call Unix and macOS: pseudo-terminals, Unix sockets, `kqueue`, signals and launchd.
- No part of hanji was ever built or run on Windows, so nothing shows how much of it works there.

This unit is the first step on Windows. It joins the thinnest path that really runs, from the holder to the window, before any one part is carried over whole.

## What Changes

- On Windows 11 a person starts `hanji.exe` and gets a window with one tab. The program of the tab runs, its output is drawn, and what the person types reaches it.
- The window, `hanji-app` and the holder are three programs as on macOS: `hanji.exe`, `hanji-app.exe` and `hanji-holder.exe`. `hanji-app` and the holder are built from the crates that macOS builds them from.
- The holder holds the program of a tab in a pseudo console of Windows, and apps reach it over a named pipe that lets in the user alone.
- The files of the holder are under `%LOCALAPPDATA%\hanji`, and the configuration of the user under `%APPDATA%\hanji`.
- The default command of a new tab is `claude`, as on macOS, without the settings that make Claude Code report to hanji.
- The window can be closed and opened again: the holder and the program of the tab go on, and the tab shows what it showed.
- A new crate, `hanji-system`, holds the calls of the operating system that `hanji-app` and the holder share, once for Unix and once for Windows. The two crates take their sockets, their waiting, their pseudo-terminals and their folders from it.
- A new crate, `hanji-window`, is the window program for Windows, in Rust. It reads the messages that the window program of macOS reads, draws the picture, and sends keys and text.
- The code for Windows holds no `unsafe`, as the code for macOS holds none.
- A workflow of GitHub builds hanji on a Windows computer of GitHub, checks it, tests it, and runs it once with a shell in its tab.

## What it costs

- The code of `hanji-app` and of the holder that calls the system moves into the new crate. What they do on macOS does not change, and the tests of macOS show it.
- On Windows the holder and the app use two threads for each connection and each pseudo console, where macOS waits in one thread.
- Each pull request that changes the code runs a Windows computer of GitHub. For a public repository these runs are free.

## What stays out

Each of these is a later unit, and hanji on Windows lacks it until then.

- More than one tab, the mouse, the menus, the clipboard, the drawer, finding and the settings window.
- The keys that macOS gives with `cmd`.
- Hangul while it is composed. A finished syllable reaches the program.
- The upgrade that keeps the tabs. In this unit the programs of the tabs end with the holder.
- Reports of agents, `send-text`, notifications and the badge.
- Remote access from another device.
- A tab that starts in WSL by itself. A tab whose command is `wsl.exe` works as any command does.
- Installing, signing, and the start of the holder at sign-in.
- A display with a scale other than 100%. The window is drawn there, and may be small or unsharp.
- A look at hanji on a Windows computer of a person. This unit is seen on a computer of GitHub, which has no graphics card, so the time of a frame is not measured.
- New names for the key numbers and the bits of the modifiers, which are those of macOS today.

## Capabilities

### New Capabilities

- `windows`: what hanji is on Windows, where its form differs from the other specs: its programs, the pseudo console, the named pipe, the places of its files, the window program, and the checks that run on Windows.

### Modified Capabilities

- None.

## Impact

- `crates/hanji-system`: new. Endpoints that do not block, one wait, the pair that wakes a loop, a pseudo-terminal with its program, the folders of hanji and the user, each for Unix and for Windows.
- `crates/hanji-holder` and `crates/hanji-app`: they take those things from `hanji-system`. The handover, the reports of agents, keeping the computer awake and remote access are built for Unix alone.
- `crates/hanji-window`: new, built for Windows alone.
- `.github/workflows`: a workflow that runs on Windows.
- `Cargo.toml` and `Cargo.lock`: the two crates and their dependencies for Windows.
- The bundle for macOS is built as before, and an installed hanji on a Mac changes in nothing that a person sees.
