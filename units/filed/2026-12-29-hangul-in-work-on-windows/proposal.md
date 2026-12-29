# Hangul in work on Windows

## Why

On macOS a syllable that is not finished yet stands underlined at the cursor of the terminal. On Windows the input method shows it in a small window of its own, and hanji sees a syllable only when it is finished. The person looks at two places while typing Korean, and a field of hanji, such as the name of a tab, shows nothing of the syllable either.

## What Changes

- **The syllable in work stands at the cursor**, underlined, in the terminal and in the fields of hanji, as on macOS. Backspace takes its letters back one by one.
- **The list of the Hanja key opens below the syllable**, and the chosen character takes the place of that syllable.
- **A syllable in work goes to the tab where it was typed**, once, when the person turns to something else, such as another tab or window.

The same holds for every input method that Windows gives a program through its text services. The tests type with the Korean one of Microsoft.

## What it costs

- `hanji.exe` keeps the text in work in a thread of its own, because Windows asks for it at moments of its own.
- A syllable that was sent is out of reach of the Hanja key. On macOS the Hanja key does not reach it either, because the shell has it.

## What stays out

- An input method that needs a list of candidates for each word, such as those for Japanese and Chinese. They go the same way, and nobody tried them.
- The mark of the input method, Korean or English, at the cursor.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/kept_text.rs`: the text in work and what is told of it, without a call of Windows.
- `crates/hanji-window/src/windows/text_services.rs` and `text_services/keeper.rs`: the text services of Windows and the thread that keeps the text. The desk and the painter tell them the focus and the place.
- `crates/hanji-window/Cargo.toml`: the feature `UI_Text_Core` of the crate `windows`.
- `crates/hanji-window/tests/` and `crates/hanji-app/tests/`: tests of the kept text, and of the three programs with the Korean input method.
- No code of `hanji-app`, no code of the holder and no Swift code changes. The message that tells a composition is the one that the window program of macOS sends.
