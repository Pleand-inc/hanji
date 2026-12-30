# The look of what the app draws by itself

## Why

Most of the window is drawn by the parts of the configuration. Four things are drawn by `hanji-app` without them: the panel of the computers, which `컴퓨터 선택` opens, a question, such as the one before several lines are pasted, a text in the place of a terminal, such as the one after a program ended, and a window without a holder. They do not look like the rest of the window:

- Their edges are lines in the full colour of the text. Beside the buttons of the agent list they look twice as heavy.
- The words of a button begin at its left, and the room at its right is wider. The words of every other button stand in its middle.
- In the panel each button stands on a line of its own. `내 기기 만들기`, with which a person begins, looks like `연결 설정 새로 하기`, which takes the place of a computer in its groups away, and like `닫기`.
- The twenty digits under `이 컴퓨터` look as important as its name.
- The words of a row stand 8 points to the right of the title over them and of the text under them.

A person meets the panel at the moment when they join two computers, which is the part of hanji with the most to understand.

## What Changes

- **One place gives the look of the four.** The size of a text, the height, the corners and the edge of a button and the corners of a surface are those that the default configuration gives to its parts. A check compares the numbers with the tokens.
- **The words of a button stand in its middle.**
- **Edges are quiet.** The line around a button that is not the first choice, around a surface and around a field is a mix of the text and the background. The first choice stays filled with the colour of the text.
- **What supports a name is quiet**: the digits under a name, the notes of a row and the name of the relay are smaller and in a mixed colour, as long as that colour can be read on its surface. Digits that a person compares stay in the full colour of the text.
- **A title inside the panel is smaller than the first one.** The first has 16 points, and the ones under it have the size of the names, in bold.
- **Rows that follow each other stand on one surface** with round corners and a line between them, as the settings do. The words of a row stand right under the title over them.
- **`닫기` stands at the right of the title `컴퓨터 선택`.**
- **The buttons that begin a connection stand beside each other**: `내 기기 만들기`, `조직 만들기` and `코드 입력`. On a computer that is in no group, `내 기기 만들기` is the first choice and is filled. `연결 설정 새로 하기` stands under them by itself.
- **What belongs to a group stands in the row of the group**: `기기 추가` in the row `내 기기`, and `조직에서 나가기` in the row of the organization.

## What it costs

- A row of the panel is 46 points high in place of 32, so a list of many computers is longer and is scrolled sooner.
- A text of the four is 13 points in place of 14, as the names in the rest of the window are.

## What stays out

- The words of the four. No text is added, taken out or reworded.
- What a press does. A screen reader reads the same words, in the order in which they stand on the screen: `닫기` right after the title, and what the relay says of a group after the row of the group.
- A notice, which is one line over the lower edge of the window in the opposite colours, so that it is seen over any terminal.
- Drawing the four with the parts of the configuration. A broken configuration must not take away the screen that says so, nor the screen on which a person confirms another computer.
- A line of `hanjirc` that sets a token, such as `set size-control`. It changes the parts of the configuration and not these four. The colours of the terminals that a person sets do change them, as before.
- The document of `hanji draw` and the catalogue, which show the parts of the configuration alone.

## Capabilities

### Modified Capabilities

- `window`: the measures, the buttons and the colours of the four.
- `remote`: the rows and the arrangement of the panel of the computers.

## Impact

- `crates/hanji-app`: a new module for the look, `block.rs`, `without_a_holder.rs`, and the panel and its pages in `others`.
- `crates/hanji-configuration` and `crates/hanji-catalog`: the computation of the contrast moves from the second to the first.
