# Design

## The cause

`Input`, the view of the window program that gets the keys, was a text view of AppKit, an `NSTextView`. The input method wrote into it, and hanji read what stood there after each key and emptied it.

A small program with views of both kinds ran on a Mac of GitHub with macOS 26 and wrote down each call of the 2-Set Korean keyboard of Apple, in the run 53133782463.

| The view | What the keys of `탭` did |
| --- | --- |
| A text view that keeps its text | `insertText ㅌ`, then `insertText 태` in the place of `ㅌ`, then `insertText 탭` in the place of `태`. No text is marked |
| A text view that is emptied after each key | `ㅌ`, `ㅐ`, `ㅂ`, each inserted as a text of its own |
| A view of our own that says it holds no text | `setMarkedText ㅌ`, `태`, `탭`, and `insertText 탭` at the space |

The text view said that it held the letter before the cursor, and hanji had emptied it. So the input method began anew at each key.

The spec promised the syllable. The tests called `setMarkedText` themselves, and so took for given that the input method calls it. The design of the first unit had left the Korean of a person at the keyboard as not tried.

## The change

- `Input` is an `NSView` that conforms to `NSTextInputClient`. It holds the open composition and what was confirmed during one key, and nothing else.
- `KeyAnswer` learns which command a key ended with, and whether it is the one that deletes the character before the cursor.
- `Desk` hands the view its window, which the place of a letter on the screen needs.

Nothing of `hanji-app` changes: the messages for a confirmed text, for a composition and for a key are the same.

## Decisions

### Without a composition the view tells of an empty text with the cursor at its start

- Reason: dictation asks for the place where a text can go in, and does not start where there is none, as the changes of other terminals say ([WezTerm #8160](https://github.com/wezterm/wezterm/pull/8160), [cmux #1070](https://github.com/manaflow-ai/cmux/pull/1070), [kitty #10492](https://github.com/kovidgoyal/kitty/issues/10492)). The run 53303556803 typed the same Korean with this answer as the run 53302949363 with the answer that there is no such place, and both gave the same.
- Rejected: to tell of no place. It was the answer of the first trial.
- Not tried: dictation itself. A Mac of GitHub has nobody who speaks.

### A first letter that comes confirmed is handed to the input method once more

- On a Mac whose Korean input method did not run yet, its first key came as `insertText ㅌ` and the second as a composition, so that the first word was `ㅌㅐㅂ`. It did so in each of four jobs of the run 53145692630, each on a new Mac, and in no later word.
- With the key handed over once more, the second answer was `setMarkedText ㅌ` in each of nine jobs of the runs 53302949363 and 53303556803, and the word was `탭`. The key was handed over again once in each of those jobs, and at no other key of the Korean input method.
- The first answer is dropped. An input method that confirms the letter both times gives the program one letter.
- The same was put forward for winit ([#4744](https://github.com/rust-windowing/winit/pull/4744)), which was not merged when it was read on 2027-01-02.
- Rejected: to wait 20 milliseconds and to hold the keys back meanwhile ([winit #4693](https://github.com/rust-windowing/winit/pull/4693)). It needs a rule for each thing that can happen during the wait.
- Rejected: to do it only for the first key after the start or after a switch, as the design of the first unit had it. The letter alone, without a composition, says enough, and there is no state to keep.

### Backspace at the last letter of a composition

- The input method of Apple answers Backspace at `ㅇ` with `setMarkedText ㅇ`, `insertText ㅇ` and the command `deleteBackward:`. A view that holds its text deletes the letter that it got. hanji sent that text to the program in the same moment and would have to take it back from there.
- So the letter is dropped before it is sent, and the program gets neither the letter nor the Backspace.

### The place of a letter on the screen

- The window for Hanja and the list of an input method for Japanese or Chinese open where `firstRect` says. It is the cell of the cursor, moved to the right by the width of the letters before the asked one.
- Cost: a composition that does not fit before the edge of the terminal is drawn further to the left, and the place does not follow it. It did not before either.

## The other places

The sentence that the fault breaks: the window program tells an input method only of a text that it holds.

| Where it is told | Holds |
| --- | --- |
| The terminal, the drawer, the quick terminal, the name of a tab, the find bar, the command palette and the fields of `컴퓨터 선택` | With this unit. One view gets the keys of them all |
| The keyboards with three sets of Korean letters | By a reading: the same input method of Apple. Not run |
| An input method for Japanese, Chinese or Vietnamese | Not shown. The Macs of GitHub gave Korean letters to TextEdit too after one for Japanese or Vietnamese was chosen |
| Windows | Yes, before this unit. Its window program has another way, which this unit does not touch |

## The questions of the design levels

- Screens: no text, colour, size or place changes. The composition was drawn by the app before, and is drawn so now.
- Data, calls and services: none is touched.
