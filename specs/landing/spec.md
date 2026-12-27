# landing

## Purpose

The landing of hanji: one static page on the web that says what hanji is, shows its window and says how to get it. This spec says what the build of the page writes, which words the page has, where its window and its colours come from, what it asks for, and how it is used.

The words of this spec:

- The page is the file `index.html` that `pnpm run landing:build` writes.
- The window on the page is the picture of the window of hanji, and the drawing the document of the example `창/좁은 창` that stands in it.
- The files of the repository are those of the folder `configuration/`.
- The appearance is light or dark, as the device asks for with `prefers-color-scheme`.

## Requirements

### Requirement: The build of the page writes a folder that holds the page alone

`pnpm run landing:build` writes the page into the folder `web/landing/out`, also in a checkout in which the module of `web/` was never built. The folder then holds `index.html` and nothing else, whatever stood in it before.

#### Scenario: A checkout that was never built

- **WHEN** `pnpm run landing:build` is run in a checkout that has its packages and holds neither `web/out` nor `web/landing/out`
- **THEN** it ends without an error, and `web/landing/out` holds `index.html` and nothing else

#### Scenario: A folder from before

- **WHEN** the page is written into a folder that holds another `index.html` and a file `old.html`
- **THEN** the folder holds the new `index.html` and nothing else

### Requirement: The build of the page builds the module before it draws

`pnpm run landing:build` builds the module of `web/` from the sources of the checkout before it draws the window, whatever `web/out` held.

#### Scenario: A module from older sources

- **WHEN** `web/out` holds a module that was built before a source of the module was changed so that it draws other documents, and `pnpm run landing:build` is run
- **THEN** the page holds the documents that the module gives after the change, and not those from before

### Requirement: A page that cannot be made leaves the one from before

When the module of `web/` cannot be built, when the files of the repository do not load, when they declare no example `창/좁은 창`, or when they lack a colour or a size that the page takes, the build of the page ends with an error that gives the failure of the build of the module, says which file does not hold and where, or names what is missing. The folder keeps what it held.

#### Scenario: A module that cannot be built

- **WHEN** `web/landing/out` holds a page, a source of the module leaves a brace open, and `pnpm run landing:build` is run
- **THEN** it ends with an error that names this source, and the folder holds the page from before

#### Scenario: Files that do not hold

- **WHEN** the page is built into a folder that holds a page, from files of which `window.scm` leaves a parenthesis open
- **THEN** the build ends with an error that names `window.scm` with the line and the column, and the folder holds the page from before

#### Scenario: Something that the page takes is missing

- **WHEN** the page is built into a folder that holds a page, once from files in which the example `창/좁은 창` has another name, once from files whose `tokens.scm` calls `color-text-quiet` by another name wherever it is read, once from files whose `tokens.scm` calls `radius-control` so, and once from files whose `options.scm` leaves the `:background` out of the light colours of the terminals
- **THEN** each build ends with an error that names `창/좁은 창`, `color-text-quiet`, `radius-control` or `:background`, and the folder holds the page from before

### Requirement: The page has these words

The page has the words of this table in this order, and no others beside those of the drawing, the name of the window on the page and those that the button `Copy` shows after a press. A space at which a line may not break counts as a space.

| Place | Words |
| --- | --- |
| Title of the document | `hanji: a terminal for coding agents on macOS` |
| Head | `hanji`, and the link `GitHub` |
| Statement | `A macOS terminal that runs several coding agents and shows which ones wait for you` |
| Main action | `See how to get hanji` |
| Under the window | `The agent in the tab marked ◆ is waiting for you. The window of hanji is in Korean. The names in this drawing are examples, and its terminal is left empty.` |
| Heading of a section | `What hanji does` |
| First block | `One tab for each agent`, and `Each tab runs one coding agent, and the list at the left marks each tab with the status that its agent reported.` |
| Second block | `A shell under the agent`, and `Press ⌘J to open a drawer under the agent and run shell commands without leaving the tab.` |
| Third block | `Settings you change line by line`, and `Change the font, the colours and the keys, one line each, in the file hanjirc. A file that holds only colours and sizes can be passed on to another person.` |
| Heading of a section | `How to get hanji` |
| Under it | `There is no release yet, so for now you build the app from the source on GitHub.`, then `The build needs macOS, Git, Node 26, pnpm, rustup and a compiler for Swift 6.2 or later.`, and the link `See the source on GitHub` |
| Head of the commands | `Commands to enter in a terminal`, and the button `Copy` |
| Commands, one a line | `git clone --recursive https://github.com/Pleand-inc/hanji.git`, `cd hanji`, `pnpm install`, `pnpm run bundle --make-certificate`, `pnpm run bundle` |
| Under the commands | `The certificate that signs the app is made only once and stays in the keychain of your Mac. The last command writes Hanji.app into target/bundle. The app runs on macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor.` |
| Foot | `hanji`, `Apache-2.0 licence`, and the link `See the source on GitHub` |

#### Scenario: The words of the built page

- **WHEN** the title and the texts of the built page are read from its start to its end, without those of the drawing
- **THEN** they are the words of the table in its order, and nothing else

#### Scenario: The words of the attributes

- **WHEN** the `aria-label`, the `alt` and the `title` of each element of the built page and the `content` of each `meta` are read, without those of the drawing
- **THEN** the name of the window on the page is the one that holds words, each other one is empty or not there, and each `content` is a setting for the browser, such as that of `viewport`, and no words

#### Scenario: The place of the window

- **WHEN** the page is read from its start to its end, and is opened in windows 390 and 1440 pixels wide
- **THEN** the window on the page comes after `See how to get hanji` and right before the words that begin with `The agent in the tab marked ◆`, and each time these words stand below the lower edge of the window

#### Scenario: The lines of the commands

- **WHEN** the block under `Commands to enter in a terminal` is read
- **THEN** it holds five lines, and each holds one command of the table, whole and in the order of the table

### Requirement: The headings of the page have three levels

The statement is the one heading of the first level, `What hanji does` and `How to get hanji` are headings of the second, and the first words of each of the three blocks are a heading of the third.

#### Scenario: The headings

- **WHEN** the headings of the page are listed with their levels
- **THEN** the statement alone is of the first level, `What hanji does` and `How to get hanji` are of the second, and `One tab for each agent`, `A shell under the agent` and `Settings you change line by line` are of the third

### Requirement: The page is in English on every device

The document names English as its language, and the page has the same words whatever language the browser asks for.

#### Scenario: A browser in Korean

- **WHEN** the page is opened in a browser that is set to Korean
- **THEN** its document names the language `en`, and its words are those of the page in a browser that is set to English

### Requirement: The page names what the build of the app needs

The page names what the build of `Hanji.app` needs: macOS, the version of Node and the package manager that `package.json` asks for, and each program that the files of `bundle/` start and that neither macOS nor another need of the page brings. For `swiftc`, which they start with the option `-strict-memory-safety`, the page names a compiler of Swift from 6.2.

#### Scenario: The needs and `package.json`

- **WHEN** the sentence of the page that begins with `The build needs` is compared with `devEngines` of `package.json`
- **THEN** it names Node with the number of the version there, and pnpm, the package manager there

#### Scenario: The needs and the programs that the build starts

- **WHEN** the programs that the files of `bundle/` start for `pnpm run bundle --make-certificate` and for `pnpm run bundle` are listed, and the same sentence of the page is read
- **THEN** the sentence names macOS, Git, rustup and `a compiler for Swift 6.2 or later`, and the list holds `git`, `rustup`, `swiftc` with `-strict-memory-safety`, and beside them only the `cargo` that rustup names, `/usr/bin/lipo`, which comes with `swiftc`, the programs that the build itself made, and `codesign`, `security`, `openssl`, `sips`, `iconutil` and `plutil` in `/usr/bin`, which macOS brings

### Requirement: The README says how to build the app as the page does

`README.md` names the same needs of the build of `Hanji.app` as the page, and gives the same commands in the same order.

#### Scenario: The page and the README

- **WHEN** the section of `README.md` on building the app is read
- **THEN** it names macOS, Git, Node 26, pnpm, rustup and Swift 6.2, and holds the five commands of the page in their order

### Requirement: The commands of the page build the app

A person who has what the page names and enters its commands one after another gets `Hanji.app` in `target/bundle` of the new checkout. A certificate that an earlier build left in the keychain does not change that.

#### Scenario: A Mac that never built hanji

- **WHEN** the five commands are entered on a Mac that has the needs of the page and whose keychain holds no certificate of hanji
- **THEN** each ends without an error, and `target/bundle/Hanji.app` opens

#### Scenario: A Mac that built hanji before

- **WHEN** the five commands are entered on a Mac whose keychain holds the certificate of hanji
- **THEN** the command that makes the certificate says that the keychain holds it already and leaves it as it is, and the last command writes `target/bundle/Hanji.app`

### Requirement: The page asks nothing of the person

The page holds no sign-in, no form and no field, and `Copy` is its one button.

#### Scenario: What can be pressed or filled in

- **WHEN** the buttons, the forms and the elements that take a text or a choice are listed
- **THEN** there is the button `Copy`, and nothing else

### Requirement: Every link but the main action leads to the source

The page has three links beside `See how to get hanji`, and each of them leads to `https://github.com/Pleand-inc/hanji`.

#### Scenario: Where the links lead

- **WHEN** the links of the page are listed with their addresses
- **THEN** there are `See how to get hanji`, and `GitHub` and two times `See the source on GitHub` with the address `https://github.com/Pleand-inc/hanji`, and no other link

### Requirement: Each link opens in the tab of the page

A press of a link opens its address in the tab in which the page stands, and the page sets no target for a link.

#### Scenario: A press of each link

- **WHEN** the person presses each of the four links, each time on the page as it was opened, and the page is searched for the attribute `target`
- **THEN** each time the tab of the page has the address of the link and no other tab or window was opened, and no `a` and no `base` of the page has the attribute

### Requirement: The main action leads to the way to get hanji

A press of `See how to get hanji` brings the heading `How to get hanji` to the upper edge of the window, under no other thing of the page, with scripts and without. When the page ends before the heading reaches that edge, the press scrolls the page to its end.

#### Scenario: A press of the main action

- **WHEN** the person presses `See how to get hanji` in a window of 390 by 844 pixels, once with scripts and once without
- **THEN** each time the upper edge of the heading `How to get hanji` is at most 1 pixel from the upper edge of the window, and no other thing of the page covers the heading

#### Scenario: The page ends before the heading is at the upper edge

- **WHEN** the person presses `See how to get hanji` in a window 1440 pixels wide that is higher than the part of the page from the heading `How to get hanji` to its end, and lower than the page
- **THEN** the page is scrolled to its end, and the heading stands inside the window with no other thing of the page over it

### Requirement: The page goes to the way to get hanji without an animation

After a press of `See how to get hanji` the page stands at its new place at once, whatever the device asks for with `prefers-reduced-motion`.

#### Scenario: The frames after the press

- **WHEN** the person presses `See how to get hanji`, once on a device that asks for reduced motion and once on one that does not, and the place to which the page is scrolled is read in each frame of the second after the press
- **THEN** each place is the one from before the press or the one at which the page stays, and none lies between them

### Requirement: The page names its address

The page names `https://hanji.salesmaker.co.kr/` as its own address in its canonical link, wherever it is served from.

#### Scenario: The page on another host

- **WHEN** the page is opened from `http://127.0.0.1`
- **THEN** it has one canonical link, and that is `https://hanji.salesmaker.co.kr/`

### Requirement: The window on the page is the drawing of the module

The page holds the document in light and the document in dark that `drawings` of the module of `web/` gives for the example `창/좁은 창` of the files that the page is built from, each as it was given.

#### Scenario: The files of the repository

- **WHEN** the two documents in the page that was built from the files of the repository are compared with those that `drawings` gives for `창/좁은 창`
- **THEN** each is the same, character for character

#### Scenario: A changed file

- **WHEN** the page is built from files with another value of `:color-background-shown` in the light table of `tokens.scm`
- **THEN** its light document holds the new value in place of the old one

### Requirement: The page shows its window without the module

The page holds no module of WebAssembly and starts none.

#### Scenario: A host that forbids modules

- **WHEN** the page is served with a policy for scripts that allows those of the page and no WebAssembly
- **THEN** the page shows the drawing, the browser reports no breach of the policy, and the text of the page does not hold the module that `web/` builds

### Requirement: The window on the page is shown whole

The drawing fills the width of its place, keeps its proportion of 480 to 320, and is not cut at any edge.

#### Scenario: A narrow and a wide window

- **WHEN** the page is opened in a window 320 pixels wide, 768 pixels wide and 1440 pixels wide
- **THEN** each time the four edges of the drawing are those of its place, and its width is 1.5 times its height

### Requirement: The window on the page is a picture with a name

The window on the page is one picture with one accessible name, which names in English the five tabs of the drawing with the state that the drawing gives each, and says that the terminal is empty.

#### Scenario: The name of the picture

- **WHEN** the picture is read by its role and its accessible name
- **THEN** the name is `The window of hanji. The list at the left has five tabs: Login is working, Payment needs permission, Settlement is done, Deployment is idle, and Documents has ended. The terminal at the right is empty`, and the rows of the drawing are, in the same order, `로그인` with the state `작업 중`, `결제` with `허락 필요`, `정산` with `완료`, `배포` with `쉬는 중` and `문서` with `끝남`

#### Scenario: What a screen reader is given

- **WHEN** what the page gives a screen reader is listed, in light and in dark
- **THEN** each time it holds one picture, the one with this name, and neither a row nor a text of the light or of the dark drawing

### Requirement: Nothing inside the window on the page can be used

Nothing inside the window on the page takes the keyboard or answers to the pointer.

#### Scenario: The pointer and the keyboard over the picture

- **WHEN** the pointer rests on the row `로그인` of the drawing, in another case presses it, in a third is dragged with the button held from the row `로그인` to the row `문서`, and in a fourth the person goes through the page with Tab
- **THEN** each time the picture looks as before, no text of the drawing is selected, and no element inside the picture gets the focus

### Requirement: The page follows the appearance of the device

In the light appearance the page has the light colours and shows the light drawing, and in the dark one the dark colours and the dark drawing. It follows a change while it is open, with scripts and without.

#### Scenario: The two appearances

- **WHEN** the page is opened on a device in light, and on one in dark
- **THEN** the ground of the page is `#ffffff` and the light drawing alone is shown, and on the other `#1c1c1e` and the dark drawing alone

#### Scenario: A change while the page is open

- **WHEN** the device goes from light to dark while the page is open, and then from dark to light, once with scripts and once without
- **THEN** each time the page has the dark colours and shows the dark drawing after the first change, and the light colours and the light drawing after the second, without being loaded again

### Requirement: The colours of the page are those of hanji

Outside the drawing, the icon and what is selected, each colour of the page is that of a token of `tokens.scm` or the `:background` of the terminals of `options.scm`, in the value of the appearance.

#### Scenario: The colours of the built page

- **WHEN** the colours of the texts, the grounds, the borders and the outlines of the page are listed in light and in dark, without the drawing and the icon: at rest, while the pointer is over each link and over the button, and while each of them has the focus
- **THEN** each is a colour of the table of that appearance in `tokens.scm`, or the `:background` of the terminals in that appearance

### Requirement: The page leaves the colours of a selection to the device

The styles of the page set nothing for what is selected, so that a selection has the colours of the device.

#### Scenario: The styles of a selection

- **WHEN** the styles of the page are searched for `::selection`, without those of the drawing
- **THEN** none is found

### Requirement: The round corners of the page have the radius of hanji

Outside the drawing and the icon, each corner of the page that is round has the radius `radius-control` of `tokens.scm`.

#### Scenario: The corners of the built page

- **WHEN** the radii of the corners of the elements of the page are listed, without the drawing and the icon
- **THEN** each is 0 or the value of `radius-control`

### Requirement: The page takes its colours and its radius from the files

The build reads the colours and the radius of the page from the files that the page is built from, and the sources of the page hold no colour that is written out.

#### Scenario: Another value in the files

- **WHEN** the page is built from files with another value of `:color-text-primary` in both tables, of `:radius-control`, and of the `:background` of the terminals in both appearances
- **THEN** the statement has the new colour, the page the new ground, and each round corner outside the drawing and the icon the new radius, in light and in dark

#### Scenario: A colour in the sources

- **WHEN** the sources of the page are searched for a colour that is written as a number, as a function such as `rgb()` or by its name
- **THEN** none is found

### Requirement: The page asks no host for anything

After the page has arrived, it asks its own host and any other host for nothing: no font, no script, no picture and no tracker.

#### Scenario: What the browser asks for

- **WHEN** the page is opened in a browser with an empty cache, is scrolled to its end, the pointer rests on each of its links, its button `Copy` is pressed, the page is left open for five seconds, and its tab then goes to `about:blank`
- **THEN** the browser asked for the page itself and for nothing else, also while the page was left

#### Scenario: The icons

- **WHEN** the icon of the document and the icon in the head of the page are read
- **THEN** each holds its picture in the page

### Requirement: The texts of the page are in the fonts of the system

The texts of the page are in the fonts of the system, and the page loads no other font. A font of the system is one that the styles name by a generic family of CSS, such as `sans-serif`, or by a keyword for a font of the system, such as `system-ui` and `ui-monospace`, and not by the name of a font.

#### Scenario: The fonts

- **WHEN** each family that the styles of the page name is read, without those of the drawing
- **THEN** each is a generic family or a keyword for a font of the system, and the styles load no font

### Requirement: The page is read whole with scripts off

Without scripts the page shows every word of its table but the button `Copy`, and it shows the drawing. The button is shown only where scripts run.

#### Scenario: Scripts off

- **WHEN** the page is opened in a browser whose scripts are off
- **THEN** each word of the table but `Copy` is shown, the drawing is shown, and there is no button

#### Scenario: Scripts on

- **WHEN** the page is opened in a browser whose scripts are on
- **THEN** the button `Copy` is shown, and each other word of the table and the drawing too

#### Scenario: A host that refuses the script

- **WHEN** the page is served with a policy that refuses the script of the page, and is opened in a browser whose scripts are on
- **THEN** there is no button, and each word of the table but `Copy` and the drawing are shown

### Requirement: The button copies the commands

A press of `Copy` puts the commands of the page into the clipboard, one a line in their order, without a break after the last one, so that the last command waits for Enter in a terminal.

#### Scenario: The commands are copied

- **WHEN** the person presses `Copy`
- **THEN** the clipboard holds five lines without a break at the end: `git clone --recursive https://github.com/Pleand-inc/hanji.git`, `cd hanji`, `pnpm install`, `pnpm run bundle --make-certificate` and `pnpm run bundle`, in this order

### Requirement: Commands that cannot be copied are selected

When the browser lets nothing into the clipboard, a press of `Copy` selects the commands in the page. The selection holds the text that the button copies, without a break after the last command.

#### Scenario: The clipboard is refused

- **WHEN** the browser refuses the page each way into the clipboard, and the person presses `Copy`
- **THEN** the text of the selection is the five commands on five lines in their order, without a break at the end and without another word of the page

### Requirement: The button says what the press did

After a press the button says `Copied` when the commands were copied, and `Selected` when they were selected, until 2 seconds after the last press, and then says `Copy` again.

#### Scenario: The word after a copy

- **WHEN** the person presses `Copy`, and the browser lets the commands into the clipboard
- **THEN** the button says `Copied`, and after 2 seconds `Copy`

#### Scenario: The word after a refusal

- **WHEN** the person presses `Copy`, and the browser refuses the page each way into the clipboard
- **THEN** the button says `Selected`, and after 2 seconds `Copy`

#### Scenario: A second press

- **WHEN** the person presses the button and presses it again 1.5 seconds later
- **THEN** 1 second after the second press it still says `Copied`, and 2 seconds after it `Copy`

### Requirement: A screen reader is told what the press did

A screen reader is told the words that the button says after a press, and is told them again after each further press, also while the button still says them.

#### Scenario: The new words are told

- **WHEN** the button says `Copied`, and in another case `Selected`
- **THEN** each time these words stand in a live region of the page with the politeness `polite`

#### Scenario: A second press is told

- **WHEN** the person presses the button and presses it again 1.5 seconds later, once where the browser lets the commands into the clipboard and once where it refuses the page each way into it
- **THEN** the word `Copied`, and in the other case `Selected`, is put into the live region once more after the second press

#### Scenario: A press after the button says `Copy` again

- **WHEN** the person presses the button, waits until it says `Copy` again and presses it once more, once where the browser lets the commands into the clipboard and once where it refuses the page each way into it
- **THEN** the word `Copied`, and in the other case `Selected`, is put into the live region once more after the last press

### Requirement: A screen reader is not told that the button says `Copy` again

When the button says `Copy` again after a press, a screen reader is told nothing.

#### Scenario: The word goes back

- **WHEN** the button says `Copied`, and in another case `Selected`, and then says `Copy` again
- **THEN** each time no word is put into a live region of the page from then on until the next press, and the button stands in no live region

### Requirement: The button keeps the focus after a press

The button that has the focus keeps it when it is pressed with the keyboard, whether the commands were copied or selected.

#### Scenario: A press with the keyboard

- **WHEN** the person goes to `Copy` with Tab and presses it with Enter, and in another case with the space bar, each once where the browser lets the commands into the clipboard and once where it refuses the page each way into it
- **THEN** each time the button has the focus right after the press, while it says `Copied` or `Selected`, and after it says `Copy` again

### Requirement: A press of the button moves nothing on the page

No press of the button changes the place or the size of a thing on the page, or the place to which the page is scrolled.

#### Scenario: Nothing moves

- **WHEN** the page is scrolled until the button stands at the lower edge of the window, and the places and the sizes of the elements of the page and the place to which it is scrolled are read before a press, while the button says `Copied`, while it says `Selected`, and after it says `Copy` again, in windows 320 and 1440 pixels wide
- **THEN** they are the same each time

### Requirement: The page does not scroll sideways

In a window 320 pixels wide and in each wider one the page is no wider than the window, and no text is cut.

#### Scenario: The widths

- **WHEN** the page is opened in windows 320, 390, 768, 1024 and 1440 pixels wide
- **THEN** each time the page is as wide as the window, and each text lies inside the window and inside the box that holds it

### Requirement: Each thing to press is large enough for a finger

In a window 320 pixels wide and in each wider one, each link and each button of the page is at least 44 pixels wide and 44 pixels high.

#### Scenario: The things to press at three widths

- **WHEN** the boxes of the four links and of the button are read in windows 320, 390 and 768 pixels wide
- **THEN** each time each of them is at least 44 by 44 pixels

### Requirement: Each text of the page can be read on its ground

The contrast of each text of the page against the ground behind it, as WCAG 2 defines it, is 4.5 to 1 or more in both appearances, without rounding: at rest, while the pointer is over it, and for the text of a link or of the button also while that has the focus and while it is held pressed.

#### Scenario: Each text and its ground

- **WHEN** the contrast of each text of the page against its ground is computed in light and in dark, for each link and button also with the pointer over it, while it has the focus and while it is held pressed, and for the button also while it says `Copied` and while it says `Selected`
- **THEN** each ratio is 4.5 or more

### Requirement: Tab goes through the page in the order of reading

Tab goes through the links and the button of the page in the order in which they are read.

#### Scenario: Through the page with Tab

- **WHEN** the person presses Tab from the start of the page, five times
- **THEN** the focus goes to `GitHub`, `See how to get hanji`, `See the source on GitHub` under `How to get hanji`, `Copy` and `See the source on GitHub` in the foot

### Requirement: An outline shows what has the focus

The link or the button that Tab gave the focus has an outline that the others do not have.

#### Scenario: The outline of the focus

- **WHEN** the person goes with Tab to each of the four links and to the button
- **THEN** each has an outline while it has the focus, and none before and after

### Requirement: The outline of the focus stands out from its ground

The contrast of the outline of the focus against the ground behind it, as WCAG 2 defines it, is 3 to 1 or more in both appearances, without rounding.

#### Scenario: The outline and its ground

- **WHEN** each of the four links and the button gets the focus with Tab, in light and in dark, and the contrast of its outline against the ground behind the outline is computed
- **THEN** each ratio is 3 or more

### Requirement: The page names no folder of the person who built it

The page holds neither the path of the home folder of the person who built it, nor that of the folder in which cargo keeps its crates, nor that of the checkout.

#### Scenario: The built page

- **WHEN** the built `index.html` is searched for these three paths
- **THEN** none of them is found
