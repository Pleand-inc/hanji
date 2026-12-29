## ADDED Requirements

### Requirement: An address that the app orders to open is given to Windows

On the order to open an address, the window program of Windows gives the address, as it was ordered, to Windows, which opens it with the program that the person set for that kind of address. It asks Windows to show no window of its own for an address that Windows does not take. The window program tells the app the number of the order, with whether Windows took the address.

#### Scenario: A kind of address that has a program

- **GIVEN** a kind of address that the user set a program for, which writes the address that it gets into a file
- **WHEN** the app of a test orders with the number 7 that the address `a%20b?c=1&d=2` of that kind is opened
- **THEN** the file holds that address, letter for letter, and the app is told that the address 7 was opened

#### Scenario: A kind of address whose program is not there

- **GIVEN** a kind of address that the user set a program for, and the file of that program is not there
- **WHEN** the app of a test orders with the number 8 that an address of that kind is opened
- **THEN** the app is told that the address 8 was not opened, and the window of hanji is still in front

### Requirement: A file that the app orders to show is selected in a window of the Explorer

On the order to show a file, the window program of Windows has the Explorer show the folder that holds the file in a window, with the file selected, and that window comes in front of the window of hanji. The window program does not have Windows open the file, so a file that Windows would run does not run. A folder is shown as a file is: selected in the folder that holds it.

#### Scenario: A file that would run

- **GIVEN** the folder `shown` with the file `run.cmd`, which writes a file when it runs
- **WHEN** the app of a test orders that `run.cmd` is shown
- **THEN** a window of the Explorer is open on `shown` with `run.cmd` selected, and the file that `run.cmd` writes is not there

#### Scenario: hanji is in front

- **GIVEN** a window of hanji in front
- **WHEN** the app of a test orders that a file is shown
- **THEN** the window of the Explorer on the folder of the file is in front

#### Scenario: A path with a space and a comma

- **GIVEN** the folder `shown, here` with the file `a b.txt`
- **WHEN** the app of a test orders that `a b.txt` is shown
- **THEN** a window of the Explorer is open on `shown, here` with `a b.txt` selected

#### Scenario: A folder

- **GIVEN** the folder `shown` with the folder `inside`
- **WHEN** the app of a test orders that `inside` is shown
- **THEN** a window of the Explorer is open on `shown` with `inside` selected

### Requirement: A file that the app orders to open as plain text opens in the program for .txt

On the order to open a file as plain text, the window program of Windows has Windows open the file with the program that the person set for files that end in `.txt`, whatever the ending of the file, also when another program is set for that ending.

#### Scenario: An ending without a program and an ending with one

- **GIVEN** a file whose name ends in `.scm`, an ending that no program of the computer is set for, and a file with an ending that the user set a program for, which writes a file when it runs
- **WHEN** the app of a test orders, for each of the two, that the file is opened as plain text
- **THEN** for each a window of the program for `.txt` comes up that names the file in its title, and the file that the program of the second ending writes is not there

### Requirement: The window of Windows is minimised on the order

On the order to minimise the window, the window program of Windows minimises the window and tells the app that the window is not visible. When the window comes back, it tells the app that the window is visible.

#### Scenario: The order

- **WHEN** the app of a test orders that the window is minimised
- **THEN** the window is minimised, and the app is told that the window is not visible

#### Scenario: The window comes back

- **GIVEN** a window that was minimised on the order
- **WHEN** the app of a test orders that the window is shown
- **THEN** the app is told that the window is visible

#### Scenario: The key of the person

- **WHEN** the window shows its one tab and the person presses M with Control and Shift
- **THEN** the window is minimised

### Requirement: A file address on Windows names a path of Windows

On Windows `hanji-app` reads the path of a `file` address of this computer as a path of Windows. A `%` with two digits of base 16 is the byte that they write, the bytes are read as UTF-8, and the `/` before the letter of a drive is left out. The path that is looked for, and that the window program is ordered to show, is absolute, with `\` between its parts. A path that begins with `/` and names no drive is on the drive of the folder in which the app was started, and a path that does not begin with `/` is in that folder. A path that names a share of another computer or a device, which is a path that Windows writes with `\\` at its start, is not looked for, and is refused with the notice that the spec `window` gives for a file of another computer. A file that is not at its path is refused with the notice that the spec `window` gives for a file that is gone.

#### Scenario: A file on a drive

- **GIVEN** the file `C:\work\a b\notes.md`
- **WHEN** the user opens the link `file:///C:/work/a%20b/notes.md` or the link `file://localhost/C:/work/a%20b/notes.md`
- **THEN** the app orders that `C:\work\a b\notes.md` is shown

#### Scenario: A name in Korean

- **GIVEN** the file `C:\work\메모.md`
- **WHEN** the user opens the link `file:///C:/work/%EB%A9%94%EB%AA%A8.md`
- **THEN** the app orders that `C:\work\메모.md` is shown

#### Scenario: A path without a drive

- **GIVEN** an app that was started in a folder of the drive `D:`, and the file `D:\work\notes.md`
- **WHEN** the user opens the link `file:///work/notes.md`
- **THEN** the app orders that `D:\work\notes.md` is shown

#### Scenario: A path that does not begin with a slash

- **GIVEN** an app that was started in the folder `D:\work`, which holds `notes.md`
- **WHEN** the user opens the link `file:notes.md`
- **THEN** the app orders that `D:\work\notes.md` is shown

#### Scenario: A share of another computer and a device

- **WHEN** the user opens the link `file:////server/share/notes.md`, the link `file:///%5C%5Cserver%5Cshare%5Cnotes.md` or the link `file:///C:/work/NUL`
- **THEN** nothing is shown
- **AND** a notice says `다른 컴퓨터의 파일이라 열 수 없어요`

#### Scenario: A file that is not there

- **WHEN** the user opens the link `file:///C:/work/gone.md` while `C:\work` holds no `gone.md`, or the link `file:///home/ada/notes.md` while the drive of the app holds no `\home\ada\notes.md`
- **THEN** nothing is shown
- **AND** a notice says `파일을 찾지 못했어요. 옮겼거나 지웠는지 확인해 주세요`
