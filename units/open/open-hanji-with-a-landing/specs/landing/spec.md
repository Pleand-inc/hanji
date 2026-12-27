## Purpose

The landing of hanji: one static page on the web that says what hanji is, shows its window and says how to get it. This spec says what the build of the page writes, which words the page has, where its window and its colours come from, what it asks for, and how it is used.

The words of this spec:

- The page is the file `index.html` that `pnpm run landing:build` writes.
- The window on the page is the picture of the window of hanji, and the drawing the document of the example `창/좁은 창` that stands in it.
- The files of the repository are those of the folder `configuration/`.
- The appearance is light or dark, as the device asks for with `prefers-color-scheme`.

## ADDED Requirements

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

The page has the words of this table in this order, and no others beside those of the drawing, the name of the window on the page and those that the button `복사` shows after a press. A space at which a line may not break counts as a space.

| Place | Words |
| --- | --- |
| Title of the document | `hanji: 코딩 에이전트를 위한 macOS 터미널` |
| Head | `hanji`, and the link `GitHub` |
| Statement | `여러 코딩 에이전트를 돌리고, 누가 나를 기다리는지 보는 macOS 터미널` |
| Main action | `받는 방법 보기` |
| Under the window | `◆가 붙은 탭의 에이전트가 나를 기다려요. 터미널은 비워 둔 그림이에요.` |
| Heading of a section | `하는 일` |
| First block | `에이전트마다 탭 하나`, and `탭마다 코딩 에이전트가 하나씩 돌고, 왼쪽 목록이 에이전트가 알린 상태를 표시로 보여 줘요.` |
| Second block | `에이전트 아래의 셸`, and `⌘J를 누르면 에이전트 아래에 서랍이 열려서, 탭을 떠나지 않고 셸 명령을 쓸 수 있어요.` |
| Third block | `한 줄씩 바꾸는 설정`, and `hanjirc 파일에 한 줄씩 적어 글꼴, 색, 키를 바꾸고, 색과 크기만 모은 파일은 다른 사람에게 건넬 수 있어요.` |
| Heading of a section | `받는 방법` |
| Under it | `아직 릴리스가 없어서, 지금은 GitHub의 소스로 앱을 만들어요.`, then `만들려면 macOS, Git, Node 26, pnpm, rustup, Swift 6.2 이상의 컴파일러가 필요해요.`, and the link `GitHub에서 소스 보기` |
| Head of the commands | `터미널에 입력할 명령`, and the button `복사` |
| Commands, one a line | `git clone --recursive https://github.com/Pleand-inc/hanji.git`, `cd hanji`, `pnpm install`, `pnpm run bundle --make-certificate`, `pnpm run bundle` |
| Under the commands | `앱에 서명할 인증서는 처음 한 번만 만들고, 이 Mac의 키체인에 둬요. Hanji.app이 target/bundle에 생겨요. macOS 14부터, Apple 프로세서와 Intel 프로세서의 Mac에서 모두 열려요.` |
| Foot | `hanji`, `Apache-2.0 라이선스`, and the link `GitHub에서 소스 보기` |

#### Scenario: The words of the built page

- **WHEN** the title and the texts of the built page are read from its start to its end, without those of the drawing
- **THEN** they are the words of the table in its order, and nothing else

#### Scenario: The words of the attributes

- **WHEN** the `aria-label`, the `alt` and the `title` of each element of the built page and the `content` of each `meta` are read, without those of the drawing
- **THEN** the name of the window on the page is the one that holds words, each other one is empty or not there, and each `content` is a setting for the browser, such as that of `viewport`, and no words

#### Scenario: The place of the window

- **WHEN** the page is read from its start to its end, and is opened in windows 390 and 1440 pixels wide
- **THEN** the window on the page comes after `받는 방법 보기` and right before the words that begin with `◆가 붙은 탭`, and each time these words stand below the lower edge of the window

#### Scenario: The lines of the commands

- **WHEN** the block under `터미널에 입력할 명령` is read
- **THEN** it holds five lines, and each holds one command of the table, whole and in the order of the table

### Requirement: The headings of the page have three levels

The statement is the one heading of the first level, `하는 일` and `받는 방법` are headings of the second, and the first words of each of the three blocks are a heading of the third.

#### Scenario: The headings

- **WHEN** the headings of the page are listed with their levels
- **THEN** the statement alone is of the first level, `하는 일` and `받는 방법` are of the second, and the headings of the three blocks are of the third

### Requirement: The page is in Korean on every device

The document names Korean as its language, and the page has the same words whatever language the browser asks for.

#### Scenario: A browser in English

- **WHEN** the page is opened in a browser that is set to English
- **THEN** its document names the language `ko`, and its words are those of the page in a browser that is set to Korean

### Requirement: The page names what the build of the app needs

The page names what the build of `Hanji.app` needs: macOS, the version of Node and the package manager that `package.json` asks for, and each program that the build starts and that neither macOS nor another need of the page brings. For `swiftc`, which the build starts with the option `-strict-memory-safety`, the page names a compiler of Swift from 6.2.

#### Scenario: The needs and `package.json`

- **WHEN** the sentence of the page that begins with `만들려면` is compared with `devEngines` of `package.json`
- **THEN** it names Node with the number of the version there, and pnpm, the package manager there

#### Scenario: The needs and the programs that the build starts

- **WHEN** the programs that the files of `bundle/` start for `pnpm run bundle --make-certificate` and for `pnpm run bundle` are listed, and the same sentence of the page is read
- **THEN** the sentence names macOS, Git, rustup and `Swift 6.2 이상의 컴파일러`, and the list holds `git`, `rustup`, `swiftc` with `-strict-memory-safety`, and beside them only the `cargo` that rustup names, `/usr/bin/lipo`, which comes with `swiftc`, the programs that the build itself made, and `codesign`, `security`, `openssl`, `sips`, `iconutil` and `plutil` in `/usr/bin`, which macOS brings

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

The page holds no sign-in, no form and no field, and `복사` is its one button.

#### Scenario: What can be pressed or filled in

- **WHEN** the buttons, the forms and the elements that take a text or a choice are listed
- **THEN** there is the button `복사`, and nothing else

### Requirement: Every link but the main action leads to the source

The page has three links beside `받는 방법 보기`, and each of them leads to `https://github.com/Pleand-inc/hanji`.

#### Scenario: Where the links lead

- **WHEN** the links of the page are listed with their addresses
- **THEN** there are `받는 방법 보기`, and `GitHub` and two times `GitHub에서 소스 보기` with the address `https://github.com/Pleand-inc/hanji`, and no other link

### Requirement: The main action leads to the way to get hanji

A press of `받는 방법 보기` brings the heading `받는 방법` into view, with scripts and without.

#### Scenario: A press of the main action

- **WHEN** the person presses `받는 방법 보기` in a window of 390 by 844 pixels, once with scripts and once without
- **THEN** each time the heading `받는 방법` stands inside the window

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

The window on the page is one picture with one accessible name, which names the five tabs of the drawing with the state that the drawing gives each, and says that the terminal is empty.

#### Scenario: The name of the picture

- **WHEN** the picture is read by its role and its accessible name
- **THEN** the name is `hanji의 창. 왼쪽 목록에 탭 다섯이 있어요. 로그인은 작업 중, 결제는 허락 필요, 정산은 완료, 배포는 쉬는 중, 문서는 끝남이에요. 오른쪽은 비어 있는 터미널이에요`, and the rows of the drawing have these five names with these five states in this order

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

Outside the drawing and the icon, each colour of the page is that of a token of `tokens.scm` or the `:background` of the terminals of `options.scm`, in the value of the appearance.

#### Scenario: The colours of the built page

- **WHEN** the colours of the texts, the grounds, the borders and the outlines of the page are listed in light and in dark, without the drawing and the icon: at rest, while the pointer is over each link and over the button, and while each of them has the focus
- **THEN** each is a colour of the table of that appearance in `tokens.scm`, or the `:background` of the terminals in that appearance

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

- **WHEN** the page is opened in a browser with an empty cache, scrolled to its end, and its button `복사` is pressed
- **THEN** the browser asked for the page itself and for nothing else

#### Scenario: The icons

- **WHEN** the icon of the document and the icon in the head of the page are read
- **THEN** each holds its picture in the page

### Requirement: The texts of the page are in the fonts of the system

The texts of the page are in the fonts of the system, and the page loads no other font. A font of the system is one that the styles name by a generic family of CSS, such as `sans-serif`, or by a keyword for a font of the system, such as `system-ui` and `ui-monospace`, and not by the name of a font.

#### Scenario: The fonts

- **WHEN** each family that the styles of the page name is read, without those of the drawing
- **THEN** each is a generic family or a keyword for a font of the system, and the styles load no font

### Requirement: The page is read whole with scripts off

Without scripts the page shows every word of its table but the button `복사`, and it shows the drawing. The button is shown only where scripts run.

#### Scenario: Scripts off

- **WHEN** the page is opened in a browser whose scripts are off
- **THEN** each word of the table but `복사` is shown, the drawing is shown, and there is no button

#### Scenario: Scripts on

- **WHEN** the page is opened in a browser whose scripts are on
- **THEN** the button `복사` is shown, and each other word of the table and the drawing too

### Requirement: The button copies the commands

A press of `복사` puts the commands of the page into the clipboard, one a line in their order, without a break after the last one, so that the last command waits for Enter in a terminal.

#### Scenario: The commands are copied

- **WHEN** the person presses `복사`
- **THEN** the clipboard holds the five commands on five lines, each whole on its line, without a break at the end

### Requirement: Commands that cannot be copied are selected

When the browser lets nothing into the clipboard, a press of `복사` selects the commands in the page.

#### Scenario: The clipboard is refused

- **WHEN** the browser refuses the page each way into the clipboard, and the person presses `복사`
- **THEN** the five commands are selected

### Requirement: The button says what the press did

After a press the button says `복사했어요` when the commands were copied, and `골라 뒀어요` when they were selected, until 2 seconds after the last press, and then says `복사` again.

#### Scenario: The word after a copy

- **WHEN** the person presses `복사`, and the browser lets the commands into the clipboard
- **THEN** the button says `복사했어요`, and after 2 seconds `복사`

#### Scenario: The word after a refusal

- **WHEN** the person presses `복사`, and the browser refuses the page each way into the clipboard
- **THEN** the button says `골라 뒀어요`, and after 2 seconds `복사`

#### Scenario: A second press

- **WHEN** the person presses the button and presses it again 1.5 seconds later
- **THEN** 1 second after the second press it still says `복사했어요`, and 2 seconds after it `복사`

### Requirement: A screen reader is told what the press did

A screen reader is told the words that the button says after a press, and is told them again after each further press, also while the button still says them.

#### Scenario: The new words are told

- **WHEN** the button says `복사했어요`, and in another case `골라 뒀어요`
- **THEN** each time these words stand in a live region of the page with the politeness `polite`

#### Scenario: A second press is told

- **WHEN** the person presses the button and presses it again 1.5 seconds later
- **THEN** the words `복사했어요` are put into the live region once more after the second press

### Requirement: A press of the button moves nothing on the page

No press of the button changes the place or the size of a thing on the page.

#### Scenario: Nothing moves

- **WHEN** the places and the sizes of the elements of the page are read before a press, while the button says `복사했어요`, and while it says `골라 뒀어요`, in windows 320 and 1440 pixels wide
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

The contrast of each text of the page against the ground behind it, as WCAG 2 defines it, is 4.5 to 1 or more in both appearances, without rounding, at rest and while the pointer is over it.

#### Scenario: Each text and its ground

- **WHEN** the contrast of each text of the page against its ground is computed in light and in dark, for each link and button also with the pointer over it, and for the button also while it says `복사했어요` and while it says `골라 뒀어요`
- **THEN** each ratio is 4.5 or more

### Requirement: Tab goes through the page in the order of reading

Tab goes through the links and the button of the page in the order in which they are read.

#### Scenario: Through the page with Tab

- **WHEN** the person presses Tab from the start of the page, five times
- **THEN** the focus goes to `GitHub`, `받는 방법 보기`, `GitHub에서 소스 보기` under `받는 방법`, `복사` and `GitHub에서 소스 보기` in the foot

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
