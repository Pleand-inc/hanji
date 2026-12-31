# Design

`width_of` of `crates/hanji-app/src/words.rs` reckons the width of a text from its letters. It took each letter of ASCII, a blank included, as 0.58 of the size of the text, and each other letter as 0.95. The widths below were measured at 13 points in the fonts that the two window programs use, the font of macOS and `Segoe UI` with `Malgun Gothic`. Each number is a part of the size of the text, and the widest letter of a kind sets the number of the kind.

| Letters | The widest on macOS | The widest on Windows | Before | Now |
| --- | --- | --- | --- | --- |
| Hangul | 0.865 | 1.000 | 0.95 | 0.9 on macOS, 1 on Windows |
| A blank, a stop, `i` `j` `l` `I` | 0.305 | 0.284 | 0.58 | 0.31 |
| `f` `r` `t`, a bracket, a slash, `-` `*` `"` | 0.472 | 0.417 | 0.58 | 0.48 |
| Each other letter of ASCII, a digit among them | 0.638 | 0.591 | 0.58 | 0.64 |
| A capital, `w`, `+` `<` `=` `>` `^` `~` | 0.769 | 0.754 | 0.58 | 0.77 |
| `m` `M` `W` `@` `%` `&` | 0.962 | 0.955 | 0.58 | 0.97 |

The kinds were tried with these widths on the 158 sentences in Korean that stand in the code of the app. None of them is reckoned narrower than it is drawn, on either system.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The words in the middle of the box | A width that is reckoned is never the drawn one. What is left over then stands on both sides, where it reads as room | The words at the left edge with better numbers: the leftover stays on one side |
| A number for each kind of letter, which its widest letter sets | A blank is half as wide as a letter, and Korean has a blank after each third or fourth syllable. A text that is never reckoned too narrow is never cut for it | Asking the window program for the width: one more order and answer between the two programs, and the first picture of a notice would wait for it. The mean of each kind: a path with many wide capitals would be cut |
| A number for Hangul on each system | The two fonts differ by 0.135, which is 40 points in a sentence of 23 syllables | The wider one on both: 40 points of leftover on macOS |
| Room for the words up to 8 points from the edge of the box, where the box itself reckons with 14 | The fonts are those of the system, and a later version of them can be wider. A line that needs up to 12 points more than was reckoned is still drawn whole | Cutting at 14 points |
| A line that is reckoned at more than 480 points goes on in a further line, also when it is drawn narrower | The place where a line breaks and the width of the box come from one number | A second number for the breaks |

The same function breaks the lines of the panel of the computers and gives its buttons their width. A title in Korean on Windows is no longer reckoned narrower than it is drawn, and on macOS a note goes on below only where it needs to.

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Tokens | Is each distance one that the product has? | 14 points beside the words and 8 at least, both as before in the box and around it | `window`: "A short sentence beside the list" |
| Screen | Does the space carry the meaning? | The room on both sides is equal, so that the words read as the whole of the box | `window`: "A long sentence in a wide window" |

## Scenario review

1 requirement with 7 scenarios was searched. The run returned 13 clauses, 1 of them shown in part, and 2 behaviors. Outside the two parts it named a sentence of the proposal that the requirement did not allow.

Ended: 2026-12-31T05:10:59Z

Cut:

- Nothing was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The room beside the widest line of a box with several lines | | "A long sentence in a wide window" |
| A long sentence in one line with 54 points on each side | "The box is nearer to the width that the words need", of the proposal | "A long sentence in one line" |
| A path with many wide capitals is cut although it stands alone in a line of less than 480 points, which the proposal allowed and the requirement did not | "gives no letter of ASCII and no syllable of Hangul less than it is drawn with" | "A word of the widest letters". The proposal names no such limit any more |

Asked:

- none

Dropped:

- Words that are drawn with 450 points and reckoned at more than 480 stand in two lines: the sentence that the width is reckoned allows it, and the proposal gives it as a limit.

Not searched: the scenarios "A long sentence in one line" and "A word of the widest letters", the sentence on the reckoned width, and the line that was added to "A long sentence in a wide window".
