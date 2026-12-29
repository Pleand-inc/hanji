# Design: an icon of hanji on Windows

## Context

`bundle/icon.png` is a picture of 1,024 by 1,024 pixels without a transparent one. `bundle/icon.ts` scales it with the tools of macOS and makes the icon of the bundle at each build.

On Windows no program of hanji has a resource. The crate `windows-window` 0.101.0 opens the window. By a reading of its `window.rs` it registers the class of the window without an icon, and has no function that sets one.

`crates/hanji-window/src/disc.rs` draws the disc of the count on the taskbar and writes it as an icon file with two pictures. The window program writes that file into the folder for temporary files and has Windows load it.

## What a trial showed

A trial on a computer of GitHub with Windows Server 2025, whose display has the scale 100 percent, ran before this design was written. Its programs held an icon as a resource, in seven sizes and in plain magenta, which no part of Windows draws by itself. It read the dots of the screen and of the icons that Windows gave.

| What the trial did | What it showed |
| --- | --- |
| A build script gave the linker a resource file that begins with the entry of the first picture | The linker refused it: `fatal error LNK1136: invalid or corrupt file` |
| The same file behind an empty entry of 32 bytes | The program was linked, without a compiler of resources |
| The shell was asked for the small and the large picture of the file of that program | Pictures of 16 and of 32 pixels, each dot magenta |
| The same for a program without the resource | The picture that Windows has for such a program, without a magenta dot |
| The program with the resource opened a window of `windows-window` that left each question for its icon to Windows | 576 magenta dots on the taskbar, a square of 24 by 24, and none in the title bar |
| The same with a window that answered the questions with a handle of the icon | The same: 576 on the taskbar, and none in the title bar |
| The program without the resource opened a window | No magenta dot on the taskbar and none in the title bar |

## What Windows takes the picture from

| Place | What it takes | Source |
| --- | --- | --- |
| The file of a program, as the shell gives it | The first icon in the resources of the file: the one whose name is first in the alphabet, and without a named one the one with the lowest number | [What resource ID should I give my application's main icon?](https://devblogs.microsoft.com/oldnewthing/20250423-00/?p=111106), and the trial for a file with one icon |
| The button on the taskbar, for a window without an icon | The icon of the file of its program | The trial |
| The title bar | The small icon that the window or its class was given, and without one the picture that Windows has for a window without an icon. An answer to a question for the icon does not reach it | [WM_GETICON](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-geticon) and [Class Icons](https://learn.microsoft.com/en-us/windows/win32/winmsg/about-window-classes#class-icons), and the trial for a window without one |
| Alt with Tab | The large icon of the window. What it shows for a window without one was not seen | [WM_GETICON](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-geticon) |

So one icon in the file of each program serves the shell and the taskbar, and the window needs no code for it.

## The sizes

| Where | 100 % | 125 % | 150 % | 200 % |
| --- | --- | --- | --- | --- |
| Title bar, menus | 16 | 20 | 24 | 32 |
| Taskbar, results of a search, list of all apps | 24 | 30 | 36 | 48 |
| Pinned in the start menu | 32 | 40 | 48 | 64 |

The table is of [Construct your Windows app's icon](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction#icon-scaling). The page says that Windows looks for a picture of the exact size, and else takes the next larger one and scales it down. It names 16, 24, 32, 48 and 256 as the least that a program has. The largest view of the Explorer takes 256 pixels at each scale ([Icon Sizes](https://learn.microsoft.com/en-us/windows/win32/menurc/about-icons#icon-sizes)).

The file holds the nine sizes of the table and 256. The sizes of the first row stay although the title bar does not show the icon: in the trial the shell gave the small picture of a file with 16 pixels.

## Decisions

### The icon is linked into each program as a resource file that the repository holds

`crates/hanji-window/hanji.res` is a file in the form that the linker of Windows takes for resources. It begins with an empty entry, and then holds the ten pictures and one icon with the number 1 that names them. The build script of each of the three crates hands its path to the linker with `cargo::rustc-link-arg-bin`, for its program of hanji alone and only when the target is Windows with the linker of Microsoft. For another target the script prints nothing for the linker.

Reason: the linker takes such a file as it is and turns it into an object with a tool that stands beside it ([.res files as linker input](https://learn.microsoft.com/en-us/cpp/build/reference/dot-res-files-as-linker-input)), and the trial linked one so. The build needs no compiler of resources, no more crate and no `unsafe`, and the workflow stays as it is.

What it accepts: hanji writes the form of a resource file itself. The form is short: a head of 32 bytes for each entry ([RESOURCEHEADER](https://learn.microsoft.com/en-us/windows/win32/menurc/resourceheader)), and a list of the pictures ([Resource File Formats](https://learn.microsoft.com/en-us/windows/win32/menurc/resource-file-formats)). These pages do not name the empty entry. Without it the linker ends with `LNK1136: invalid or corrupt file`, as the trial shows, so the command writes it and a test reads the first bytes of the file.

Rejected:

- `embed-resource` or `winresource` in the build scripts, with an icon file and a script of resources. The first compiles the resource at each build with `rc.exe` of the Windows SDK, which it looks for on the computer; the source of the second was not read. A check of the code for Windows on a Mac would need another compiler in its place. It brings crates into the build of three programs for a file that does not change.
- `win-resource-builder` 0.2.0, which writes such a file. Its page counts about 1,900 downloads in 90 days, and it would take the place of few lines.
- The icon at run time alone, from a file as the disc does it. The shell reads the file of the program and gives the picture of a program without an icon.

### The title bar keeps the picture that Windows gives a window without an icon

The window of hanji has no icon of its own. This is a limit that the unit accepts.

Reason: the title bar takes its icon from what the message `WM_SETICON` stored, or from the class of the window. `windows-window` sets neither. In `winsafe` 0.0.29 each function that sends a message of the caller's choice, `SendMessage`, `SendMessageTimeout`, `PostMessage` and `DefWindowProc` among them, is `unsafe`, and none changes a class. The code for Windows holds no `unsafe` (requirement "The code for Windows holds no unsafe").

What would lift the limit: a function for the icon in the crate that opens the window. The programs hold the icon already, so hanji would then hand it over.

Rejected:

- A changed copy of `windows-window` inside the repository. It would bring its `unsafe` code into the repository.
- A title bar without any icon. A click on the icon opens the menu of the window, which the requirement "The menu of the window holds the menus of the app on Windows" promises.
- Another crate that opens the window, such as the windows of `winsafe`, whose class takes an icon by a reading of its source. It would replace what every message of the window goes through.
- A crate that sets the icon of a window that it did not open. Four searches of the registry of crates by keyword showed none that says so in its description. The sources of the crates were not read.

### The window answers no question for its icon

The questions of Windows and of other programs for the icon of the window, the message `WM_GETICON`, go on to Windows as before.

Reason: an answer changed nothing that the trial saw. The taskbar shows the icon of the file of the program without one, and an answer did not reach the title bar.

What it accepts: a program that asks the window for its icon gets none from hanji.

### The writer of the pictures is one module, which the disc and the icon use

The part of `disc.rs` that writes a picture with its head, its rows from the lowest one and its mask moves into a module of its own. The disc writes its two pictures with it, and the icon of hanji its ten. The rows of the mask get as many bytes as the width needs, where the disc has a constant for up to 32 pixels. The lists of the pictures differ: an icon file names the place of a picture, and a resource file its number.

The disc keeps each byte. Its tests stay as they are and show it.

### Each picture is written without compression

Reason: the one writer serves all ten, and the bytes depend on no crate for compression, whose next version could give others and fail the test of the file.

What it accepts: the picture of 256 pixels takes 270,376 bytes. The guide of Windows says to compress that one, to keep the file small ([Icons](https://learn.microsoft.com/en-us/windows/win32/uxguide/vis-icons)). The whole file is 323,068 bytes, by a count from the form with each entry filled to a multiple of four bytes. The same count gives the size of the file of the trial.

### The command is an example of the crate of the window, and scales by itself

`cargo run -p hanji-window --example write_the_icon` reads `bundle/icon.png` with the crate `png`, scales it and writes `hanji.res`. The scaling is a mean over the area that a dot covers, in whole numbers, and is a function of the library without a file or a call of a system. `png` is among the crates for tests and examples alone, so no program links it.

Reason: the repository keeps no other file that a command makes and a test compares. `catalog/catalog.json` is the nearest one, which tests compare with the default configuration. The test of the icon runs the command in a folder of its own, with a copy of the picture, and compares what it wrote with the file of the repository, so it runs wherever the tests of the crate run and never writes the file of the repository.

Rejected:

- `bundle/icon.ts` with the tools of macOS. The command and its test would run on a Mac alone, another version of macOS may scale to other bytes, and the writer of the disc is Rust.
- The file made in the build script, and not kept. Each of the three programs would build the reader of the picture for a result that does not change.

### The picture is taken as it is

The sheet fills the square to its edges, and Windows cut no corners from the icon of the trial: the taskbar showed each of the 576 dots of a full square. The icon on Windows is a square with four corners.

Reason: the picture is the one of macOS, without a new drawing.

The command refuses a picture that is cut off, that holds a dot that is not opaque, or that does not hold 8 bits for each of red, green and blue, and converts none.

Reason: a transparent dot keeps a color under it that nobody saw, and the icon would show it. A picture in another form is one that a person saved by mistake, and an error at the command is found sooner than a wrong color in an icon of 16 pixels.

### The test of the taskbar finds the icon by the colour of its sheet

The test finds the taskbar by the class of its window, `Shell_TrayWnd`, and reads its dots from the screen before hanji opens and while its window is open. A dot has a colour of the sheet when its red, green and blue are each 200 or more and its red is 8 to 24 greater than its blue. The dots of the sheet that came with the window span the icon, and the test looks for the dark dots of the prompt sign between them.

Reason: the light greys of the taskbar have about as much red as blue, and the sheet has not. By a count over the pictures of the trial and over `bundle/icon.png` scaled down, the picture of 24 pixels has 511 such dots of its 576. The taskbar with the button of a window without an icon has 1 of 49,152. The sign alone tells nothing, because a console window on the computer of GitHub has a button with a dark prompt sign too.

Rejected: a comparison dot by dot with the picture of 24 pixels. The pictures of the trial had one colour, so it did not show whether Windows takes the picture of the exact size or scales another one.

## The disc over the icon

`SetOverlayIcon` puts its picture at the lower right corner of the button ([SetOverlayIcon](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-setoverlayicon)). At 100 % the disc has 16 pixels, and the icon on the taskbar of the trial had 24. The page does not say how far the disc reaches over the icon.

Reading: when the disc lies in the lower right corner of the icon at its full size, it covers the right two thirds of the lower two thirds. The upper left arm of the prompt sign and the light sheet around it stay, and the cursor line is hidden. By a count of the dark dots of `bundle/icon.png` the disc then covers 63 % of the sign. The red disc with its white digit stands against the light sheet and the dark sign, and the count is what a person is to see while a tab calls.

The disc is drawn by the same code as before, over any icon.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The scaling and the form of the file are functions without a file or a call of Windows. The command reads and writes the files, and the build scripts name the file to the linker | `windows`: "The picture in each size", "The start of the file" |
| Code | What is validated, and what happens on a value that fails? | The command refuses a missing picture and one of another size before it writes | `windows`: "A picture that cannot be used" |
| Code | Does success also hold on the combined path? | The programs of the build are read, Windows is asked for the icon of their files, and the taskbar is read while hanji runs | `windows`: "The icon in the programs of a build", "Windows is asked for the icon of a file", "The button of an open window" |
| Architecture | Who owns the picture? | `bundle/icon.png`. The resource file is made from it, and the test fails when the two do not fit | `windows`: "The file of the repository" |
| Architecture | How far does a failure reach? | A resource file that the linker refuses ends the build, so it leaves no program without the icon | The trial, and `windows`: "The icon in the programs of a build" |
| Screen | What does the person see? | On the taskbar and for the files, the sheet with the prompt sign where the picture of a program without an icon was. In the title bar, what was there before | `windows`: "Windows is asked for the icon of a file", "The button of an open window". No scenario promises the picture of the title bar |

## Which test shows what

| Scenario | Test | Where it runs |
| --- | --- | --- |
| "The picture in each size", "A dot over more than one color", "A column that two dots share", "A row that two dots share", "A value below a half and one above it" | `crates/hanji-window/tests/window/icon.rs`, which makes the bytes in memory from a drawn picture and reads them | The Mac and the Windows computer of GitHub |
| "The file of the repository", "The start of the file" | `crates/hanji-window/tests/window/command_of_the_icon.rs`, which starts the example in a folder of its own with a copy of `bundle/icon.png`. The first compares the file that it wrote with the one of the repository | The same two |
| "A picture that cannot be used" | The same test file, which starts the example once for each of the pictures, over a resource file that it then finds unchanged | The same two |
| "The icon in the programs of a build" | `crates/hanji-app/tests/on_windows/icons.rs`, which reads the resources from the three built files | Windows |
| "Windows is asked for the icon of a file" | The same test file, which asks the shell for the small and the large picture of each file and reads the dots | Windows |
| "The button of an open window", "The button after the disc with the count" | `crates/hanji-app/tests/on_windows/three_programs/icon.rs`, which reads the taskbar from the screen. For the disc a program in the tab that is not shown says that it waits for the person, and a click on that tab ends the call | Windows |
| "The title bar of an open window" | The same test file, which reads the dots where the title bar has its picture | Windows |
| "The window is asked for its icon" | The same test file, which sends the window `WM_GETICON` for both icons, and a question for the length of its title to show that the window answers | Windows |

The tests of Windows run in the workflow `windows`, on a computer of GitHub with Windows Server. A pull request that changes `bundle/icon.png` alone does not start it: the workflow `macos`, which each pull request starts, then finds that the resource file does not fit.

## Not verified

| What is not known | What shows it |
| --- | --- |
| What the list of Alt with Tab shows for the window | A look on a PC with Windows 11 |
| The icon at a scale other than 100 percent, and after a move to a display with another scale | The same look. The computer of GitHub has one display, at 100 percent |
| The taskbar, the start menu and the Explorer of Windows 11 with the icon, and the sheet on a dark and on a light taskbar | The same look |
| How the disc of the count lies over the icon | The same look, while a tab calls |
| Whether the Explorer shows the new icon at once after an update in the same folder, because it may keep the picture that it had for a file | The same look, with the version before this unit in that folder first |
| Whether Windows takes the picture of the exact size or scales another one, because the pictures of the trial had one colour | No test of this unit tells the two apart |
| That the linker takes the file with ten pictures. The one of the trial had seven, in the same form | The first build on Windows |

## What was read

- `domains/windows-app-windows` of Home: `README.md`, `beside-the-window.md` and `signing-and-installing.md`. They hold the overlay on the taskbar and the forms of an installation, and nothing on where Windows takes the icon of a program from.
- The pages that this design links, on 2026-12-29.
- The sources of `windows-window` 0.101.0, `winsafe` 0.0.29 and `embed-resource` 3.0.12, at the lines on icons, messages and the linker.

## Scenario review

One run searched the 4 requirements and 9 scenarios of the delta `windows`. It returned 14 clauses, 7 of them shown in part, and 4 behaviors.

Ended: 2026-12-29T11:56:56Z

Cut:

- Split: "One command makes the resource file of the icon from the picture of the icon of macOS" stated two behaviors, what the command makes and what it does with a picture that it cannot use. The second is the requirement "The command for the resource file of the icon refuses a picture that it cannot use".
- Written: the scenario "A column that two dots share", because no scenario showed the clause "each weighted by the part of it that is covered".
- Reworded: the scenario "The picture in each size" takes a picture with one red quarter in place of one with a red left half, because pictures that stand on their head passed it.
- Nothing was taken out by the cutting.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The ten sizes of the pictures in a program | | "The icon in the programs of a build" names the ten sides |
| "While the window of `hanji.exe` is open": a moment after the opening | | "The button after the disc with the count" |
| The window hands Windows the icon itself, and its title bar shows it | "the window sets no icon and answers no question of Windows for one, and its title bar shows the picture that Windows gives a window without an icon" | "The title bar of an open window", "The window is asked for its icon" |
| The weighted mean for dots that differ from top to bottom | | "A row that two dots share" |
| "rounded to the nearest value" with a fraction below a half | | "A value below a half and one above it" |
| "which a command of the repository makes": no scenario ran the command | | "The file of the repository" runs the command and reads its status |
| A picture that is no square | | "A picture that cannot be used" names one of 1,024 by 512 |
| A picture with transparent dots is taken, and the icon shows the colors under them | "holds a dot that is not opaque" among what the command refuses | "A picture that cannot be used" |
| A picture of 16 bits, in gray or cut off gives a file with wrong colors and the status 0 | "is cut off" and "does not hold 8 bits for each of red, green and blue of a dot" among what the command refuses, and "It converts no picture" | "A picture that cannot be used" |

Asked:

- none

Dropped:

- "in the form that the linker of Windows takes": the scenario "The icon in the programs of a build" links the file.
- The picture that the list of Alt with Tab shows: the proposal says under "What stays out" that it is not promised, and the table of what is not verified names the look that shows it.

Not searched: the scenarios "The button after the disc with the count", "The title bar of an open window", "The window is asked for its icon", "A row that two dots share" and "A value below a half and one above it", the sentences on what the window does not do and on the pictures that the command refuses, and the reworded scenarios that the table names.
