# Draw outside the app

## Why

`hanji draw` writes an example of the window as a document. It is a command of the program of the app, which runs on macOS alone. A page on the web, or a tool on another system, that wants to show the window, or what a change of its files makes of it, has no way to draw it: the files are Scheme, and only the app reads them.

Reading the files and drawing an example needs nothing of macOS. It takes the texts of the files and gives the text of a document. The code for it stands in the crate of the app, beside the code that opens a window, watches a folder and speaks with the holder.

## What Changes

- **A build for WebAssembly.** `pnpm run web:build` writes a module, its JavaScript and its types. It has one function, `drawings`. It takes the names and the texts of the Scheme files of a configuration that is shipped, and gives each example of it, light and dark, or says which file does not hold and where. When several examples fail, it names the first, and what a file logs is left out.
- **The same drawing.** What the module gives for an example is what `hanji draw` writes for it.
- **It reaches nothing.** The module opens no file, asks no network and starts no program. The caller hands it over as bytes, in Node or in a browser. A function that does not end is stopped by the limits that hold in the app.
- **A crate of its own for the drawing.** The code that reads a configuration and draws it moves from `hanji-app` into `hanji-configuration`. The app and the new build both use it. No command, no message, no file and no look of the app changes.

Not in this change:

- The files of a user. The module takes the files that are shipped with the app, or a changed copy of them.
- A module that is published. A person who wants it builds it from the repository.
- The window itself in a browser. A drawing holds no terminal, and nothing in it is pressed.

## What speaks against it

- **A second workspace of Cargo.** The build for the web takes `wasm-bindgen` and the library that writes its JavaScript, with the crates that they need. They stand apart, in `web/`, so that the app takes none of them.
- **The toolchain needs one more target**, `wasm32-unknown-unknown`, which the Rust of Homebrew does not have. Who builds only the app needs nothing new: the folder `web/` alone asks for the target.
- **About 60 files move.** A branch that changes one of them has to be brought up to date with it.

## What was tried

In a copy of the repository the drawing code was built for the web without the modules that need the system. The module has 850,530 bytes and takes nothing from outside. It gave each of the 46 examples, light, as `hanji draw` gives it, in 1.7 to 19.4 milliseconds and with 2.4 MB of memory. The dark ones were not compared. That module handed its texts over by pointers, which the checks of the repository refuse. How long one built with `wasm-bindgen` takes was not measured.

## Capabilities

### New Capabilities

- `web-drawing`: the module for the web, what it takes, what it gives and what it does not reach.

### Modified Capabilities

None.

## Impact

- `crates/hanji-configuration`: new, with the code that moves out of `crates/hanji-app`.
- `crates/hanji-app`: takes that crate. Its commands `draw`, `check`, `names` and `format` stay.
- `web/`: new, with the crate of the module, that of the tool that writes its JavaScript, the script that builds both, and the tests with a program that they compare the module with.
- `package.json`: the scripts `web:build` and `web:test`.
