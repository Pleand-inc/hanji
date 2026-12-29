# Design: Hangul on a newer Windows

## Context

`hanji.exe` keeps a text that it shares with the input method, through `CoreTextEditContext`. The input method writes into that text, and hanji sends what is finished to the tab. A terminal cannot hold a text the way an editor does, so hanji took each finished syllable out of the shared text at once, and told the input method so with `NotifyTextChanged`. At that moment the next syllable was in work.

## The fault

1. **The reason.** The spec `windows` promises that what the input method finished is sent at once, also while the next syllable is in work, and that a last letter moves to the next syllable. A person who types `한국` expects `한국`.
2. **The scenario that shows it.** WHEN the person types the keys of `한국` and a space, THEN the row of the prompt holds `한국`. It failed on a PC with Windows 11, build 26300, with `한ㄱㅜㄱ`. It held on Windows Server 2025, build 26100.
3. **The cause at its full width.** The newer Windows ends the composition in work when the program tells of a change of the text, also of a change before the composition. `text_services.rs` tells of one after each finished syllable. The spec named no build of Windows. The tests ran on Windows Server 2025 alone, and the design of the composition took what was measured there for what each Windows does.
4. **The kind.** An act at a moment between two others: the text changes after one syllable ended and before the next one did.
5. **The proposition.** The text that an input method shares is changed by the program only while nothing of it is in work.
6. **The other places.** The window program tells the input method of something at four places in the code, all in `text_services.rs`.

   | Place | What it gives |
   | --- | --- |
   | A change of the text after a finished syllable | Broken. It is the fault |
   | A change of the text at the end of a composition that hanji ends | Held. Nothing is in work any more |
   | The focus comes and goes | Held. The composition is to end there |
   | The place of the text in work | Held. On both builds the syllables stayed whole when only the place was told |

## What was measured

A window with such a context printed what the input method did, on both builds. The keys were those of `한국`, the Hanja key and `1`, then a space.

| What the program does with the finished `한` | Build 26100 | Build 26300 |
| --- | --- | --- |
| It keeps it and tells nothing | `寒國` | `寒國` |
| It takes it out while the first letter of the next syllable is in work | `한國` | `한ㅜㄱ`, no list |
| It takes it out when the composition ends | `한ㄱㅜㄱ`, no list | `한ㅜ`, no list |
| It takes it out when the next composition starts | `한ㄱ국`, no list | `한ㅜ`, no list |

On build 26300 the Hanja key first ends the composition, then selects the whole word, and starts a composition over it. A program that took the word out at that end gave no list.

## Decisions

### A finished word stays in the shared text until the person does something else

hanji sends each finished syllable at once and remembers what it sent. It takes the word out of the shared text when a key, a letter that did not come from the input method or a press of a button is told, and when the composition ends because the window or the tab changed. While a syllable is in work it takes nothing out.

Reason: it is the only one of the measured ways that gives `한국` and the list of the Hanja key on both builds.

Rejected:

- To take the word out when nothing is in work. The first version of this fix did so. On build 26300 five of the tests of the Hanja key failed, because the Hanja key itself makes such a moment.
- To take the word out after some time without a key. The time would be a guess, and a person who thinks before the Hanja key would get no list.
- To hold a word back until it ended. The program in the tab would get nothing while a person writes, and a program that searches while it is typed into would stand still.

### The word that was sent is taken back with Backspace

When the text that was sent is no longer what the shared text begins with, hanji tells one Backspace for each character that went, and then the new text. A character that takes two units of UTF-16 is one character here.

Reason: the choice of the Hanja key replaces the whole word on Windows. A shell, an agent and an editor in a tab all take the last character back on Backspace, and a person would do the same by hand.

Rejected: to give the list the last syllable alone, as until now. On build 26300 nothing gave it: the input method selects the word, and a word that was taken out leaves nothing to select.

### What ends a word is a property of what is told

`Said::ends_a_word` answers it: a text, a press or a repeat of a key, and a press of a button. A release, a motion and the key of a modifier do not end a word.

Reason: the desk tells the app in one place what a hand did, and asks there.

### A press of a button ends the composition

The desk ends the composition before it tells the press. The spec `window` promises it: after a click in the terminal the program has the text that was in work, and the next letter begins a new composition.

Reason: on Windows Server 2025 the test of the end of a word waited for `한` after a press in the terminal, and the syllable was still in work. A text box of Windows ends it because the box moves the cursor. hanji moves none, so nothing told the input method.

### The app ends a word whose terminal is gone

The app keeps for whom the last text of the input method was, until a key is pressed. When that terminal no longer has the keys, it orders the end of the composition as it does for a syllable in work, and the window forgets the word.

Reason: another device can close the shown tab while the person does nothing. The window does not know which terminal has the keys. Without the order a choice of the Hanja key would send Backspace to the program of the next tab for a syllable that this program never got.

Rejected: a new order of the app for a word alone. The window does the same thing for both, and on macOS the order finds nothing in work and does nothing.

## The questions of the design levels

This unit touches the level code.

| Question | Answer | Where it is checked |
| --- | --- | --- |
| Is the responsibility clear? | `kept_text.rs` decides without Windows what is told, what is taken back and what may be forgotten. `text_services.rs` tells Windows. The desk says when a word ended | `windows`: "The second of two syllables", "A syllable before the end of a word" |
| Are external values kept apart? | The text comes from the input method in units of UTF-16 and may hold half a character. A half is counted as one character | The tests of `kept_text.rs` |
| Does success also hold on the combined path? | The tests with the three programs type with the input method of Windows and read the prompt | `windows`: "A word on two builds of Windows" |

## Risks

- A program that does something else on Backspace than to take the last character back does that when the person asks for the Hanja of a word of two or more syllables.
- A program in the tab that changed its line by itself between the syllables, such as one that completes words, loses other characters than those of the word.

## What ran on which Windows

The tests of the input method run on each change on Windows Server 2025. The computer with Windows 11 that GitHub lends brings no window to the front, so no key reaches one there. On Windows 11 the tests run by hand, on a PC.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Why the list of the Hanja key was not seen below the field for a name once, on Windows Server 2025. The same build passed that test 11 times after it | The test now waits for the field before the first letter, so a field that did not open is told apart from a list at another place |
| The input methods of Japanese and Chinese | Keys with such an input method |

## Scenario review

2 requirements with 14 scenarios were searched. The run returned 17 clauses, of which 5 were shown in part and none was without a scenario, and 2 behaviors that every scenario passed.

Ended: 2026-12-29T05:10:30Z

Cut:

- Reworded: "The second of two syllables" said that the choice replaces `국` alone. The choice replaces the word now, and the scenario names the Backspace that the program gets
- Reworded: "Escape in the list", "An arrow in the list", "Enter in the list below a field" and "Another tab while the list is open" named a sent `한` beside the list for `국`. They name the word `한국`, which the list is for now
- Written: "A word on two builds of Windows", because no scenario named a build
- Written: "A syllable before the end of a word", because the sentence on what ends a word had none
- Nothing was split, and nothing was taken out

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The text in work is told each time it changes, for the letters after each Backspace | | The letters in work in "Backspace in a syllable" |
| The next syllable stays whole on each build of Windows | | The sentence names no build any more. "A word on two builds of Windows" names the two that were tried |
| Backspace once for each character that was sent, for two characters | | "A list for a part of three syllables" |
| A key other than those of the input method ends the word, for a key that is no letter | | The End key in "A syllable before the end of a word" |
| The list closes when the person turns to something else, for another window | | "Another window while the list is open". The sentence names the two ways |
| Windows takes the last two of three syllables, and hanji takes all three away | "What the person chooses takes the place of the syllables that Windows took, and of no other" | "A list for a part of three syllables" |
| Another device closes the tab of a word, and the program of the next tab gets a Backspace | "another terminal or field that gets the keys end the word" | "Another device closes the tab of a word" |

Asked:

- none

Dropped:

- none

Not searched: "A list for a part of three syllables", "Another device closes the tab of a word", "Another window while the list is open", and the words that were added to the two sentences and to the scenarios named above

## Domains read

`windows-app-windows` of Home. It holds the measurements of build 26100, and is corrected with those of build 26300.
