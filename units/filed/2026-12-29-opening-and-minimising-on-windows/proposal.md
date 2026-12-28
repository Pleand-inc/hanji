# Opening and minimising on Windows

## Why

On macOS a click with Command on an address in a tab opens the address in the browser or the mail program of the person, a `file` address is shown in the Finder, the file of the configuration opens in the editor for plain text, and cmd+m minimises the window. The specs `window`, `settings` and `lisp` say when each of them happens.

On Windows none of the four happens. `hanji-app` sends the same orders to the window program of Windows as to that of macOS, and the window program of Windows reads them and does nothing. A person who clicks an address with Control and Shift sees the underline and then nothing, the button `열기` of the row `설정 파일` makes the file and shows nothing, and M with Control and Shift leaves the window where it is. A `file` address that names a drive, such as `file:///C:/work/notes.md`, is not found at all, because `hanji-app` reads its path as a path of macOS.

## What Changes

- **An address of the web or of mail opens in the program that the person set in Windows.** The window program gives the address to Windows and tells the app whether Windows took it, as the window program of macOS does.
- **A `file` address is shown in the Explorer.** A window of the Explorer opens on the folder of the file with the file selected, and the file does not run.
- **A `file` address on Windows names a path of Windows.** `file:///C:/work/a%20b/notes.md` is the file `C:\work\a b\notes.md`. A path of a share of another computer is not looked for and gets the notice for a file of another computer. The notices for a file that is gone, for a file of another computer and for another kind of address stay as they are.
- **The file of the configuration opens in the program that Windows has for `.txt`**, whatever the ending of the file.
- **The window is minimised on the order**, which the key M with Control and Shift gives. The order to show the window brings it back, as it does today.

## What it costs

- For each file that is shown, hanji asks Windows for the folder and then asks the window of the Explorer for the file, for at most five seconds. A window that is open on that folder is used again.
- The window program has one more thread, which waits for the orders to open, so that the window goes on drawing and taking keys while Windows opens. No requirement promises that, because no test makes Windows slow at will.
- The tests of the window program open a window of the Explorer and a window of the program for `.txt` on the computer where they run, and close them. They write one key under `HKCU\Software\Classes` for a kind of address of their own, and delete it.
- A `file` address that a program in a distribution of WSL writes, such as `file:///home/ada/notes.md`, names no file of Windows. The notice says that the file was not found.

## What stays out

- The menu bar, a menu of a command, the folder panel and the list of the emoji. They are later units, and the window program still passes their orders over.
- A file of a distribution of WSL that a `file` address names.
- An address that writes a drive in the place of the host, such as `file://C:/work/notes.md`. It stays refused as a file of another computer.
- A notice for an address that Windows did not take, and for a file that the Explorer or the program for `.txt` did not open. As on macOS, the person sees nothing then, and for an address `hanji-app` writes a line to its error output.
- What Windows does with an address of a kind that no program takes, such as asking the person for a program. Windows takes such an address, and `hanji-app` is told that it was opened.
- That the program which opens an address or the file of the configuration comes in front of the window of hanji. Windows and that program decide it.
- The words `macOS` and `Finder` in the names of the orders and in that line.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/said.rs`: the answer that an address was opened.
- `crates/hanji-window/src/windows/`: an opener on a thread of its own, the calls that select an item in the Explorer, and the order to minimise in the desk.
- `crates/hanji-app/src/addresses.rs`: the path of a `file` address on Windows.
- `crates/hanji-window/tests/` and `crates/hanji-app/tests/`: tests of the answer, of the program on Windows and of the path.
- No code of `hanji-holder` and no Swift code changes.
