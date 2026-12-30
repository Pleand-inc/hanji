# Files pasted into a tab of WSL

## Why

On Windows a tab runs its agent in a distribution of WSL when Windows lacks the program, or when the command of the tab is `wsl.exe`. A person who copies a file in the Explorer and pastes it into such a tab gets the path as Windows writes it, such as `C:\work\a.png`. A program of the distribution opens no file by that path: it knows the file as `/mnt/c/work/a.png`. So an agent in WSL cannot read a picture or a document that is pasted for it, and the person has to write the path by hand.

The app makes the text of a paste, and only the holder knows what it started in a terminal.

## What Changes

- **A terminal has the name of the distribution in which its program runs, or none.** It has one when the holder started the command in the default distribution because Windows lacks the program, and when the program of the command is `wsl.exe`: the one that `-d` or `--distribution` names, and the default one without either. A `wsl.exe` that chooses its distribution by another thing than a name, with an identifier or with `--system`, has none.
- **The holder tells it to a viewer** with a new message of the version 6 of the protocol. A viewer of an older version is told what it was told before.
- **A file that is pasted into a terminal with a distribution gets its path inside**: `/mnt/c/…` for a file on a drive, and `/home/…` for a file of the share of that distribution. Each path stands in the quotes of a POSIX shell, as on macOS.
- **A file that no program of the distribution can open**, such as one of another share, is pasted as Windows writes it, in the same quotes, and hanji tells nothing.
- **The programs get the version 0.6.0**, as the list of the versions of the protocol asks.

## What it costs

- One more version of the protocol, which each later version of hanji speaks beside the others.
- On Windows the app ends no holder that runs. After an update the holder of before stays until the person signs out, and until then a file is pasted into each tab as Windows writes it.

## Limits

- `/mnt/` is taken as the place of the drives. In a distribution whose `/etc/wsl.conf` mounts them elsewhere, or that did not mount the drive of the file, the pasted path names no file.
- A distribution that the person entered by typing `wsl` in a shell of Windows is not known to the holder. A file is pasted there as Windows writes it. The same holds for a command that starts `wsl.exe` by another program, such as a `.cmd` file.
- Into the terminal of a `wsl.exe` that chooses its distribution by an identifier or with `--system`, a file is pasted as Windows writes it.

## What stays out

- Opening a file from a path or an address that a program of a distribution printed.
- A text that is pasted. It stays as it is, also where it reads as a path.
- A paste into a field, into the bar that finds or into the panel, which stays as it is.
- Asking a distribution where its drives are.
- macOS, where no terminal has a distribution.

## Capabilities

### Modified Capabilities

- `holder`
- `windows`

## Impact

- `crates/hanji-protocol`: the new message, the version 6 and the list of the versions.
- `crates/hanji-system`: the name of the distribution of a started program, and the one rule for a path of Windows inside a distribution.
- `crates/hanji-holder`: the name beside the run of a terminal, and the message by the version of the viewer.
- `crates/hanji-app`: the name beside what the app knows of a terminal, and the text of a paste.
- `Cargo.toml` and the seven files `Cargo.lock` of the repository: the version of the programs.
- No text on the screen, no option, no Swift code and no workflow changes.
