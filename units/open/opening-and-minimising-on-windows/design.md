# Design: opening and minimising on Windows

## Context

`hanji-app` decides what a click on a link does (`addresses.rs`), and orders the window program with four messages: to open an address, with a number that the answer carries, to show a file, to open a file as plain text, and to minimise the window. The window program of macOS follows them with `NSWorkspace` and `NSWindow`, and answers the first with whether the address was opened.

The window program of Windows (`crates/hanji-window`) reads the four and does nothing. `hanji-app` reads the path of a `file` address as it is written, so `file:///C:/work/notes.md` is looked for at `/C:/work/notes.md`, which no computer with Windows has.

Nothing of this unit ran on Windows before it was written. The calls below pass the type check for Windows without `unsafe`, and the tests on the computers of GitHub are the first run.

## Decisions

### Windows opens an address, with `ShellExecuteEx` of `winsafe`

The window program gives the address to `ShellExecuteEx` of `winsafe` 0.0.29, which hanji already depends on with the feature `shell`. The call has the flags `NOASYNC`, because the thread that makes it runs no message loop, and `FLAG_NO_UI`, so that Windows shows no message of its own for an address that it does not take. What the call returns is the answer to the app.

Windows takes an address of a kind that no program takes: in the first run of the tests on Windows, the call answered that such an address was taken. What Windows then shows the person, such as a window that asks for a program, was not looked at, and no requirement promises it. An address that Windows does not take is one whose program cannot start.

Reason: it is the call with which a program of Windows opens an address in the program of the person, and it is a safe function of a crate that the window program has.

Rejected: `HWND::ShellExecute` of the same crate. By a reading of its source, it drops the strings of the parameters and of the folder before the call, so it is sound only without them, and it gives no flag.

### The window program opens what it is ordered, and `hanji-app` owns which kinds are opened

The window program does not look at the kind of an address. `hanji-app` orders an address to be opened only when its kind is `http`, `https` or `mailto`, as the spec `window` says, and the window program of macOS opens what it is ordered in the same way.

Reason: the rule has one owner. A second copy in the window program would have to change with the first.

### A file is shown by the launcher of Windows, and selected through the view of its window

The window program has `Launcher::LaunchFolderPathAsync` of the crate `windows` show the folder that holds the file, which takes the feature `System` of that crate. It then looks, ten times a second and for five seconds, for the window of the Explorer that shows that folder, through the object `Shell.Application` and the calls of `IDispatch` that `winsafe` has as safe functions. At each look that finds the window, it has Windows put that window in front, by the handle that the Explorer names for it, a 64-bit number on a 64-bit Windows, and asks the view of the window to select the item alone. It stops when the view holds that item as its one selected item. The path is made absolute first, so that it is written as the Explorer writes it.

Reason: a trial on a computer of GitHub with Windows 10.0.26100 showed what each way does. A window that is open on the folder is used again. A view that is asked to select while its window still loads takes the call and selects nothing, and one that is asked after that keeps the selection. So the window program asks until the view holds the item. In the trial, which a program without a window ran, the window that the launcher showed came in front. In the first run of the tests with the window program it was selected in and stayed behind the window of hanji. Windows lets the program in front give the front to another window, so the window program does that itself.

Rejected: `explorer.exe /select,<path>`, with and without quotes: in that trial it opened the folder and selected nothing, and the first file of the folder had the focus. `Launcher::LaunchFolderPathWithOptionsAsync` with the item in `ItemsToSelect`: in a window that it opened it selected nothing in three of three cases, and in a window that was open it selected the item. `SHOpenFolderAndSelectItems`, which no crate of hanji has as a safe function.

### Plain text is the program of `.txt`, by the class of `ShellExecuteEx`

The window program opens the file with `ShellExecuteEx` and the class `.txt`, which makes Windows take the program that the person set for files with that ending, whatever the ending of the file is.

Reason: it is what the window program of macOS does with the app for plain text, and the file of the configuration ends in `.scm`, which most computers have no program for.

Rejected: starting `notepad.exe`. A person who set another editor for `.txt` would not get it.

### The three orders to open run on a thread of their own

An opener takes the orders to open an address, to show a file and to open a file as plain text over a channel and follows them on its own thread, as the notifier does for the notifications. It writes the answer for an address into the line to the app. The thread starts COM for itself, since a program that Windows starts for an address may be reached through COM.

Reason: `ShellExecuteEx` and the start of a program can take as long as the other program takes to answer. The desk follows its orders in the handler of the messages of the window, and a wait there holds up the pictures.

No requirement promises that the window goes on while Windows opens. A test cannot make Windows slow at will, so a scenario for it would pass also without the thread.

### The desk minimises the window

The desk follows the order with `ShowWindowAsync` and `SW::MINIMIZE`. It already tells the app that a minimised window is not visible, and the order to show the window already restores it.

### On Windows `hanji-app` makes the path of a file address absolute

After the bytes of the path are read, `hanji-app` on Windows leaves out the `/` before the letter of a drive and makes the path absolute with `std::path::absolute`, which asks Windows for the full path: `\` between the parts, the drive of the folder of the app for a path without a drive, and that folder for a path that does not begin with `/`. That path is looked for and ordered. On macOS the path stays as it was read.

Reason: the folder that the Explorer shows is compared with a path that is absolute and written with `\`. `hanji-app` owns what a `file` address means, so the path is made there and not in the window program.

Rejected: taking a drive in the place of the host, as in `file://C:/work/notes.md`. `addresses.rs` reads what stands between `//` and the next `/` as the host on each system, and such an address stays refused as a file of another computer.

### A path that Windows writes with `\\` at its start is of another computer

After the path was made absolute, `hanji-app` on Windows refuses one that begins with `\\`, before it looks for the file. Windows writes a share of another computer so, and a device, such as `\\.\NUL` for `C:\work\NUL`.

Reason: to look for a file on a share is to call the other computer, which a click on a link in the text of a program must not do, and the spec `window` refuses a file of another computer. A device is no file to show. It gets the same notice, because hanji has no notice for it and the case is rare.

### The tests use a kind of address, an ending and files of their own

The test of an opened address writes a kind of address under `HKCU\Software\Classes`, with a command of Windows PowerShell that writes the address that it gets into a file, and deletes the key at its end. The test of an address that Windows does not take writes a kind whose command names a file that is not there, and looks at which window is in front. The tests of a shown file ask the windows of the Explorer, through the object `Shell.Application` in Windows PowerShell, for their folder and for what is selected, and close the window that they opened. The test of plain text writes an ending of its own with a program under the same key, waits for the windows whose titles name its two files, and closes them. Each test names its folder, its files, its kind of address and its ending with the number of its process, so that two runs do not meet.

Reason: a real address of the web would start a browser on the computer of the test, and what is selected in a window of the Explorer is not read from its picture.

## The questions of the design levels

This unit touches the levels code and architecture. It draws nothing in the window and adds no text that a person reads.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The opener makes the calls of Windows that open. The desk hands the orders on and minimises. `addresses.rs` makes the path | `windows`: "A kind of address that has a program", "The order", "A file on a drive" |
| Code | Are external values kept apart? | An address and a path come from a program in a tab. The address is given to Windows as one text and to no shell. The path is given to Windows and to the Explorer as a value of a call, and is part of no command line | `windows`: "A path with a space and a comma" |
| Code | Does success also hold on the combined path? | The tests of the program start the real window program with the app of a test. One test presses the key with the three programs | `windows`: "The key of the person" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns which address is opened or shown and at which path. The window program owns how Windows is asked. Windows owns which program opens | `windows`: "A kind of address that has a program", "An ending without a program and an ending with one" |
| Architecture | What is compatible? | The orders and the answer are those of the window program of macOS, byte for byte. No message is new | `windows`: "A kind of address that has a program" |
| Architecture | How far does a failure reach? | An address that Windows does not take is told to the app as not opened. A file that the Explorer or the program for `.txt` does not open changes nothing else: the opener drops the failure, as the window program of macOS does | `windows`: "A kind of address whose program is not there" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The opener gives Windows what was ordered | `windows`: "A file that would run" |

## Risks

- The opener looks at the windows of the Explorer for at most five seconds for each file that it shows. An order to open that comes in that time waits for it. A window that takes longer to load keeps the folder and has no item selected.
- When two windows of the Explorer show the folder, the item is selected in the first that the Explorer names, and that one is put in front, which may be another than the one that Windows used for the launcher.
- A person who clicks an address of a kind without a program, such as `mailto` on a computer without a program for mail, gets what Windows does with it, and `hanji-app` is told that the address was opened.
- That the window of the Explorer comes in front of the window of hanji rests on the right of the program in front to give the front away. When the person went to another program before the Explorer showed the folder, that program stays in front. A window of the Explorer that is minimised is not brought back. The test "hanji is in front" shows the first on the computer of GitHub.
- That Windows writes `C:\work\NUL` as `\\.\NUL` was not run. The test of a device shows it.
- A program that the person set for `http` and that starts slowly holds up the next order to open, and nothing else.

## Not verified

| What is not known | What shows it |
| --- | --- |
| That a click with Control and Shift on an address of the web opens the browser of the person | A look on a PC with Windows 11. No test opens a real address of the web |
| That the button `열기` of the row `설정 파일` opens the file in the editor of the person | The same look |
| That the browser and the editor come in front of the window of hanji | The same look |
| That the window goes on drawing while Windows opens an address slowly | Not shown by a test, as the decision on the thread says |

## Domains read

None. A search of `domains/` of Home for `ShellExecute`, `explorer.exe` and `/select` named no file of a domain of Windows.

## Scenario review

One run searched 6 requirements with 13 scenarios. It returned 21 clauses, 7 of them not shown, 2 in whole and 5 in part, and 6 behaviors.

A second run searched the requirement "An address that the app orders to open is given to Windows" alone, after its scenario of a kind without a program was replaced by "A kind of address whose program is not there". It returned 4 clauses, none of them not shown, and 1 behavior.

Ended: 2026-12-28T18:32:29Z

Ended: 2026-12-28T20:01:17Z

Cut:

- Split: "An address that the app orders to open is given to Windows" stated two behaviors, that the address is given to Windows with its answer, and that the window program does not wait for Windows. The second became "The window program of Windows goes on while an address or a file opens".
- Reworded: the scenario "A picture after an address" of that second requirement named one of the three orders that its sentence lists and treats alike. It became "A picture after the orders to open" and named the three.

Taken out after the search:

- The requirement "The window program of Windows goes on while an address or a file opens", with its scenario. The run returned both of its clauses as not shown: a program that opens on the thread of the window passes the scenario too. No test can make Windows slow at will, so the thread stays a decision of this design and is promised by no requirement.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "gives the address to Windows", in part: no scenario named the address that the program got | | "A kind of address that has a program" names an address with `%20` and `&`, and the file holds it letter for letter |
| Windows puts up a window of its own that asks for a program | The proposal: "the person sees nothing". The requirement now says that the window program asks Windows to show no window of its own | "A kind of address whose program is not there": the window of hanji is still in front. The scenario of a kind without a program stood here until the first run on Windows, in which Windows took such an address |
| "The file is not opened and does not run", in part: nothing showed "is not opened" | | The sentence now says that the window program does not have Windows open the file, so a file that Windows would run does not run, which "A file that would run" shows |
| The window of the Explorer opens behind the window of hanji | The proposal: a person who clicks "sees the underline and then nothing". The requirement now says that the window comes in front of the window of hanji | "hanji is in front" |
| "whatever the ending of the file", in part: an ending with a program of its own was not named | | "An ending without a program and an ending with one" |
| The app is not told that the window is visible when it comes back | The proposal: "The order to show the window brings it back". The requirement now says that the app is told | "The window comes back" |
| "of this computer", in part: no address with the host `localhost` | | "A file on a drive" names `file://localhost/C:/work/a%20b/notes.md` |
| A path with two `/` at its start is read as a share of another computer, and the file is looked for there | The spec `window`: a file of another computer is refused. The requirement now refuses a path that Windows writes with `\\` at its start, before it is looked for | "A share of another computer and a device" |
| The bytes of a `%` are read in another encoding than UTF-8 | `addresses.rs` reads them as UTF-8 on each system. The requirement now says so | "A name in Korean" |

Asked:

- none

Dropped:

- A window of the Explorer that is open on the folder is used, and no other one opens: the requirement says that the Explorer shows the folder in a window, which allows both. The trial after the review showed that an open window is used again.
- Nothing comes up when Windows cannot open the file as plain text: the proposal leaves a notice for it out, under What stays out.
- From the second run: the window of hanji draws nothing and takes no key while Windows answers on an address. The decision "The three orders to open run on a thread of their own" of this design answers it, and the proposal now says, under What it costs, that the thread is there so that the window goes on and that no requirement promises it.

Not searched: the scenarios "hanji is in front", "The window comes back", "A name in Korean" and "A share of another computer and a device", the scenario "An ending without a program and an ending with one" in the place of "A file that ends in .scm", and the sentences that the table names.
