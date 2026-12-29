# hanji

A terminal for coding agents on macOS: one window with tabs, each tab an agent with a shell beside it, and a list of the agents at the left.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Checks

```sh
pnpm install
pnpm run specs:check
pnpm run comments:check
```

## Building the app

The build needs macOS, Git, Node 26, pnpm, rustup and a compiler for Swift 6.2 or later. rustup reads `bundle/rust-toolchain.toml` and brings the libraries of both processors.

```sh
git clone --recursive https://github.com/Pleand-inc/hanji.git
cd hanji
pnpm install
pnpm run bundle --make-certificate
pnpm run bundle
```

`pnpm run bundle --make-certificate` makes the certificate that signs the app and puts it into the keychain of the Mac, where it stays. It is made only once: on a Mac that has it, this command ends with an error that says so, and the next command builds.

The last command writes `Hanji.app` into `target/bundle`. The one bundle runs on macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor.

## Shaping hanji with lines

The folder of the configuration is `~/.config/hanji` on macOS and `%APPDATA%\hanji` on Windows. Its file `hanjirc` holds one thing a line. A saved file is in force within 2 seconds.

```
# my terminal
set font-size 15
set font-families Hack "Apple SD Gothic Neo"
set color-background-shown #d2e3ff #24344f
set size-row 54
set terminal-background #fffdf7 #1f1c17
bind cmd+k new-tab
unbind cmd+o
look paper
```

`set` gives a value to an option, to a colour or a size of the window, or to a colour of the terminals. Of two colours the first is for the light appearance and the second for the dark one. `look paper` reads `looks/paper` in that folder, a file of `set` lines for colours and sizes that a person can pass on to another.

Two commands help to write a line. `hanji` stands in them for the program `Contents/MacOS/hanji-app` inside `Hanji.app`, and for `hanji-app.exe` on Windows:

| Command | What it does |
| --- | --- |
| `hanji lines` | Prints each thing that a line may set, as a line with the value of the default configuration |
| `hanji check` | Prints the place and the reason of each line that would be left out, up to 100 of them, and ends with 1 when there is one |

Take from the output of `hanji lines` the lines that you change, and not the whole of it: a line that is saved keeps its value when a later version of hanji ships another. A file that holds every line sets every colour, `color-background-raised` among them. The groups of the settings, which have that colour, then keep it when you change `color-background-panel`. In a file without a line for `color-background-raised` they have the colour that you give the panel.

A line that cannot be applied is left out and told in the window, and the other lines are applied. A thing is set once: a line that sets what a Scheme file sets is left out too. Functions, parts of the window and commands are written in Scheme, in `init.scm` of the same folder.

### A quick terminal at one key

The quick terminal is a second window of hanji with one shell at an edge of the screen. One key shows it, and the same key hides it. The shell starts in the home folder and lives on while the window is hidden.

```
bind global:ctrl+opt+enter toggle-quick-terminal
set quick-terminal-position bottom
set quick-terminal-size 30%
set quick-terminal-autohide off
```

`global:` before a key makes hanji take the key from every app while hanji runs. It works with the command `toggle-quick-terminal` alone. Without it, as in `bind ctrl+opt+enter toggle-quick-terminal`, the key works while a window of hanji has the keyboard, and other apps keep it. hanji ships no key for the quick terminal.

On a Mac hanji takes no key from other apps yet. A key with `global:` works there only while a window of hanji has the keyboard, and the main window tells that the key cannot open the quick terminal. Write the key without `global:` on a Mac, and the notice does not come. On Windows the key works in every app. When another program holds it, the main window says so.

| Option | Values | What it does |
| --- | --- | --- |
| `quick-terminal-position` | `top`, `bottom`, `left` or `right`; `top` at first | The edge of the screen at which the quick terminal stands |
| `quick-terminal-size` | `10%` to `100%`; `40%` at first | The share of the height that it takes at the top and at the bottom, and of the width at the left and at the right |
| `quick-terminal-autohide` | `on` or `off`; `on` at first | Whether it hides when another window gets the keyboard |

Another edge or another size holds from the next time that the quick terminal is shown.

## The drawings outside the app

`hanji draw` writes an example of the window as a document. This command writes a module for WebAssembly into `web/out`, with its JavaScript and its types, that draws the same documents in Node and in a browser.

```sh
pnpm run web:build
```

It needs rustup, which reads `web/rust-toolchain.toml` and brings the target for WebAssembly.

`drawings` takes the names and the texts of the files of `configuration/`, or of a changed copy of them, and gives each example, light and dark:

```js
import { drawings, initSync } from "./web/out/drawing.js";

initSync({ module: bytes });
const [{ name, light, dark }] = drawings(names, texts);
```

`pnpm run web:test` builds the module and tests it. One of the tests opens a page in Chromium, which `pnpm --filter hanji-web exec playwright-core install chromium-headless-shell` brings. The type check and the lint of `web/` read the types that the build wrote.

## A text from another program

A program of the same user gives a text to the agent of a session with this command. The text arrives as a paste, and Enter follows it.

```sh
echo "The title is too long." | "$HANJI_HOLDER" send-text --session 5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98
```

`HANJI_HOLDER` is in the environment of each agent terminal, with the path of the program `hanji-holder`. A hook of the agent hands it, with the session, to a program that runs elsewhere on the computer.

The command ends with 0 when hanji took the text, and with 1 otherwise. The last word of its error line then names the reason. After `agent-blocked`, the agent waits for the person, and the text can be sent again later. After `answer-missing`, the agent may have got the text. The requirement "`hanji-holder send-text` names why a text was not sent" of the spec `holder` leads to the other names.

## The memory beside Ghostty and herdr

hanji does the work of a terminal and of a holder of tabs. This command compares its memory with that of Ghostty and herdr, which do the same work together, and the memory of `hanji-app` and `hanji-holder` with that of herdr alone.

```sh
pnpm run memory:compare
```

It reads the footprint of each running program three times within 20 seconds and takes the largest. It starts, stops and asks none of them. It ends with 0 when hanji takes less in both comparisons, with 1 when it does not, and with 2 when it could not compare.

The comparison holds for one state, which a person reaches first:

1. Quit each Ghostty, end each session of herdr, and move `~/.config/hanji` to another place, so that hanji runs with the configuration that it ships.
2. Open hanji without a tab from before. Open 11 tabs, and no drawer.
3. Open Ghostty with one window and one tab, and give the window the size of that of hanji, on the same screen. Start one session of herdr in it, and open 11 tabs there.
4. In each of the 22 tabs, show the same recording, with the path of this repository in place of `/Users/person/hanji`:

   ```sh
   cat /Users/person/hanji/crates/hanji-engine-reference/recordings/claude-code-main-120x40.output
   ```

5. Leave both windows visible, each with one tab shown, and touch neither for 60 seconds.
6. Run the command in Terminal, the app of macOS, so that no tab of the state changes.

These processes run in that state. The command names a program of which another number runs, and compares nothing.

| Program | Processes |
| --- | --- |
| hanji | 1 |
| hanji-app | 1 |
| hanji-holder | 1 |
| Ghostty | 1 |
| herdr | 2 |

## Documents that the design cites

The design and the specs of a unit cite files such as `pty/limits.md` and `terminal-emulation/parser.md`. They are notes of the team that are kept outside this repository.

## Licence

Apache-2.0, in `LICENSE`. The seeds in `crates/hanji-engine/fuzz/seeds` come from Ghostty and keep its MIT licence beside them.
