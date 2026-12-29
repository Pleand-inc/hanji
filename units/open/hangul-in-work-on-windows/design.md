# Design: Hangul in work on Windows

## Context

`hanji-app` draws a composition from the message `Composition`, gives the window the place of the input in each picture (`Item::PlaceOfTheInput`), and orders `EndTheComposition` before it does what the person turned to. The window program of macOS sends that message and follows that order. The window program of Windows took a finished syllable from `WM_CHAR` alone, so the input method showed the syllable in work in a window of its own.

Two trials ran on a computer of GitHub with Windows Server 2025 and the Korean input method of Microsoft, before the code was written. A window with an edit context of the text services of Windows printed each happening.

| What the trial did | What it showed |
| --- | --- |
| The keys of `한`, then Backspace | The text of the context grows and shrinks letter by letter, and the window gets no `WM_CHAR` for it |
| Enter, a space or an arrow after `한` | The composition is completed first, and the key comes after it once |
| The program took the finished `하` out of the context while `나` was in work | The next key made `난` of the `나`, and Backspace went on through it |
| The Hanja key with `한` taken out and `국` in work | The choice replaced `국` with `國` |
| The Hanja key | The composition is completed, begins anew, and the syllable is selected, three happenings in a row |
| Escape in the list of the Hanja key | The list closes and the composition is completed. The window gets no message of the key |
| The Hanja key when the context held no text | Nothing |
| Another window in front and back | The context takes letters again only after the program told it that the focus entered |

## Decisions

### The text services of Windows, and not the messages of the input method

The window program makes a `CoreTextEditContext`, the way of Windows for a program that draws its own text.

Reason: each call of it in the crate `windows` is a safe function. The older way, the messages `WM_IME_*`, needs the functions `Imm*` to read the text in work and to place the list. No crate that was found gives them as safe functions, and hanji takes no `unsafe` code.

Rejected: to leave the syllable in the small window of the input method. The three systems are to have the same functions.

### A thread owns the text that Windows asks for

The input method edits a text that the program keeps, and Windows asks for that text, the selection and the place on the screen through handlers. A thread, the keeper, owns the text and answers over channels. The handlers send it changes and questions, and the desk takes what was typed from it.

Reason: a handler has to be free to run on any thread, and the code of hanji shares no value between two owners. With the thread the text has one owner.

`kept_text.rs` decides what is told, without a call of Windows, and so its tests run on each system.

### The desk takes what was typed before each happening

Each change wakes the window. Before the desk handles a happening, it takes what the input method typed since the last one, and tells `hanji-app` the finished text first and then the text in work.

Reason: a key that ends a syllable comes after the syllable, and `hanji-app` has to get them in that order.

### A finished text is sent at once and taken out of the kept text

When the input method finishes a syllable, the text goes to `hanji-app`, and the keeper forgets it and tells the input method so, also while the next syllable is in work.

Reason: the shell has the syllable then, and nothing can take it back. If the kept text still held it, the Hanja key would replace a syllable that was sent.

What it accepts: the Hanja key does nothing for a syllable that was sent. Escape in the list sends the syllable, because the input method finishes it there, while on macOS it stays in work. The person sees the same letters, and the next Backspace takes the whole syllable. A program has no call that takes a finished text back into a composition.

### The end of a composition comes from hanji

At `EndTheComposition` and when the window loses the keyboard, the desk takes the text in work as finished, and the keeper forgets it. The input method then has nothing in work. When the window gets the keyboard, the desk tells the context that the focus entered.

Reason: the same order as on macOS: the syllable goes first, and to the tab in which it was typed.

### The window draws the line under a syllable in a field

`hanji.exe` fills the lowest part of the field, one point high, from the start of the text in work to the cursor. The window program of macOS draws that line itself too.

Reason: the line that the text layout of Windows adds to a part of a text was not on the screen. A picture of the field with `한` in work held the syllable and the cursor, and no line in any of the 17 rows of the field. That the line fell below the field and was cut off there is a reading of the code; the picture does not tell it from a line that was never drawn.

### Without text services the window works as before

When Windows gives the window no edit context, the window program starts all the same. The input method then shows its small window, and a finished syllable comes with `WM_CHAR`.

Reason: a terminal without this function is worth more than none. No run showed this case.

## The questions of the design levels

This unit touches the levels code and architecture, and what a person sees of a syllable in work.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `kept_text.rs` decides what is finished and what is in work. `keeper.rs` owns it. `text_services.rs` speaks with Windows. The desk owns the order of what is told | The tests of `kept_text`, and each scenario |
| Code | What does a value from outside do that does not fit? | A place outside the kept text is cut to it | `a_part_outside_the_text_is_cut_to_the_text` |
| Code | Does success also hold on the combined path? | The tests of the three programs type with the Korean input method and read the row of the prompt and the screen | Each scenario |
| Architecture | Who owns the data? | The keeper owns the text in work. `hanji-app` owns where it is drawn and which tab it belongs to | "A press on another tab" |
| Architecture | What is compatible? | No message is new to `hanji-app`: the window of macOS sends `Composition` | |
| Screen | Can the person tell what is not sent yet? | The line under the syllable, as on macOS | "A syllable in work and the one before it" |

## Risks

- The Hanja key gives three happenings in a row. If the desk took the text between the first and the third, the syllable would be sent before the choice. The happenings come in one call of the thread of the window, by the trial, and a test chooses a character.
- The place on the screen is given in pixels. On a screen of another scale than 100% nobody looked at the list yet.

## Not verified

| What is not known | What shows it |
| --- | --- |
| The list of the Hanja key on a real screen, at another scale and on a second screen | A look on a PC with Windows 11 |
| Input methods for Japanese and Chinese, and the panel of emoji of Windows | A run with each of them |
| That the window works as before when Windows gives no edit context | No run refuses one |

## Scenario review

One run searched 3 requirements with 10 scenarios. It returned 12 clauses, 3 of them shown in part, and 4 behaviors.

A second run searched the requirement "The Hanja key replaces the syllable in work alone" alone, because the log of a trial changed what Escape leaves. It returned 6 clauses, 2 of them shown in part, and 2 behaviors.

Ended: 2026-12-29T02:17:16Z

Ended: 2026-12-29T02:47:35Z

Cut:

- "The Hanja key replaces the syllable in work alone": the scenario "Escape in the list" was written before the search, because the list can end without a choice and no scenario said what is left then.
- The same requirement: the scenario "Nothing in work" was written for the sentence "A syllable that was sent stays as it is".
- No requirement was split and no scenario was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Which letters are drawn while a syllable is in work | "tells `hanji-app` the text that an input method has in work each time it changes" | "The letters of a syllable in work" |
| The syllable in a field while it is in work | "or in the field that is open" | "A name in its field", by the line under the first syllable |
| Backspace takes a whole syllable in a field, or the character before it too | "Backspace takes its letters back one by one" of the proposal, which the requirement now holds | "Backspace in a field" |
| An arrow in the list of the Hanja key goes to the program too | "the program does not get the key that closed the window" of the spec `window`. The requirement now says it of each key that the list takes | "An arrow in the list" |
| The next letter begins a new syllable when the window is in front again | The sentence itself | "Another window in front": its next letter `ㅎ` would join `한` as `핞` |
| The syllable lands in the name when the key that renames the tab is pressed | "the app confirms the composition to the terminal in which it began before it does what the user asked" of the spec `window` | "The key that renames the tab" |
| A paste comes before the syllable | The same sentence, and "the program gets `한` and then the paste" of the same spec | "A paste" |
| The list stands below a syllable in a field | "the list of characters that the Hanja key opens stands below it" | "Enter in the list below a field" |
| The Enter that chooses a character closes the field too | "the composition is confirmed, and the older match is the current one" of the spec `finding`: a key that the input method takes does nothing in a field of hanji. The requirement now names hanji beside the program in the tab | "Enter in the list below a field" |
| The list stays over another tab that the person pressed | The list is for the syllable in work alone, and the press sends that syllable. The requirement now says that the list closes | "Another tab while the list is open" |

Asked:

- none

Dropped:

- The other keys that the list takes, such as the other arrows and the page keys: the sentence treats them alike, and "An arrow in the list" shows it.

Not searched: the sentences and the scenarios that this review wrote.

## Domains read

`windows-app-windows` of Home, its file on keys and Korean input: the two interfaces, the order of the messages of a composition, and the known defects of other terminals. The tests hold the four cases that the file names: the place of the syllable, Backspace through a whole syllable, a key right after a syllable, and Hangul after a switch of windows.
