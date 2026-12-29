# See-through background on Windows

## Why

The option `:opacity` makes the default background of a terminal see-through, and the row `배경의 진하기` of the settings offers it as `100%`, `90%` and `80%`. The spec `window` says what is seen through it.

On Windows the option changes nothing. `hanji-app` gives each picture a ground with the opacity, and the window program of Windows draws that ground opaque, into a surface that Windows shows without what is behind it. A person who chooses `80%` sees the same window as before.

## What Changes

- **The window lets through what is behind it, as far as the ground of the picture does.** The list of the tabs, the notices, the selection, the letters and the cells with a background of a program keep the opacity that the picture gives them, as on macOS.
- **A new opacity is in force at once**, while the window is open.

## What it costs

- The window is drawn into a surface of the composition of Windows, also when the ground is opaque. Windows allows that choice only when a window is made. An opaque window loses the way straight to the screen that Windows has for a swap chain, so a key may be seen later. By how much was not measured.
- That surface does not wait for the screen. The window program has one more thread, which waits for a refresh before it tells the app that a picture was drawn, so that the app still sends at most one picture for a refresh.

## What stays out

- A blur of what is behind the window. macOS has none in hanji either.
- The title bar and the edges of the window, which Windows draws.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/windows/`: the surface of the window (`canvas.rs`), the answers after a refresh (`refreshes.rs`), the desk and the painter.
- `crates/hanji-window/Cargo.toml`: the crate `windows-composition`, which `windows-canvas` already brings, and the feature `dwm` of `winsafe`.
- `crates/hanji-window/tests/` and `crates/hanji-app/tests/`: tests of the ground, of the answers and of a window over another one. `hanji.exe` loads one more library of Windows, `coremessaging.dll`.
- No code of `hanji-app`, no code of the holder and no Swift code changes.
