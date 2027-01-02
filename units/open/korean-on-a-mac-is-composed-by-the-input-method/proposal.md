# Korean on a Mac is composed by the input method

## Why

On a Mac, Korean typed into hanji falls apart into its letters: `탭` arrives as `ㅌㅐㅂ`, in a terminal, in the drawer, in the quick terminal and in each field for text. It showed in every word that was typed into the built app on a Mac of GitHub with macOS 26 and the 2-Set Korean keyboard of Apple. In TextEdit on the same Mac the same keys gave `탭`.

The main spec promises the syllable already. The tests of the window program call for a composition themselves, and so did not show that the input method never asks hanji for one.

## What Changes

- **A Korean word arrives as it is typed.** The syllable grows underlined at the cursor, Backspace takes its letters back one by one, and the program gets each syllable once, when it is finished. It holds in a terminal, in the drawer, in the quick terminal, in the name of a tab, in the find bar, in the command palette and in the fields of `컴퓨터 선택`.
- **Hanja can be chosen.** Option-Return on a syllable opens the list beside it, and the program gets the chosen character in the place of the syllable. Escape closes the list, and the program gets the syllable.
- **The first word after the start holds together too.** On a Mac where the Korean input method was not used yet, it hands the very first letter over as a finished one. hanji gives it that key a second time, and the word goes on from there.

## What stays

- Emoji from the list of macOS, dictation and the keys with Option go the way that they went.
- Korean on Windows, which takes another way.

## What stays out

- On a Mac whose Korean input method starts for the first time right after English was typed, macOS hands over English letters for the first words, in TextEdit as in hanji. hanji gets no sign of it and types them.

## Capabilities

### Modified Capabilities

- `window`: what the window program of macOS tells an input method, the first letter that an input method confirms, the last letter that Backspace takes back, and what the program gets when the list of Hanja is closed without a choice.

## Impact

- `swift/hanji/Sources/Input.swift`: the view that gets the keys answers the input method itself, in place of a text view of AppKit. `HeldText.swift` is the text that it holds, `KeyAnswer.swift` decides what the keys mean, and `Desk.swift` hands the view its window.
- `swift/hanji/Tests/`: tests of what the input method is told, of the first letter and of the last one.
- `code-checks`: raised to the release whose lint of Swift passes the two methods that macOS calls with the text of an input method.
- No code of `hanji-app`, no code of the holder and nothing of Windows changes.
