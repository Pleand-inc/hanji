# Design

## Context

`web/` holds a module for WebAssembly that draws each example of a configuration as the app draws it, light and dark. `web/build.ts` writes it into `web/out`, and its tests run in Node and in Chromium. Nothing of the repository uses the module yet.

The build of the page goes this way:

1. `web/build.ts` builds the module from the sources of the checkout and writes it. When that fails, the build of the page ends there.
2. The script of the page reads the files of `configuration/`, starts the module in Node, calls `drawings` with the files, and takes the drawing `창/좁은 창`.
3. It takes the colours and the radius that the page uses from the texts of `tokens.scm` and `options.scm`.
4. It puts the words, the styles, the script that copies, the icon and the two documents into one text, and writes it as `web/landing/out/index.html`.

What the build of `Hanji.app` needs, by a reading of the code at the commit `ef7a155`:

| Need | Where the code asks for it |
| --- | --- |
| Node 26 | `package.json:33-37`: `devEngines.runtime` is `node` in the version `26.x`, and another one is an error |
| pnpm | `package.json:28-32`: `devEngines.packageManager` is `pnpm` 12.26.0, which another version of pnpm downloads |
| Git | `bundle/build-facts.ts:48`: the build starts `git` for the commit that the programs name. The first command of the page starts it too |
| rustup | `bundle/toolchain.ts:12`: the build asks `rustup which cargo`, and starts the `cargo` that rustup names, with the `rustc` beside it |
| A compiler of Swift from 6.2 | `bundle/compiling.ts:84-90`: the build starts `swiftc` with `-swift-version 6` and `-strict-memory-safety`. The option came with Swift 6.2 ([SE-0458](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0458-strict-memory-safety.md)) |
| macOS | The build starts six programs that macOS brings: `/usr/bin/codesign` and `/usr/bin/security` (`bundle/signing.ts:15-17`), `/usr/bin/sips` and `/usr/bin/iconutil` (`bundle/icon.ts:8-10`), `/usr/bin/plutil` (`bundle/checks.ts:17`), and `/usr/bin/openssl` for the certificate (`bundle/certificate.ts:14`) |
| A certificate named `Hanji Build` in the keychain | `bundle/bundling.ts:42` and `bundle/signing.ts:40-44`: without it the build ends with an error before it compiles. `pnpm run bundle --make-certificate` makes it (`bundle/build.ts:37-41`) |

The build also starts `/usr/bin/lipo` (`bundle/compiling.ts:16`), and at its end the programs that it made, to read their version. On the one Mac that was looked at, which has the command line tools of Apple, `/usr/bin/lipo`, `/usr/bin/git` and `/usr/bin/swiftc` are one and the same file, which hands over to the program of those tools. `lipo` comes with the tools that bring `swiftc`, so the page does not name it.

The programs that `cargo`, `swiftc` and `pnpm install` start in their turn were not listed. One example: the build script of the crate `aws-lc-sys`, which `hanji-holder` needs, starts a C compiler. The command line tools that bring `swiftc` bring one too. That is a reading of the crate and of `Cargo.lock`, and no build was run to see it.

`README.md` names macOS in its first sentence, rustup, and pnpm in its commands. It names neither Git, Node, Swift nor the certificate.

## Where the requirements stand

In a new spec, `landing`. The spec `web-drawing` says what the module takes, gives and reaches, for any caller, and no requirement of it changes: the page is one caller. The requirement "The built files name no folder of the person who built them" of that spec is about the files of `pnpm run web:build`, so `landing` has its own for the page.

The other specs stay as they are too. `design-tokens` rules the files of `configuration/`, of which none changes. The signing by a certificate is the requirement "Permissions outlive a build" of `window`.

## Decisions

### The web of hanji is one static page, its landing

It says what hanji is, shows its window and says how to get it. It holds no sign-in, no form and no field.

Reason: hanji has no account that signs in on a web. Its devices reach each other with the key of a device and the approval of a person, as the purpose of the spec `remote` says.

### The page is served at `https://hanji.salesmaker.co.kr/`

The page names that address as its own. The record of the name and the project of the host are settings of services outside the repository. The unit ends with a folder that any host of static files serves.

Reason: not recorded.

Rejected: a domain of its own for hanji, which has to be bought. The default address of a host, which changes when a name is chosen later.

### The page lives in `web/`

It stands beside the module that draws its window, and one command of `package.json` builds the folder to serve.

Reason: not recorded.

### The window is drawn when the page is built

The build builds the module from the sources of the checkout, runs it in Node, and writes the light and the dark document of the example into the page. The page loads no module.

Reason: the module has 910,390 bytes and the two documents 17,464. The window is shown with scripts off, and also from a host that forbids WebAssembly by its policy. The module is built each time because the window on the page is the drawing of the app, and a module from older sources draws the window as it was.

Rejected: a page that loads the module and draws in the browser. A build of the page that takes the module that stands in `web/out`, which is faster and can write an old drawing without a word.

### The window is the example `창/좁은 창`

It shows the list of the tabs with the mark of each state, and an empty terminal. The caption under the window says that the window of hanji is in Korean, that the names are examples and that the terminal is left empty. A reader of the English page learns there, and not after the build, which language the app speaks.

Reason: the repository ships the example.

Rejected: a new example that also shows the drawer of the shell, which is not part of this unit.

### The page speaks English

The window on the page stays as the app draws it, so the words inside the drawing are Korean, and the caption under the window says what the drawing shows. The name of the picture, which a screen reader reads in place of the drawing, gives the tabs and their states in English.

Reason: hanji is a public repository whose README is in English, and a developer who does not read Korean reads the page.

Rejected: the page in Korean, as the app speaks by the requirement "The product speaks Korean" of the spec `tabs`. The page and the drawing in it would speak one language, and a developer who does not read Korean would read neither. That requirement is about the app and stays as it is.

Each sentence says what a spec or the README says, in the words of the README where it has them:

| Words | Source |
| --- | --- |
| The title, the statement and the main action | The first sentence of `README.md`; `tabs`: "A row tells the status of its tab by a mark" |
| The caption under the window | `tabs`: the table of the marks; `lisp`: "A document shows what the app would draw"; the example in `configuration/examples.scm` |
| `One tab for each agent` | The first sentence of `README.md`; `tabs`: "A tab has one agent terminal and at most one drawer", "The status of a tab is what its agent reported" |
| `A shell under the agent` | `tabs`: "The default keys act on tabs", "The open drawer takes 40 percent of the rows" |
| `Settings you change line by line` | The section "Shaping hanji with lines" of `README.md`; `lines`: "`set` gives an option its value", "`bind` makes a key run a command", "A look sets the look and nothing else" |
| What is needed, the commands and `target/bundle` | The table of the section Context; the section "Building the app" of `README.md` |
| `macOS 14 and later`, and the two processors | `window`: "The app runs on macOS 14 and later", "One bundle runs on a Mac of either processor" |

### The page says how to get hanji as it is today

There is no release. The page gives the address of the source and the commands that build `Hanji.app`, in a block that a button copies, and names what the build needs. `README.md` names the same needs and the same commands. The needs are macOS, what `package.json` asks for, and each program that the files of `bundle/` start and that neither macOS nor another need brings. Git is one of them. What `cargo`, `swiftc` and `pnpm install` start in their turn is no part of that promise.

Reason: the page and the README are to say one thing. A person who has what the page names is to get the app, and the build ends with an error where `git` is missing. The programs that the files of `bundle/` start can be listed from these files, and those that the other programs start in their turn were not listed.

Rejected: a list without Git, with the first command as the one place that shows it. The promise of each program that the build starts, which no scenario shows for the programs that `cargo` starts.

### The page leaves out the reach from another computer

Reason: a build by the command of the README sets no relay, and then reaches no other device.

### The page is drawn with the tokens of hanji

It follows the appearance of the device, uses the fonts of the system, and asks no other host for anything.

Reason: the page and the window in it are one look, and the page of a public terminal tells no third party who opened it.

The styles name a font of the system by a generic family or by a keyword, such as `system-ui` and `ui-monospace`, and by no name of a font.

Reason: a keyword gives each device the font that it has, and a name gives a font that only some devices have.

Rejected: the names of the fonts of macOS, such as `Menlo`.

Cost: the Chromium of the tests on a Mac does not draw the commands in the font that macOS has for code, but in the one that `monospace` gives there, whose letters have serifs.

### The outline of the focus has the colour of the text

It is `color-text-primary`, and stands apart from the link or the button by a gap, so that the ground behind it is that of the page and not that of the main action, which has the same colour. Its contrast is 15.19 to 1 in light and 12.57 in dark on `color-background-panel`, and 16.83 and 13.65 on the `:background` of the terminals.

Reason: WCAG 2.2 asks for 3 to 1 of a part of the interface and of what shows its state (1.4.11), and a person who uses the keyboard finds the place by the outline alone.

Rejected: `color-border-edge`, the colour of the borders. It reaches 1.40 and 1.50 to 1 on `color-background-panel`, and 1.55 and 1.63 on the `:background` of the terminals.

### The device gives the colours of a selection

The styles of the page set nothing for what is selected.

Reason: the level Web counts the settings of the person among the things that the maker of a page cannot decide and has to follow. The person chose the colours of a selection on the device.

Rejected: colours of a selection from the tokens, with a contrast of 4.5 to 1. They would take the place of the ones that the person chose.

### The page is read whole with scripts off

The one script copies the commands, and its button is not shown without scripts. A policy of the host that refuses the script counts as no scripts, also in a browser whose scripts are on.

Reason: the reason for a page that is read whole with scripts off was not recorded. A button whose script does not run does nothing when it is pressed.

### Each link opens in the tab of the page

The page sets no target for a link.

Reason: the level Web asks that Back returns to the page before, and a new tab has none to go back to. WCAG 2.2 counts a change of the window among the changes that can disorient a person who does not see the whole page, and lets them start only on request (3.2.5, level AAA). A person who wants a new tab asks the browser for it.

Rejected: a new tab for the links to the source, which keeps the page open beside it.

### The main action brings the heading to the upper edge of the window

After the press the heading `How to get hanji` stands at the upper edge of the window, under no other thing of the page, or the page is scrolled to its end.

Reason: the level Screen asks whether what is shown helps the action, along the core path. The person pressed to read how to get hanji, and that text stands under the heading. The level Web asks that a bar of the page does not hide what has the focus (WCAG 2.2, 2.4.11), and the page keeps the same for the heading.

Rejected: a heading that is only inside the window. It can stand at the lower edge, with nothing of its section in view.

### The page goes to the heading without an animation

It does so for each person, whatever the device asks for with `prefers-reduced-motion`.

Reason: the level Web asks to remove each motion that is not essential for a person who asks for reduced motion, and WCAG 2.2 asks that a motion that a press starts can be turned off (2.3.3, level AAA). The page says the same without the motion.

Rejected: a page that glides to the heading for each person who did not ask for reduced motion.

### A press of the button leaves the focus and the page where they are

The button keeps the focus after a press with the keyboard, and the page stays scrolled to the same place, whether the commands were copied or selected.

Reason: the level Screen asks that a change of state moves only what the person asked to move, and the person asked for a copy. The level Web asks that the focus of the keyboard is visible (WCAG 2.2, 2.4.7), and WCAG asks for an order of the focus that keeps the page operable (2.4.3): a press that drops the focus leaves the person without a place on the page.

Rejected: a page that puts the focus on the commands that it selected, or scrolls to them.

### The selection holds the text that the button copies

After a refused copy the selection holds the five commands without a break after the last one.

Reason: the level Screen asks that the recovery from a failure can be carried through to its end. The person copies the selection by hand, and is to get in the terminal what the button would have given: the last command waits for Enter.

Rejected: a selection of the whole block, which can bring a break after the last command.

### A screen reader is told the result of a press and not the way back

It is told `Copied` or `Selected`, after each press again. When the button says `Copy` again, it is told nothing.

Reason: WCAG 2.2 asks that a status message reaches a screen reader without the focus (4.1.3), and calls a status message what tells the result of an action, that something is waiting or going on, or an error. `Copied` and `Selected` tell a result. The return to `Copy` tells none of these.

Rejected: a button that is a live region itself, which tells each of its words.

### The page holds at 320 pixels and in both appearances

It does not scroll sideways at 320 pixels, and the contrast of each text is at least 4.5 to 1 in both appearances. For a link and for the button the contrast holds at rest, under the pointer, with the focus and while they are held pressed.

Reason: the reason for the width and for the ratio was not recorded. The ratio holds in each of these states because WCAG 2.2 asks for it of each text and names no state that is free of it but an inactive one (1.4.3), and the level Screen asks for each state to be looked at.

Rejected: the contrast at rest and under the pointer alone, which lets the text of a link fade while a person who uses the keyboard stands on it.

### Each thing to press is at least 44 by 44 pixels at each width

Reason: a phone 390 pixels wide and a tablet 768 pixels wide are pressed with a finger as a window 320 pixels wide is. 44 by 44 is the size of WCAG 2.2 at the level AAA (2.5.5), and the token `size-button` has it.

Rejected: the size at 320 pixels alone, which lets a link be smaller on most phones. 24 by 24, the size of the level AA (2.5.8).

## Details that the documents settled

### The commands make the certificate, and the page says so

The block holds `pnpm run bundle --make-certificate` before `pnpm run bundle`, and the text under it says that the certificate is made once and stays in the keychain of the Mac.

Reason: without the certificate the last command ends with an error on each Mac that never built hanji, so the commands would not build `Hanji.app`. The command writes into the keychain of a person, who reads that beside it.

Rejected: the four commands alone, with the certificate left to the error of the build, which names `--make-certificate`. A build that makes the certificate by itself when it is missing, which changes `bundle/` and writes into a keychain without a word.

Cost: on a Mac that has the certificate, that command ends with an error, which says that the keychain holds it already. The next command builds.

### The needs are written, and a test holds them to the code

Reason: the page names six things in one sentence, and a sentence that a build puts together is harder to read in the source. When `package.json` asks for another Node, the test fails and names the page.

### The folder holds one file

The styles, the script, the icon and the two documents stand in `index.html`. The icon is also the icon of the document, so that a browser does not ask for `/favicon.ico`.

Reason: every host serves one file alike, and a page that is one file asks for nothing after it arrived.

Rejected: a file for each part, which a host can keep longer in a cache. The page has no second page that would use them again.

### Names

| Thing | Name | After |
| --- | --- | --- |
| The command | `landing:build`, in `package.json` and in `web/package.json` | `web:build`, `memory:compare` |
| The parts of the page: words, styles and icon | `web/landing/page.html`, `look.css` and `icon.png` | `web/drawing/`, `web/bindings/` |
| The folder to serve | `web/landing/out`, which git ignores | `web/out` |
| The script of the command | `web/build-landing.ts` | `web/build.ts` |
| What makes the text of the page from files and a drawing | `web/landing.ts` | |
| What draws the window from files and writes the page into a folder, for the command and for the tests | `web/writing-the-landing.ts` | `bundle/bundling.ts` beside `bundle/build.ts` |
| The script of the page | `web/copy-the-commands.ts` | |
| The files of `configuration/`, which the build and the tests read | `web/configuration-files.ts`, out of `web/files-of-a-test.ts` | |
| The module, started in Node, which the build and the tests call | `web/started-module.ts`, before `web/module-of-a-test.ts` | |
| The tests | `web/landing.test.ts` in Node, `web/landing-in-a-browser.test.ts` in Chromium | `web/built-files.test.ts`, `web/page.test.ts` |

The test "The needs and the programs that the build starts" runs the build of `bundle/` on the computer of the tests of `bundle/`, which starts no compiler and changes no keychain, and lists what it started. For that `web/package.json` names the package `hanji-bundle` of the workspace among those that only the tests need.

`landing:build` runs `build.ts` and then `build-landing.ts`. The folder does not stand in `web/out`, because `web/build.ts` empties that one and a test of `web-drawing` holds its list of files.

### Two frames hold the two documents

Each document stands in the `srcdoc` of a frame, as `drawings` gave it. A media query of the appearance hides one of the two. The frame has the 480 by 320 pixels of the example and is scaled by the width of its place, in CSS alone. It is `inert`, and the picture around it carries the role and the name.

Reason: the document has styles for `body` and `div`, which a frame keeps apart from those of the page. It needs no script, and the text in the page is the text of the module.

Rejected: a shadow tree that the text of the page declares. The parser drops the `body` of a document in it, and the styles of the document name `body`. A picture of the window as a file of pixels, which is blurred on some screens and has to be made in a browser.

### The build reads the values of the tokens from the text

It reads the two tables of colours and the table of sizes of `tokens.scm`, and the `:background` of the two tables of the terminals in `options.scm`, by their names, and ends with an error for a name that it does not find.

Reason: the spec `design-tokens` holds that each value of the tables of `tokens.scm` is written there and none is computed, so the text gives the value. The two colours of `options.scm` are written in the same way at the commit `ef7a155`, and no spec holds them to it.

Rejected: a second function of the module that gives the tokens. It would be a new promise of `web-drawing` for one page. The values written once more in the styles of the page, which go stale without a word.

### The sizes of the page are its own

The colours, the radius `radius-control` and the side `size-button` of the things to press are tokens. The sizes of the text of the page and the spaces between its sections are written in its styles.

Reason: the tokens hold two sizes of text, 12 and 13, and spaces of 2 to 8, for a dense window. A page to be read takes 16 pixels or more for its text.

### The icon of the page is a small file of its own

`web/landing/icon.png` is made from `bundle/icon.png` once, 84 pixels wide, with `sips`, and is kept in the repository.

Reason: the picture of the bundle has 855,697 bytes, and the small one 5,929. The build of the page then needs no program of macOS.

Cost: a new picture of the bundle needs a new small one. Nothing checks that.

### The script of the page loses its types in the build

`stripTypeScriptTypes` of `node:module` takes the types out of `web/copy-the-commands.ts`.

Reason: the script is checked and linted as the other files of `web/` are, and no package is added. Node 26.15.1 calls the function experimental and says so in a warning.

Rejected: a file of JavaScript, which the type check of `web/` does not read. A bundler, for one short file.

## How each scenario is shown

`pnpm run web:test` builds the module and the page, and then runs the tests. The tests in Node read the built file, or build a page from changed files into a temporary folder. The tests in Chromium open the built file from a server on the same computer, with `playwright-core`, as `web/page.test.ts` does.

| Scenario | How it is shown |
| --- | --- |
| "A folder from before", "Files that do not hold", "Something that the page takes is missing", "The words of the attributes", "The lines of the commands", "The needs and `package.json`", "The needs and the programs that the build starts", "The page and the README", "The files of the repository", "A changed file", "Another value in the files", "A colour in the sources", "The styles of a selection", "The icons", "The fonts", "The built page" | A test in Node. For "Another value in the files" the built page is also opened in Chromium |
| "A checkout that was never built" | A run of the command in a new clone with its packages, by hand, once before the unit is filed. A test cannot show it, since `web:test` builds before it tests |
| "A module from older sources", "A module that cannot be built" | Two runs of the command in the same clone, each after a change of a source of the module, by hand, once before the unit is filed. A test would change the sources of the checkout that it runs in |
| "A Mac that never built hanji" | The five commands by hand on a Mac, or for a user of a Mac, without the certificate, before the unit is filed. A test cannot show it: it changes a keychain, asks the network and takes minutes |
| "A Mac that built hanji before" | The five commands by hand on a Mac with the certificate. `bundle/certificate.test.ts` shows the part of the certificate |
| Each other scenario | A test in Chromium |

The runs by hand of "A checkout that was never built", "A module from older sources" and "A module that cannot be built" were made in a new clone, and each came out as its scenario says. The first three commands of the page were entered for that clone and ended without an error. The two that touch the keychain or sign were not run.

No workflow of the repository runs these tests. They run on the computer of the person who changes the page.

## The questions of the design levels

This unit touches the levels code, architecture, screen, web, layout and content. It adds no entry to the catalogue: the page is no part of the window, and the parts of the window in it are those of the drawing.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear, and are those with different reasons to change apart? | `landing.ts` takes files and a drawing and gives a text. `build-landing.ts` reads and writes. The words, the styles and the script are a file each | "A changed file", "A folder from before" |
| Code | Are external values kept apart from internal assumptions? | The texts of `configuration/` are the one input. A name that is missing ends the build | "Something that the page takes is missing" |
| Code | Does it hold on the combined path? | The tests open the file that the command wrote | "The words of the built page", "The two appearances" |
| Architecture | Who owns the data and the rules? | `configuration/` owns the colours and the example, the module the drawing, `package.json` and `bundle/` the needs of the build. The page repeats the needs, and a test holds them | "The needs and `package.json`", "The needs and the programs that the build starts", "The files of the repository" |
| Architecture | Do the dependencies point in the intended direction? | The page takes the module. Neither the module nor the app knows of the page | The tests of `web-drawing`, which do not change |
| Architecture | What is compatible? | Nothing that exists changes. `web/out` holds the same four files | The test of `web-drawing` "no built file names a folder of the person who built it" |
| Architecture | How far does a failure reach? | A build that fails, that of the module included, leaves the page from before | "Files that do not hold", "A module that cannot be built" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The page links to whole addresses, and the build fills in nothing that is missing | "Where the links lead", "Something that the page takes is missing" |
| Screen | What does the person decide? | Whether hanji is worth building. The page answers what it is, what it looks like and how to get it, in this order | "The words of the built page" |
| Screen | Do the state and the actions match? | The page has one state that changes, that of the button: at rest, copied and refused | "The word after a copy", "A second press", "The word after a refusal" |
| Screen | Does a change of state move only what was asked to move? | The button has one width for its three words. The outline of the focus takes no place. A press does not scroll the page | "Nothing moves" |
| Screen | Does a change hand over the input correctly? | A press of the button leaves the focus on it. A press of the main action brings the heading to the upper edge of the window | "A press with the keyboard", "A press of the main action" |
| Web | The window size, the input device, the way in and the settings of the person | One column that becomes two or three by the width of the page. Mouse, finger and keyboard do the same. One address. The appearance is followed, and a selection has the colours of the device. Nothing on the page moves by itself, and the page goes to the heading without an animation, so there is no motion to reduce | "The widths", "Through the page with Tab", "A press of the main action", "A change while the page is open", "The styles of a selection", "The frames after the press" |
| Web | Contrast, target and narrow width | 4.5 to 1 for a text, also with the focus and held pressed, and 3 to 1 for the outline of the focus, 44 by 44 pixels at each width, 320 pixels. A window of 1280 pixels that is enlarged to 400% has the width of 320 | "Each text and its ground", "The outline and its ground", "The things to press at three widths", "The widths" |
| Web | Is it usable without the upper layers? | The words and the window need no script | "Scripts off", "A host that refuses the script" |
| Web | Links and buttons | What goes to an address is a link, which opens in the tab of the page, and what copies is a `<button>`. One main action | "Where the links lead", "A press of each link", "What can be pressed or filled in" |
| Layout | What is the largest, and what comes next? | The statement, then the window. Every other text has the size of a heading of a section or of the body, and the commands are a little smaller than the body | A look at the page at 1440 and 390 pixels, in both appearances |
| Layout | Which edges and spaces? | The left edges of the head, the statement, the sections and the foot stand on one line. The spaces are 8, 16, 24, 32, 48, 64 and 96 pixels. A line of text is at most 80 letters wide | The same look |
| Layout | Where does it change with the width? | Where the content asks for it, at 600, 720 and 960 pixels of the page | "The widths" |
| Content | Which words does the page say? | Plain English sentences without praise, headings in sentence case, a link named by the place that it leads to, a button by its act, and its result in the word of the button | "The words of the built page", "The word after a copy" |

The contrast by calculation, light and dark, for the pairs that the page uses:

| Text | Ground | Light | Dark |
| --- | --- | --- | --- |
| `color-text-primary` | `color-background-panel` | 15.19 | 12.57 |
| `color-text-primary` | the `:background` of the terminals | 16.83 | 13.65 |
| `color-text-primary` | `color-background-hover` | 13.77 | 10.84 |
| `color-text-quiet` | `color-background-panel` | 6.67 | 7.03 |
| `color-text-quiet` | the `:background` of the terminals | 7.39 | 7.63 |
| the `:background` of the terminals, on the main action | `color-text-primary` | 16.83 | 13.65 |
| the same, under the pointer | `color-text-quiet` | 7.39 | 7.63 |

## Risks

- The first release makes the section on getting hanji wrong. The unit of that release changes the page.
- A page that is served stays as it was built. A change of a colour or of the example reaches it with the next build and the next upload.
- The scaling of the frames divides one length by another with `atan2` in CSS. A browser that does not know it shows the window at 480 pixels, cut at the edge of a narrow window.

## Not verified

Tried with Chromium without a window, on a page with the two frames alone: both appearances at 320 and 1280 pixels with scripts on and off, a change of the appearance while the page is open, the pointer over a row, Tab past the picture, and a policy for scripts without WebAssembly. Each came out as the spec says.

The built page was opened once in the WebKit that Playwright brings, at 1440 pixels in light and at 390 in dark. The window filled its place, the page did not scroll sideways, a refused copy selected the five commands and left the focus on the button, and at 390 pixels the main action brought the heading to the upper edge.

| What is not known | What shows it |
| --- | --- |
| Whether the page looks and works the same in Safari itself and in Firefox | A look at the built page in both |
| Whether Swift 6.2 is enough. An older version does not know the option. The trials of the unit `2026-12-24-a-terminal-for-agents` ran with 6.4.2 | A build on a Mac with Swift 6.2 |
| Whether the five commands build the app on a Mac that never built hanji | The scenario "A Mac that never built hanji" |
| Whether what `cargo`, `swiftc` and `pnpm install` start in their turn needs a program that the page does not name | The same scenario |
| Whether a screen reader reads each new word of a button that has the focus, also when it says `Copy` again. The scenarios read the live region alone | A press of the button with VoiceOver on |
| Whether the build of the page runs on Linux. Nothing in it needs macOS by a reading of `web/` | A run there |

## Domains

The domain `css` was searched for `light-dark()` and for the preference of the appearance, and the domain `swift` for the version of `-strict-memory-safety`. Neither was read whole.

## Scenario review

One run searched the 35 requirements and the 45 scenarios of the delta spec by reading alone. It returned 69 clauses, 15 of them not shown (4 with no scenario, 11 in part), and 5 behaviors that every scenario of their requirement passed.

A second run searched 17 requirements with 27 scenarios by reading alone: "The page has these words", "The headings of the page have three levels", "The page is in English on every device", "The page names what the build of the app needs", "The page asks nothing of the person", "Every link but the main action leads to the source", "The main action leads to the way to get hanji", "The window on the page is a picture with a name", "The page asks no host for anything", "The page is read whole with scripts off", "The button copies the commands", "Commands that cannot be copied are selected", "The button says what the press did", "A screen reader is told what the press did", "A press of the button moves nothing on the page", "Each text of the page can be read on its ground" and "Tab goes through the page in the order of reading". It returned 42 clauses, 8 of them not shown (1 with no scenario of its requirement, 7 in part), and 9 behaviors that every scenario of their requirement passed.

Between the two searches the page came to speak English, and the caption under the window came to say that the window of hanji is in Korean. The second run searched what that changed.

Ended: 2026-12-27T10:26:58Z
Ended: 2026-12-27T10:44:58Z

Cut:

The delta of the new spec `landing` was read against the shape and rewritten before the search. 22 requirements with 39 scenarios became 35 with 45. Nothing was taken out.

- Split: "The page has these words" (the levels of the headings went to "The headings of the page have three levels").
- Split: "The page names what the build of the app needs" (what the README says went to "The README says how to build the app as the page does", whose sentence was written).
- Split: "The page asks nothing of the person" and its scenario "What can be pressed or filled in" (the links went to "Every link but the main action leads to the source", with the scenario "Where the links lead").
- Split: "The window on the page is the drawing of the module" (that no module is held and started went to "The page shows its window without the module").
- Split: "The window on the page is one picture" into "The window on the page is a picture with a name" and "Nothing inside the window on the page can be used".
- Split: "The colours of the page are those of hanji" (the corners and the source of the values went to "The round corners of the page have the radius of hanji" and "The page takes its colours and its radius from the files").
- Split: "The page asks no host for anything" and its scenario "The fonts and the pictures" (the fonts went to "The texts of the page are in the fonts of the system").
- Split: "The button copies the commands" and two of its scenarios into that requirement, "Commands that cannot be copied are selected", "The button says what the press did", "A screen reader is told what the press did" and "A press of the button moves nothing on the page".
- Split: "The page is used with the keyboard alone" and its scenario "Through the page with Tab" into "Tab goes through the page in the order of reading" and "An outline shows what has the focus".
- Written: the scenario "The corners of the built page", which reads every round corner of the built page.
- Reworded: "The needs and the code" names `/usr/bin/codesign` for the need of macOS. "A host that forbids modules" also says that the text of the page does not hold the module. "The new words are told" names both words that the button says after a press.

Added:

The last 15 rows are those of the second search.

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A colour that the page takes from `options.scm` is missing | | "Something that the page takes is missing" names the `:background` of the terminals |
| No other words, in the attributes of the elements and of each `meta` | | "The words of the attributes" |
| The places of the table, such as that under the window | | "The place of the window" |
| The commands stand one a line | | "The lines of the commands" |
| A compiler of Swift from 6.2, the first that takes the option `-strict-memory-safety` | | The sentence claims the option and the version that the page names, and no longer that 6.2 is the first. "The needs and the programs that the build starts" shows both |
| The page names macOS, rustup and the compiler of Swift | | "The needs and the programs that the build starts" reads each in the sentence of the page |
| The window is one picture | | "What a screen reader is given" |
| Nothing inside the window answers to a press or to a drag | | "The pointer and the keyboard over the picture" |
| The page follows a change from dark to light | | "A change while the page is open" |
| The colour of the outline of the focus, and the colours under the pointer | | "The colours of the built page" |
| The radius of each round corner comes from the files | | "Another value in the files" |
| The texts are in the fonts of the system | | A sentence says what a font of the system is. "The fonts" reads each family that the styles name |
| A second press within the 2 seconds is told | | "A second press is told" |
| The contrast of `복사했어요` and of `골라 뒀어요` | | "Each text and its ground" |
| The build writes the drawing of a module that was built from older sources | "`pnpm run landing:build` builds the module of `web/` from the sources of the checkout before it draws the window, whatever `web/out` held", in the new requirement "The build of the page builds the module before it draws" | "A module from older sources" |
| A module that cannot be built leaves the folder empty | "When the module of `web/` cannot be built, ... the build of the page ends with an error", and "The folder keeps what it held" | "A module that cannot be built" |
| The build starts a program that the page does not name, such as `git` | "each program that the build starts and that neither macOS nor another need of the page brings" | "The needs and the programs that the build starts". The page and the README name Git |
| A link or the button is smaller than 44 by 44 pixels in a window 390 or 768 pixels wide | "In a window 320 pixels wide and in each wider one, each link and each button of the page is at least 44 pixels wide and 44 pixels high" | "The things to press at three widths" |
| The outline of the focus can hardly be told from its ground | "The contrast of the outline of the focus against the ground behind it, as WCAG 2 defines it, is 3 to 1 or more in both appearances, without rounding", in the new requirement "The outline of the focus stands out from its ground" | "The outline and its ground" |
| The first words of each of the three blocks are a heading of the third level | | "The headings" gives the words of the three |
| The page names each program that the build starts, those that `cargo` starts in turn among them | | The sentence claims each program that the files of `bundle/` start, and no longer each that the build starts. "The needs and the programs that the build starts" shows them |
| The page asks for nothing under the pointer, while it is left open and while it is left | | "What the browser asks for" |
| The button is shown only where scripts run, and not where a policy of the host refuses the script | | "A host that refuses the script" |
| The commands are copied in their order | | "The commands are copied" gives the five in their order |
| A press while the button says `Selected`, and one after it says `Copy` again, is told | | "A second press is told" and "A press after the button says `Copy` again" |
| A link to the source opens in a new tab or window | "A press of a link opens its address in the tab in which the page stands, and the page sets no target for a link", in the new requirement "Each link opens in the tab of the page" | "A press of each link" |
| A press of the main action scrolls only until the heading stands at the lower edge of the window | "A press of `See how to get hanji` brings the heading `How to get hanji` to the upper edge of the window, under no other thing of the page", and "When the page ends before the heading reaches that edge, the press scrolls the page to its end" | "A press of the main action" and "The page ends before the heading is at the upper edge" |
| The page glides to the heading, also where reduced motion is asked for | "After a press of `See how to get hanji` the page stands at its new place at once, whatever the device asks for with `prefers-reduced-motion`", in the new requirement "The page goes to the way to get hanji without an animation" | "The frames after the press" |
| A press of `Copy` with the keyboard takes the focus off the button | "The button that has the focus keeps it when it is pressed with the keyboard, whether the commands were copied or selected", in the new requirement "The button keeps the focus after a press" | "A press with the keyboard" |
| After a refused copy the selection reaches past the last command | "The selection holds the text that the button copies, without a break after the last command" | "The clipboard is refused" |
| A screen reader is told the word `Copy` when the button says it again | "When the button says `Copy` again after a press, a screen reader is told nothing", in the new requirement "A screen reader is not told that the button says `Copy` again" | "The word goes back" |
| A press of the button scrolls the page | "No press of the button changes ... the place to which the page is scrolled" | "Nothing moves" |
| The text of a link or of the button has a contrast below 4.5 while that has the focus or is held pressed | "for the text of a link or of the button also while that has the focus and while it is held pressed" | "Each text and its ground" |
| The selected commands can hardly be read on the ground of the selection | "The styles of the page set nothing for what is selected, so that a selection has the colours of the device", in the new requirement "The page leaves the colours of a selection to the device". "The colours of the page are those of hanji" leaves out what is selected | "The styles of a selection" |

Asked:

- none

Dropped:

- The clause that the page holds no sign-in, of "The page asks nothing of the person": "Where the links lead" shows that no link leads to one. The second search returned it again, for a sign-in that is a link.
- The clause that some words of the table are a link, a button or a heading of a section, of "The page has these words", by the second search: "Where the links lead", "What can be pressed or filled in" and "The headings" show it.

Not searched: the requirements "The build of the page builds the module before it draws" and "The outline of the focus stands out from its ground", the scenario "The needs and `package.json`", which with "The needs and the programs that the build starts" took the place of "The needs and the code", and each sentence and scenario that the table names.

Not searched after the second search: the requirements "Each link opens in the tab of the page", "The page goes to the way to get hanji without an animation", "The page leaves the colours of a selection to the device", "A screen reader is not told that the button says `Copy` again" and "The button keeps the focus after a press", and each sentence and scenario that the last 15 rows of the table name.
