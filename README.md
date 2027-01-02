# hanji

A terminal for coding agents on macOS and Windows: one window with tabs, each tab an agent with a shell beside it, and a list of the agents at the left.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Checks

```sh
pnpm install
pnpm run specs:check
pnpm run comments:check
```

## Installing

A release holds a package for macOS and an installer for Windows. Who wants to build hanji from the source on a Mac finds the way in [Building the app](#building-the-app).

### On a Mac

hanji runs on macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor. This address gives the newest package:

<https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.pkg>

This command, run in a terminal in the folder of the downloaded file, prints its checksum. `SHA256SUMS` of the [release](https://github.com/Pleand-inc/hanji/releases/latest) holds the one to compare it with.

```sh
shasum -a 256 hanji-setup.pkg
```

The package carries no signature of Apple and was not checked by Apple, so macOS does not open it when you open it for the first time after the download. Open it in this way:

1. Open the package once, and close the warning.
2. In the system settings, open `Privacy & Security` (`개인정보 보호 및 보안`) and press `Open Anyway` (`그래도 열기`). The button is there for about an hour after the first try.
3. Press `Open` (`열기`) in the warning that comes again.

The package puts `Hanji.app` into `/Applications` and asks for the password of an administrator.

If you built hanji on this Mac before, macOS asks once more for each permission that you gave to your build, because the releases are signed with another certificate than your build. A newer package does not have macOS ask again.

### A newer version on a Mac

This command installs the newest version, without a page of an installer and without the password of an administrator. hanji has it from 0.7.0 on:

```sh
/Applications/Hanji.app/Contents/MacOS/hanji-app update
```

With a version after it, such as `0.8.0`, it installs that one, also a lower one.

Or open the package of the newer version. Each downloaded package carries no signature of Apple, so each one is opened through the system settings as the first one was.

hanji and the programs of its tabs go on meanwhile. Quit hanji and open it again: the new version runs then, with the same tabs.

After an installation that broke off, hanji can be missing from `/Applications`. Open the package again, and it puts hanji there.

### On Windows

hanji runs on Windows 11 on an x86_64 processor. This address gives the newest installer:

<https://github.com/Pleand-inc/hanji/releases/latest/download/hanji-setup.exe>

This command, run in PowerShell in the folder of the downloaded file, prints its checksum. `SHA256SUMS` of the [release](https://github.com/Pleand-inc/hanji/releases/latest) holds the one to compare it with.

```powershell
(Get-FileHash hanji-setup.exe).Hash.ToLower()
```

The installer carries no signature, so Windows shows a warning when it is started for the first time after the download: `Windows protected your PC`, in Korean `Windows의 PC 보호`. Press `More info` (`추가 정보`) and then `Run anyway` (`실행`). Where Smart App Control is on, Windows does not start the installer.

The installer puts hanji into `%LOCALAPPDATA%\Programs\hanji` for the user who runs it, and an entry `hanji` into the start menu.

### A newer version on Windows

This command, run in PowerShell, installs the newest version, without a page of the installer. hanji has it from 0.7.0 on:

```powershell
& "$env:LOCALAPPDATA\Programs\hanji\hanji-app.exe" update
```

With a version after it, such as `0.8.0`, it installs that one, also a lower one.

Or run the installer of the newer version.

The tabs that run go on in the holder of the version before, which is the program that keeps them. The holder of the new version runs after you signed out of Windows and in again. Until then hanji shows one of these:

- The tabs, with the notice `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` at each start.
- When the new version does not speak the protocol of the holder of before, `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` in the place of the terminals.

Neither text tells of a failed update, and signing out and in ends both.

### Removing hanji on Windows

Remove hanji among the installed apps in the settings of Windows. The programs of the open tabs end then. Two folders stay: `%LOCALAPPDATA%\hanji` with the tabs and the logs, and `%APPDATA%\hanji` with the configuration.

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

## The list of the agents

The list at the left has one row for each tab, with the name of the tab and a mark for what its agent does. A row whose agent waits for you says so in words under its name, in the color of its mark, and every other row shows no words of its state. So the rows with words are the ones to go to.

| Mark | Words under the name | The agent |
| --- | --- | --- |
| `◆` | `허락 필요` | waits for a permission |
| `◆` | `답변 필요` | waits for an answer to a question |
| `◆` | `로그인 필요` | waits for a sign-in |
| `◆` | `확인 필요` | waits, and does not say for what |
| `✕` | `오류` | stopped at an error |
| `✓` | `완료` | is done, and you have not looked at its tab yet |
| a sign that turns | none | works |
| `○` | none | rests, or is done and you looked at its tab |
| `■` | none | ended, and Enter in its terminal starts it again |
| `□` | none | has not started again since a restart of the computer or a crash, and starts when you show its tab |

`cmd+shift+u` shows the next tab whose row has `◆`, `✕` or `✓`, from the shown tab down and then from the first one on. The command palette has it as `확인할 다음 탭`. While a tab other than the shown one has one of these marks, the line `→ 확인할 탭` over `설정` counts those tabs, also the ones whose rows are scrolled out of sight, and a press on it does the same as the key.

## Shaping hanji with lines

The folder of the configuration is `~/.config/hanji` on macOS and `%APPDATA%\hanji` on Windows. Its file `hanjirc` holds one thing a line. A saved file is in force within 2 seconds.

```
# my terminal
set font-size 15
set window-padding-x 12
set font-families Hack "Apple SD Gothic Neo"
set color-background-shown #d2e3ff #24344f
set size-row 54
set terminal-background #fffdf7 #1f1c17
set relay relay.example.org
bind cmd+k new-tab
unbind cmd+o
look paper
```

`set` gives a value to an option, to a colour or a size of the window, or to a colour of the terminals. Of two colours the first is for the light appearance and the second for the dark one. `look paper` reads `looks/paper` in that folder, a file of `set` lines for colours and sizes that a person can pass on to another.

`set window-padding-x` takes the points that stay free at the left and at the right of each terminal, from 0 to 100. It is 8 at first.

`set relay` names the host of the relay, over which computers with hanji reach each other, alone or with `wss://` before it. It takes no path and no port. `set relay off` names none. In Scheme the option is `:relay`, and `#f` is none. "Connecting two computers" says what to do with it.

Two commands help to write a line. `hanji` stands in them for the program `Contents/MacOS/hanji-app` inside `Hanji.app`, and for `hanji-app.exe` on Windows:

| Command | What it does |
| --- | --- |
| `hanji lines` | Prints each thing that a line may set, as a line with the value of the default configuration |
| `hanji check` | Prints the place and the reason of each line that would be left out, up to 100 of them, and ends with 1 when there is one |

Take from the output of `hanji lines` the lines that you change, and not the whole of it: a line that is saved keeps its value when a later version of hanji ships another. A file that holds every line sets every colour. In a file that sets `color-background-panel` and not every colour of the settings, the settings take the colour of the panel for `color-background-page`, for `color-background-raised`, which their groups have, and for `color-background-track`, and that of `color-background-shown` for `color-background-thumb`. A colour of these four that has a line of its own keeps it.

A line that cannot be applied is left out and told in the window, and the other lines are applied. A thing is set once: a line that sets what a Scheme file sets is left out too. Functions, parts of the window and commands are written in Scheme, in `init.scm` of the same folder.

### A quick terminal at one key

The quick terminal is a second window of hanji with one shell at an edge of the screen. One key shows it, and the same key hides it. The shell starts in the home folder and lives on while the window is hidden.

```
bind global:ctrl+opt+enter toggle-quick-terminal
set quick-terminal-position bottom
set quick-terminal-size 30%
set quick-terminal-autohide off
```

hanji ships no key for the quick terminal. How a key gets it from every app is another thing on each system.

On Windows a line with `global:` before the key makes hanji take the key from every app while hanji runs. It works with the command `toggle-quick-terminal` alone. When another program holds the key, the main window says so.

On a Mac hanji offers the service `hanji 빠른 터미널 열기`, and macOS holds its key. Open hanji once. Then, in `시스템 설정` → `키보드` → `키보드 단축키…` → `서비스` → `일반`, double-click `없음` beside the name of the service and press the key:

- Take a key with `⌘` or `⌃`, or a function key. A key whose only other key is `⌥` types a character in many apps.
- The key works in each app that has the menu `서비스`. An app without it keeps the key.
- hanji cannot tell when another app uses the same key.

A line with `global:` works on a Mac while a window of hanji has the keyboard, and the main window tells where the key is set until the service has one.

Without `global:`, as in `bind ctrl+opt+enter toggle-quick-terminal`, the key works on both systems while a window of hanji has the keyboard, and other apps keep it.

| Option | Values | What it does |
| --- | --- | --- |
| `quick-terminal-position` | `top`, `bottom`, `left` or `right`; `top` at first | The edge of the screen at which the quick terminal stands |
| `quick-terminal-size` | `10%` to `100%`; `40%` at first | The share of the height that it takes at the top and at the bottom, and of the width at the left and at the right |
| `quick-terminal-autohide` | `on` or `off`; `on` at first | Whether it hides when another window gets the keyboard |

Another edge or another size holds from the next time that the quick terminal is shown.

## Keys of a text field

Each text field of hanji takes these keys: the name of a tab, the find bar, the command palette, and the fields for the name of an organization and for a code. They do so also when your files bind the same key to a command.

| What the key does | On a Mac | On Windows |
| --- | --- | --- |
| Selects the whole text | `⌘A` | `Ctrl+A` |
| Copies, cuts, pastes | `⌘C`, `⌘X`, `⌘V` | `Ctrl+C`, `Ctrl+X`, `Ctrl+V` |
| Takes back the last change, up to 50 of them | `⌘Z` | `Ctrl+Z` |
| Does again what was taken back | `⇧⌘Z` | `Ctrl+Y` |
| Moves by a word | `⌥←`, `⌥→` | `Ctrl+←`, `Ctrl+→` |
| Moves to the start or the end of the text | `⌘←`, `⌘→`, `Home`, `End` | `Home`, `End` |
| Deletes by a word | `⌥` with Backspace or Delete | `Ctrl` with Backspace or Delete |
| Deletes up to the start or the end of the text | `⌘` with Backspace or Delete | `Ctrl+Shift` with Backspace or Delete |

Shift with a key that moves the cursor selects what the cursor passes. Letters that you type one after another are one change, and so are characters and words that you delete one after another. Enter does what the field is for, such as keeping the name or running the chosen command, and Escape closes the field without it.

In a terminal the keys with `Ctrl` go to its program, and `Ctrl+Shift+C` and `Ctrl+Shift+V` copy and paste on Windows, as they do in a field.

## Connecting two computers

The window can show the tabs of another computer with hanji, a Mac or a computer with Windows. Both connect to one relay, and hanji ships without the name of one.

1. Write the same line into `~/.config/hanji/hanjirc` on a Mac and into `%APPDATA%\hanji\hanjirc` on Windows, on each of the two computers. Computers that name two different relays do not reach each other.

   ```
   set relay relay.example.org
   ```

2. Open `컴퓨터 선택` from the menu. Its part `이 컴퓨터의 연결 설정` begins with `중계 서버 relay.example.org`, the relay that this computer uses.
3. On one computer press `내 기기 만들기`, then `기기 추가`, which shows a code. On the other press `코드 입력` and enter the code. Compare the digits that both show, and confirm on each: with Touch ID or the password on a Mac, with Windows Hello on Windows.
4. On the computer that is to be opened, press `켜기` beside `다른 기기에서 열기가 꺼져 있어요`.
5. On the other one, choose that computer in the list.

A code works between two computers with hanji 0.7.0 or later, or between two with a version before it. When one of them is older, the computer with the newer one says to compare the versions.

While no relay is named, no connection is begun, and a press that needs one, such as `기기 추가` or `켜기`, shows this notice alone:

> 중계 서버가 정해져 있지 않아서 다른 컴퓨터와 연결할 수 없어요. ~/.config/hanji/hanjirc에 set relay relay.example.org처럼 중계 서버 주소를 적어 주세요

On Windows the notice names `%APPDATA%\hanji\hanjirc`. The connection settings of this computer begin with the same text while other devices may open it, and while a device that was removed on it is not yet known to the others.

`set relay off` takes the relay away and cuts what goes over it, and so does deleting the line from a file that is still there and loads. The default configuration does not: hanji goes on with the relay that your last configuration named, also after you deleted the only file of the configuration.

### The same with commands

`hanji device` does steps 3 and 4 from a shell, while hanji is open on the computer on which it runs. `hanji` stands for the program that "Shaping hanji with lines" names.

On the one computer:

```sh
hanji device group add
hanji device access on
hanji device add
```

The last command prints a code and the line to type on the other computer, and waits for it:

```sh
hanji device join 4821 7301 9426
```

Each act that needs a confirmation asks at the screen of its computer, once: making the group, opening the computer and adding a device on the one, joining on the other. The question ends with `hanji 명령이 요청했어요`, and on Windows the window of hanji shows these words while Windows asks. There a computer without keys gets them first, and Windows asks once or twice more for that.

| Command | What it does |
| --- | --- |
| `hanji device list` | Prints the computer with its digits and whether other devices can open it, and each of its groups with its identity and its members |
| `hanji device group add` | Makes `내 기기` and prints the identity of the group, which the person who runs the relay adds to its list |
| `hanji device add` | Prints a code for one device, waits until it joined, and prints its name and digits on the way |
| `hanji device join <code>` | Joins the group of the code and turns `다른 기기에서 열기` on. With `--closed` it leaves that off. A code of an organization changes nothing of it, and on a computer that has `내 기기` it takes the option `--organization` |
| `hanji device access on` | Turns `다른 기기에서 열기` on |
| `hanji device access off` | Turns `다른 기기에서 열기` off, without a question |
| `hanji device reset --lose-groups` | Makes the connection settings of the computer anew. The computer leaves its groups by that, which cannot be undone |

A command ends with 0 when it did what it was asked, with 1 when it did not and says why, and with 2 when it was called wrongly. After a question that nobody confirmed, no command asks another one for 5 minutes, or until you open `컴퓨터 선택` in the window. Ctrl+C takes back the code that `add` or `join` works with.

### What differs on Windows

- The computer needs a TPM, a chip that holds keys, and a PIN of Windows Hello, which is made in the settings of Windows under the sign-in options. Without them hanji connects to no other computer.
- The window of Windows Hello says neither what is confirmed nor for which device. The window of hanji says it while Windows asks: `Windows의 확인 창에 답해 주세요`, with the act and the device after it. Confirm nothing that hanji does not name.
- While `다른 기기에서 열기` is on, hanji starts at the sign-in without a window, so that the computer can be opened after a restart. The startup apps in the settings of Windows list it, and you can turn it off there.
- When the PIN of Windows Hello is made anew, hanji can lose the key with which it asks you. It then says that the keys can be used no more, and `연결 설정 새로 하기` makes new ones. The computer leaves its groups by that and is added again.
- After an update from a version before 0.6.0, sign out of Windows once. Until then the older holder runs on, and it connects to no other computer.
- Removing hanji does not take the computer out of its groups. Remove it from the devices first, when it is not to be opened any more.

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

`THIRD-PARTY-NOTICES.txt` holds the licences of the libraries that the programs link. On Windows it is in `%LOCALAPPDATA%\Programs\hanji`, the folder of the installed programs, and on a Mac in `Contents/Resources` of `Hanji.app`.
