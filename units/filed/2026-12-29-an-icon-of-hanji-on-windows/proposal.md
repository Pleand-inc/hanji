# An icon of hanji on Windows

## Why

On macOS hanji has an icon, a sheet of light paper with a dark prompt sign on it. On Windows its programs have none. The button on the taskbar shows the picture that Windows gives a program without an icon, by a picture of the screen of a PC with Windows 11. A person who looks for hanji among their windows, or for `hanji.exe` in a folder, finds the same picture as for every other program without an icon.

## What Changes

- **`hanji.exe`, `hanji-app.exe` and `hanji-holder.exe` hold the icon of hanji**, in ten sizes from 16 to 256 pixels. Windows takes the picture for the file of a program from there.
- **The button of hanji on the taskbar shows the icon.** Windows takes it from `hanji.exe`, and the window does nothing for it.
- **One command makes the resource file of the icon from `bundle/icon.png`**, the picture of the icon of macOS. The file is kept in the repository, and a test makes it again and compares.

## What it costs

- The title bar of the window keeps the picture that Windows gives a window without an icon. The crate that opens the window has no function for its icon, and hanji can set none without `unsafe` code. The design says what would lift this limit.
- Each of the three programs grows by about 323 KB, of which the picture of 256 pixels is 270 KB, by a count from the form of the file.
- The picture is a square without transparent corners, and is shown so on Windows. On a light taskbar the edge of the sheet is hard to see, and the prompt sign carries the icon.
- The disc with the count of the tabs that call lies over the lower right part of the button on the taskbar, where the picture has its cursor line. How the two look together is a reading, and was not seen.
- A person who changes `bundle/icon.png` runs the command and commits the resource file with it. Without that the tests fail.

## What stays out

- macOS. Its icon, its picture and its build stay as they are.
- A new drawing, such as one with round corners or one with fewer details for 16 pixels.
- The picture beside the name of hanji in a notification of Windows. hanji writes its name for the notifications into the registry, and no picture with it.
- The icon of the installer for Windows, which the unit `release-with-an-installer-for-windows` makes. That unit leaves the icon of hanji out, and its entry in the start menu starts `hanji.exe` and names no picture of its own. Once both units are merged, the entry takes its picture from `hanji.exe`, which holds the icon of this unit. No file of the installer changes for that.
- The list of Alt with Tab. Which picture it shows for the window is not promised: no run showed it, and a look on a PC with Windows 11 follows the merge.
- A picture in another form. The command takes `bundle/icon.png` with 8 bits for each color and without a transparent dot, and refuses another one in place of converting it.
- The name, the version and the description that the Explorer shows among the properties of a program.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/hanji.res`: the resource file of the icon. New.
- `crates/hanji-window/examples/write_the_icon.rs`: the command that makes it. New.
- `crates/hanji-window/src/`: the writer of the pictures of an icon, which the disc of the count uses today, in a module of its own; and the icon of hanji in its sizes, with the form of the resource file.
- `crates/hanji-window/build.rs`, `crates/hanji-app/build.rs` and `crates/hanji-holder/build.rs`: they hand the file to the linker in a build for Windows, and do nothing in another one. New.
- `crates/hanji-window/Cargo.toml` and `Cargo.lock`: the crate `png`, which reads the picture in the command and in its test. No program links it.
- `crates/hanji-window/tests/` and `crates/hanji-app/tests/on_windows/`: the tests.
- No message between the programs, no answer of the window to Windows, no file of the configuration and no workflow changes.
