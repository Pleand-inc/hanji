# Hangul on a newer Windows

## Why

On a PC with Windows 11 (10.0.26300) a person who types the keys of `한국` in the window of hanji gets `한ㄱㅜㄱ`. Each syllable after the first one falls into its letters, and the Hanja key opens no list. A plain text box of Windows gives `한국` for the same keys. The tests of the Korean input method run on Windows Server 2025 (10.0.26100), where hanji gives `한국` too.

## What Changes

- **A word in Hangul comes out whole on both.** hanji keeps a finished syllable in the text that it shares with the input method until the person does something else than writing in Hangul. Until now it took the syllable out as soon as the next one was in work, and the newer Windows ends the next one with that.
- **The Hanja key opens the list for the word**, and the choice takes the place of the word: `한국` becomes `寒國`. Until now the list was for the last syllable alone, and `한국` became `한國`. The list is the one that each text box of Windows gives.
- **A program in the tab gets Backspace for each syllable that it already has when the person asks for the Hanja of the word**, and then the word that was chosen.
- **A press in the terminal sends the syllable in work**, as it does on macOS. Until now the syllable stayed in work on Windows, and a letter after the press joined it.

## What it costs

- A program that does something else on Backspace than to take the last character back, such as one that waits for a single key, does that when the person presses the Hanja key after more than one syllable.
- A person who wants the Hanja of the last syllable alone types a space or an arrow before that syllable.

## What stays out

- The input methods of other languages. None was tried.
- What the Hanja key does on macOS, where the list is for the syllable in work.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/kept_text.rs`: what is told as text, what is taken back, and what may be forgotten.
- `crates/hanji-window/src/said.rs`: which message ends a word.
- `crates/hanji-window/src/windows/text_services.rs`, `text_services/keeper.rs` and `desk.rs`: the moment at which the input method is told of a change.
- `crates/hanji-app/src/session/typing.rs`: the app also orders the end of a composition when only a finished word stands before the cursor, so that the word ends when its terminal is gone. `Hanji.app` gets that order too and does nothing, because no text of its input method is left then.
- `crates/hanji-window/tests/`, `crates/hanji-app/tests/joining/composing.rs` and `crates/hanji-app/tests/on_windows/three_programs/korean.rs`.
- No code of the holder and no Swift code changes.
