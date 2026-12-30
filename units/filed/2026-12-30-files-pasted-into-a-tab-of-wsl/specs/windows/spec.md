# windows

## ADDED Requirements

### Requirement: The terminal of a program that Windows lacks has the default distribution

On Windows the terminal of a command that the holder starts in the default distribution of WSL, because Windows lacks its program, has the name of that distribution as its distribution.

#### Scenario: Two distributions

- **GIVEN** a user with two distributions, of which the second is the default one
- **WHEN** the command of a tab is `cat`, which the second distribution holds and no folder of the `PATH`
- **THEN** a viewer is told the name of the second as the distribution of the terminal

#### Scenario: The default distribution changes

- **GIVEN** a user with two distributions, and a tab whose command Windows lacks and which runs in the default one
- **WHEN** the other one becomes the default distribution, and the program of the tab ends and is started again
- **THEN** the distribution of the terminal is the first one until the program ends, and the other one after the new start

### Requirement: The terminal of wsl.exe has the distribution that its words name

On Windows the terminal of a command whose program is a `wsl.exe` has a distribution, whether the command names the program with a folder and an ending or without them, and in whatever letter case. Its name is the word after `-d` or `--distribution`, and without either the name of the default distribution of the user. hanji reads the words of `wsl.exe` up to its command for the distribution, which begins after `--`, `-e` or `--exec`, or at the first word that is neither `~`, an option nor the value of one. The terminal has none when no distribution is named and the user has no default one, and when those words choose the distribution by another thing than its name: by an identifier as the first word, in curly brackets or without them, by `--distribution-id` or by `--system`.

#### Scenario: A named distribution

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl` with `-d` and `dev`, `wsl.exe` with `--distribution` and `dev`, `C:\Windows\System32\WSL.EXE` with `-d` and `dev`, and `wsl` with `~`, `-u`, `person`, `--cd`, `/tmp`, `-d` and `dev`, each in turn
- **THEN** each time the distribution of the terminal is `dev`

#### Scenario: No distribution is named

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl.exe` without another word
- **THEN** the distribution of the terminal is `play`

#### Scenario: A word of the command for the distribution

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl` with `--`, `tool`, `-d` and `dev`, with `-e` or `--exec` in place of the `--`, with `tool`, `-d` and `dev` alone, and with `--`, `tool` and `--system`, each in turn
- **THEN** each time the distribution of the terminal is `play`

#### Scenario: A user without a default distribution

- **GIVEN** a user without a default distribution
- **WHEN** the command of a tab is `wsl.exe` without another word
- **THEN** the terminal has no distribution

#### Scenario: A distribution that is chosen by another thing than its name

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl` with `{0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a11}` and `tool`, with that identifier without its curly brackets and `tool`, with `--distribution-id` and that identifier, with `--system`, and with `-d`, `dev` and `--system`, each in turn
- **THEN** each time the terminal has no distribution

### Requirement: The terminal of a program of Windows has no distribution

On Windows a terminal whose program is another one of Windows than `wsl.exe` has no distribution, also while a program that it started runs in one. The shell of a drawer is such a program, whatever the agent terminal of its tab runs.

#### Scenario: A program that Windows holds

- **GIVEN** a user with a default distribution
- **WHEN** the command of a tab is `cmd.exe`, and in another case a `.cmd` file that starts `wsl.exe`
- **THEN** the terminal has no distribution

#### Scenario: The person enters a distribution from a shell of Windows

- **GIVEN** a user with a default distribution, and a tab that runs `cmd.exe`
- **WHEN** the person types `wsl` and Enter, and a command of the distribution prints a line
- **THEN** the terminal has no distribution

#### Scenario: The drawer of a tab in a distribution

- **GIVEN** a tab whose agent terminal has the distribution `dev`
- **WHEN** the person opens its drawer
- **THEN** the terminal of the drawer has no distribution

### Requirement: A file is pasted into a terminal with a distribution as a path of that distribution

Into a terminal with a distribution the app pastes a file as the path by which a program of that distribution opens it. A path on a drive is `/mnt/`, the letter of the drive in lower case and the rest of the path with `/` for each `\`. A path of the share of that distribution, `\\wsl.localhost\` or `\\wsl$\` with its name, is the path inside it, and the letter case of the share and of the name makes no difference. Each path stands in the single quotes of a POSIX shell, and files stand one after another with a space between them.

#### Scenario: Files on drives

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the files `C:\work\a file.txt`, `D:\it's\한글.txt` and `C:\work\b.txt`, as the Explorer copies them, and the person pastes
- **THEN** the program of the tab gets `'/mnt/c/work/a file.txt' '/mnt/d/it'\''s/한글.txt' '/mnt/c/work/b.txt'`

#### Scenario: Files of the distribution

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the files `\\wsl.localhost\dev\home\person\a.png`, `\\wsl$\dev\etc\hosts`, `\\WSL.LOCALHOST\Dev\home\person\B.png` and `\\WSL$\DEV\etc\fstab`, and the person pastes
- **THEN** the program of the tab gets `'/home/person/a.png' '/etc/hosts' '/home/person/B.png' '/etc/fstab'`

#### Scenario: The folder that holds the whole distribution

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the folder `\\wsl.localhost\dev\`, and the person pastes
- **THEN** the program of the tab gets `'/'`

#### Scenario: A program of the distribution opens the files

- **GIVEN** a user with a default distribution, a file on the drive `C:` with a space in its name, and a file of the distribution
- **WHEN** a shell in a tab that runs in the distribution gets `cat` and the two paths as they are pasted into its terminal
- **THEN** the screen holds the text of both files

### Requirement: A file that a distribution does not reach is pasted as Windows writes its path

Into a terminal with a distribution the app pastes a file that is neither on a drive nor in the share of that distribution as Windows writes its path, in the single quotes of a POSIX shell. hanji tells the person nothing of it.

#### Scenario: Files of other shares

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the files `\\server\share\it's.txt`, `\\wsl.localhost\play\etc\hosts` and `C:\work\b.txt`, and the person pastes
- **THEN** the program of the tab gets `'\\server\share\it'\''s.txt' '\\wsl.localhost\play\etc\hosts' '/mnt/c/work/b.txt'`, and the window shows no notice

### Requirement: A text is pasted into a terminal with a distribution as it is

A text of the clipboard reaches the program of a terminal with a distribution as the spec `window` says of a paste, also when it reads as a path of Windows.

#### Scenario: A text that reads as a path

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the text `C:\work\a.png` and no file, and the person pastes
- **THEN** the program of the tab gets `C:\work\a.png`

#### Scenario: Two lines that read as paths

- **GIVEN** a tab whose terminal has the distribution `dev`, and whose program asked for the marks of a paste
- **WHEN** the clipboard holds a text of the two lines `C:\work\a.png` and `C:\work\b.png` and no file, and the person pastes
- **THEN** the program of the tab gets the two lines with their letters unchanged between the marks

## MODIFIED Requirements

### Requirement: A file is pasted on Windows as Windows writes its path

On Windows a file is pasted as its path, and files one after another with a space between them, into a terminal for which the app was told no distribution and into each place that is no terminal, such as the field of a name and the bar that finds. A path that holds letters, digits and the signs `\`, `/`, `:`, `.`, `-` and `_` alone is pasted as it is, and every other path between double quotes.

#### Scenario: Two files

- **WHEN** the clipboard holds the files `C:\work\a file.txt` and `C:\work\b.txt`, as the Explorer copies them, the tab runs `cmd.exe`, and the person pastes
- **THEN** the row of the prompt holds `"C:\work\a file.txt" C:\work\b.txt`

#### Scenario: A sign that a shell reads

- **WHEN** the clipboard holds the files `C:\work\a&b.txt` and `C:\work\한글.txt`, and the person pastes
- **THEN** the row of the prompt holds `"C:\work\a&b.txt" C:\work\한글.txt`

#### Scenario: A field over a terminal with a distribution

- **GIVEN** a shown tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the file `C:\work\b.txt`, and the person pastes into the field of the name of the tab, then into the field of the bar that finds, and then into a field of the panel of the other computers
- **THEN** each of the three fields holds `C:\work\b.txt`

#### Scenario: Signs that stand without quotes

- **WHEN** the clipboard holds the files `C:\work-1\a_2.txt` and `C:/work/b.txt`, the tab runs `cmd.exe`, and the person pastes
- **THEN** the row of the prompt holds `C:\work-1\a_2.txt C:/work/b.txt`

#### Scenario: A holder that names no distribution

- **GIVEN** a holder that speaks the versions 2 to 5 of the protocol, with a tab whose program runs in a distribution
- **WHEN** the clipboard holds the file `C:\work\b.txt`, and the person pastes into the tab
- **THEN** the program of the tab gets `C:\work\b.txt`
