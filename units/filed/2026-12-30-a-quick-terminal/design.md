# Design: a quick terminal

## Context

What is there today, by a reading of the code:

| Part | Today | Where |
| --- | --- | --- |
| The window of macOS | `Desk` makes one `NSWindow`, starts one `hanji-app` beside it and talks with it over a pipe. A window counts as active only while the app is the active one | `swift/hanji/Sources/Desk.swift` (`isInFront`), `AppProgram.swift`, `Talk.swift` |
| The window of Windows | `serve_the_window` makes one window and one `Desk`, and closing the window ends the program | `crates/hanji-window/src/windows.rs`, `windows/desk.rs` |
| The messages between the two | No message says for which window it is | `crates/hanji-configuration/src/pipe/order.rs`, `pipe/told.rs` |
| What decides what a window shows | `Session`, one for each `hanji-app`: the tabs, the find bar, the settings, the focus | `crates/hanji-app/src/session.rs` |
| The shell of a drawer | `Plan::open_the_drawer` starts it, and `Tabs::start` looks a terminal up among the tabs | `crates/hanji-holder/src/tabs/requests.rs`, `tabs/commands.rs` (`shell_in`), `tabs/tab.rs` |
| What a handover carries | The written tabs, with a form for each version before | `crates/hanji-holder/src/tabs/handing_on.rs` |
| A line `bind` | It is read into a key and a command, and a key into modifiers and a sign or a named key | `crates/hanji-configuration/src/lines/meaning/keys.rs`, `keys.rs` (`Combination`) |

A sentence below that starts with "By the domain" rests on the domain documents that the last section names. A sentence that starts with "Reading:" is a conclusion that no run showed.

## The names

| Setting | In a line | In Scheme | Default |
| --- | --- | --- | --- |
| The key | `bind global:<key> toggle-quick-terminal` | `(bind-key "global:<key>" 'toggle-quick-terminal)` | None |
| The edge | `quick-terminal-position` | `:quick-terminal-position` | `top` |
| The size | `quick-terminal-size` | `:quick-terminal-size` | `40%` |
| Hiding without the keyboard | `quick-terminal-autohide` | `:quick-terminal-autohide` | `on` |

By the domain, `global:` before a key and these three names are those of another terminal, so a person who comes from it writes the same words. The values of the edge are the same too.

| Default | What other terminals do, by the domain and by the documents of one for Windows | What was taken |
| --- | --- | --- |
| The edge | Two of macOS and the one of Windows open at the top | `top` |
| The size | 400 points, 25 lines, and half of the screen | 40 percent of the free height: 400 points where 1,000 are free, and the share of the drawer of hanji |
| Hiding without the keyboard | One hides on macOS, one stays | `on` |

The reason for `on`: the window lies over what the person works in. Without hiding, a click beside it leaves it in the way.

## Decisions

### The window program holds the key and a second window

The window program takes the key from the system and owns the quick terminal. `hanji-app` reads the configuration and orders which keys, which edge, which size and whether it hides.

Reason: only a program with a window and a loop of events can take the key without a permission, and on both systems that is the window program already. It answers a press without asking `hanji-app`, so a command that runs in the main window holds no press up.

Rejected: a program of its own for the key and the window. On Windows the program that got the key would be another one than the program whose window has to come to the front, and on macOS it would be a second app beside hanji.

### The quick terminal has a `hanji-app` of its own

The first press starts a second `hanji-app`, with an argument that says that its window is the quick terminal. It attaches to the holder as one more viewer and reads the same configuration. It lives until hanji ends, also while the quick terminal is hidden.

Before `hanji` starts it, it asks the program for its version, as `--version` prints it, and compares that with its own. When a new build was put in place since `hanji` started, the two differ: `hanji` starts none, and the quick terminal says that hanji was updated and has to be opened again. Reason: the two programs tell each other no build today, and a message of a newer `hanji-app` that the running `hanji` does not know would fail without a word. A first message with the build would change the messages of the main window too.

`hanji` tells each `hanji-app` when the other read the files again, and when the main window took the default configuration or left it, so that one configuration holds in both windows.

Reason: the messages, the pictures and `Session` are made for one window. A second process gets the drawing, the input method, copying, finding, the reading of the configuration and the coming back after a handover without a change of the messages. A failure of one leaves the other as it is.

It costs memory, which the trial measures. A person who sets no key, or does not press it, pays nothing: the limits of the spec `window` are measured in that state.

Rejected: one `hanji-app` with the number of a window in each message. It would save that memory, and would change each message, both window programs and each part of `Session` before anything new runs. Rejected: ending the second `hanji-app` at each hiding. Each press would then wait for a start, and the first frame could not hold the rows.

### The holder keeps the quick shell as a terminal of no tab

`open-quick-terminal` starts it, or gives the one that runs. The answer names the terminal. Only a viewer that asked is told of it.

Reason: the shell has to live on when hanji is quit and when a new version takes over, and the holder does both for each terminal already. The main `hanji-app`, the viewers on other devices and the programs of older versions get no message about a terminal that they could not place.

Rejected:

- A tab with a mark that hides it. Each place that counts, moves, saves or lists tabs would have to leave it out, on other devices and in older versions too.
- A second holder with a folder of its own. It needs no new message, and costs one more holder that runs for as long as the person is signed in, with its own entry among the login items of macOS and its own handover.
- A pseudo-terminal in `hanji-app`. The shell would end with hanji.

`start` stays for the terminals of tabs. `open-quick-terminal` alone starts the quick shell again after its end, so that there is one way to it. The limit of 128 terminals counts the quick shell. Only a holder with 64 tabs and 64 drawers meets it, and the person then reads the text for `no-terminal`.

A viewer on another device can send the request, as it can open a tab. The app sends it to the holder of this computer alone, because the key is one of this computer and the person expects its files.

### The quick shell is in no record

A holder that starts after a failure has no quick shell, and does not end one that ignored the hang-up.

Reason: the records bring back tabs. A shell without its screen and its commands has nothing to bring back, and the next press gives a new one. The holder ends a program that outlived a failure so that no agent runs twice, and a second shell does no harm.

### The protocol gets the version 5

A message of an unknown kind ends its viewer. So the new request needs a new version, and by the rule of the spec `holder` a newer version of the programs, 0.5.0. The version 4 and 0.4.0 belong to the message that names the relay, which was in `develop` first: a holder of the version 4 knows the relay and no quick terminal. No other message changes its form with the version 5, under any version, so that an app and a viewer of 0.4.0 go on beside a holder of 0.5.0. The tests of the protocol hold the bytes of each message, and a changed form fails there.

### The key is written with `global:` in `bind`

Reason: a person finds the key among the other keys, the same line gives any number of keys, and the word before the key says where it holds. A key with `global:` and the same key without it are one key, because the system gives the press to hanji before the window could see it.

It is bound to `toggle-quick-terminal` alone, and a press does what the operation `(toggle-quick-terminal)` does. It runs no function of the configuration, also where the configuration defines a command of that name, and it does not wait behind a command of the main window.

Reason: every other command acts on a window that the person does not see then. The rule can be widened later without a change of a line that a person wrote.

Rejected: an option `quick-terminal-key`. It would say nothing about other apps, and hanji would have two ways to set a key.

### On macOS the key is a Carbon hot key that hanji holds alone

`RegisterEventHotKey` with `kEventHotKeyExclusive`, and `kEventHotKeyPressed` for the press.

By the domain it needs no permission, while an event tap asks for Accessibility and since macOS 27.3 for a wider grant. By the domain two apps with a plain registration of one key are both told of each press, and neither learns of the other. With the exclusive form one app gets it, and a second app that asks in this form is refused, so that hanji can tell the person.

Reason: one press does one thing, and a refusal can be told.

What stays, by the domain:

- macOS gives no error when a shortcut of its own uses the key. The press then does nothing in hanji, and no notice says so. macOS has a function that lists its own shortcuts, and it is slow. It is not asked. On the Mac of the domain, Space with Control and Option was such a shortcut, so the examples of this unit take Enter in its place.
- An app that asks for the key of hanji in the plain form gets no press and no error. The person wrote that key for hanji, and so hanji has it.
- An app that holds the key in the plain form loses it to hanji without an error on either side. In the trial, on macOS 26, the exclusive registration of a second program had the status 0 while the first held the key in the plain form, and the second alone got the press. The exclusive registration is refused, with the status -9878, only where another program holds the key in the exclusive form, or where the same program asks twice. So the notice is shown for a key that another program holds alone, and for no other.
- In the trial each of three presses gave one event, for Enter with Control and Option and for Space with Option, with the program of the trial in front and with another program in front, and the window in front got none of those keys.

Rejected: a plain registration. hanji could then never say that the key is taken.

### On Windows the key is taken with `RegisterHotKey` through `winsafe`

`HWND::RegisterHotKey` and `HWND::UnregisterHotKey` of `winsafe` 0.0.29 are safe functions, and the crate with its feature `user` is a dependency of `crates/hanji-window` already. So the code of hanji holds no `unsafe`. The press comes as `WM_HOTKEY`, which `Happening::told_by` (`crates/hanji-window/src/quick_terminal/happening.rs`) learns.

By [its document](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey) the function fails when another program registered the keys, fails for a window of another thread, and keeps F12 for the debugger. `MOD_NOREPEAT` holds back the repeats of a held key: in the trial a held key gave one message with it and five without it. A key that is registered already was refused with the error 1409 in each form that the trial tried, by the same window, by a second window of the thread and by a second process. [The message](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-hotkey) goes to the window that registered. The window of the quick terminal registers the keys, and is made hidden at the first key that the configuration names, so that a press reaches it before it was ever shown.

### The key of a letter is looked up in the layout

Both systems take a key by its number and not by its letter. The window program looks the letter up in the layout in use, by the rule that the spec `window` has for a shortcut, and takes the keys again when the layout changes. `Input.swift` and `windows/keyboard.rs` hold the other direction of that rule today.

Reason: a key with the letter `t` is the key that types `t` in the window of hanji too.

### A press does one of three things

| The quick terminal | A press |
| --- | --- |
| Is hidden | Shows it with the keyboard |
| Is shown and has the keyboard | Hides it |
| Is shown without the keyboard | Gives it the keyboard, on the screen and the desktop in use |

Reason for the last row: a person who presses the key wants to type there. Hiding would take away what they look at, and a second press would be needed. The terminal for Windows whose documents were read does the same: it hides its window only while it is the one in front.

Presses count in their order: a press that comes before the window of the press before it is in view is not lost, so that two presses in a row end with a hidden quick terminal. The window is in view at the press, with an empty terminal until the shell has started, so that a slow start does not look like a key that does nothing.

The key stays registered while hanji is in front. By the domain a person reports of another terminal, which looks for the key itself while it is in front, that the second press does not hide it.

### On Windows a press waits for the keys that were struck before it

Windows gives a thread the message of a registered key before the keys that wait in the queue of that thread, also those that were struck before the press. Both windows of hanji are of one thread, and a key goes to the window that has the keyboard when the thread takes the key out of the queue. So a press that moves the keyboard at once sends a letter that was struck before it to the other window. The first showing makes such a queue: the thread looks for the app of its build and starts it, and takes no key meanwhile.

So a press does its thing only when no key waits in the queue of the thread, which `GetQueueStatus` of `winsafe` tells without `unsafe`. While one waits, the press looks again every 10 milliseconds, and goes after 200 milliseconds whatever waits, so that a key that is never taken out does not hold the quick terminal. Each tick of the window looks where the keyboard is as well, so that a quick terminal that missed the message of the keyboard leaving still hides. The quick terminal notes that it has the keyboard when Windows grants its ask, and not at the message that tells so later: a quick terminal hides without the keyboard only after it had it, and while the first showing starts the app the thread reads no message, so that a click into another program in that time found a quick terminal that had never learned that the keyboard was its own, and it stayed. A check on a computer of GitHub failed that way with the look on each tick in place.

The wait does not keep the order in each case. Before it, the test that strikes a letter into the quick terminal and presses the key right after it failed in five checks of five on a computer of GitHub. With it the test passed in four checks and failed in the fifth in the order of before: the quick terminal was hidden while the keys of the first press and the letter still waited, and the main window got the letter. Which way the press went while keys waited is not known: no run told the look at the queue from the longest wait. So the order of a letter and a press that is struck before the window read that letter is not promised, and the tests press the key after the app of the quick terminal got the letter, as a person who sees the letter does.

Rejected: waiting until the thread has seen the modifiers of the press held. The modifiers of the press before it are still in the queue then, and count as those of this press: a check on a computer of GitHub hid the quick terminal while the keys of the first press and the letter after them waited, and the main window got the letter. Rejected: doing the press at the next paint of the window. The same test failed with it.

### macOS: a panel that does not activate hanji

The window is an `NSPanel` with `.nonactivatingPanel`, without a frame, with `canBecomeKey` true and `hidesOnDeactivate` false. It gets the keyboard while the other app stays the active one. Hiding it is `orderOut`.

Reason: by the domain a window over another app in full screen has to be such a panel. The app of before never stopped being active, so nothing has to be given back. Reading: Secure Input, which since macOS 12 keeps an app from being activated, does not hold the panel up, because hanji is not activated.

What follows in `Desk.swift`: whether a window is active is asked of `isKeyWindow` alone for the panel. In the trial the panel was the key window and got the next letter, while the other program stayed the one in front for macOS, and after `orderOut` the window of the other program was the key window again and got the next letter. `NSApplication.isActive` of the program of the panel was true while the panel was shown and false after, so the rule of today, which asks for the active app, is not what tells the two apart. The menus in the menu bar are those of the `Desk` whose window has the keyboard, because the item of a key such as `cmd+c` has to act in the quick terminal.

By the domain a composition of Korean failed in such a panel of one toolkit, because it asked for the layout too early. Hangul is therefore in the first trial.

### Windows: a window on top that comes to the front

The window has the styles [`WS_EX_TOPMOST` and `WS_EX_TOOLWINDOW`](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles): it stands above the other windows also without the keyboard, and neither the taskbar nor Alt and Tab show it. It is a second window of the same thread with a `Desk` of its own.

On Windows the keyboard goes to the window in front. So hanji notes the window in front and shows its own with `SetForegroundWindow`. To hide, it gives the front to the noted window first and hides its own then. When that window is gone, Windows chooses. In the trial each order brought the next letter to the window of before, and hiding first left a moment with no window in front.

By [its document](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow) the function works for the program that got the last input. The document does not say whether a press of a registered key counts as one. In the trial, on Windows Server 2025, the call from the handler of `WM_HOTKEY` gave the front and the keyboard, with one message for each press. The same computer gave the front without a press too, so the trial does not show that the press is what earns it. It did show a case in which Windows refuses: while the program in front holds the front with `LockSetForegroundWindow`, a key without Alt shows the quick terminal and leaves the keyboard where it was. When Windows refuses, the quick terminal is shown without the keyboard, and the app is told so, as the spec `windows` says of the main window. The next press asks again. When Windows refuses that one too, the press hides the quick terminal, so that each press changes what the person sees.

Rejected: `WS_EX_NOACTIVATE`. It keeps a click from giving the window the keyboard.

### It opens on the screen with the keyboard

Other terminals differ: one takes the screen of the keyboard and two take that of the pointer.

Reason: the person presses a key and looks at where they type. The pointer can lie on another screen since long before. On macOS it is `NSScreen.main`, and on Windows the display of the window in front. The pointer decides when no window has the keyboard.

The room is `visibleFrame` on macOS and `rcWork` of `GetMonitorInfo` on Windows, which `placing.rs` reads today. Both are read at each press, because the Dock, the taskbar and the screens change.

### It opens on the desktop in use

On macOS the panel joins all Spaces (`.canJoinAllSpaces`, `.fullScreenAuxiliary`, `.ignoresCycle`) at the level `.floating`. By the domain both the panel and all Spaces are needed over an app in full screen, and at this level the list of an input method shows above it.

On Windows a window belongs to one virtual desktop. By [the document of the virtual desktops](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) a new window appears on the desktop in use. The function that moves a window to another desktop is not in `winsafe`. The trial shows whether a window that was hidden comes back on the desktop in use. If it does not, each showing makes a new window, which the second `hanji-app` does not notice beyond a new room.

One difference stays, with `quick-terminal-autohide` at `off` alone: when the person goes to another Space, the quick terminal goes along, and on Windows it stays on its desktop until the next press.

### Over an app in full screen

The quick terminal stands over it on both systems, as the scenarios say. A game that takes the whole display for itself on Windows can cover it. No document that was read says what happens then.

### The key lives as long as the window program

| What happens | macOS | Windows |
| --- | --- | --- |
| The main window is closed | hanji runs on, and the key works | `hanji.exe` ends, with the key and the quick terminal |
| hanji does not run | Nobody has the key, and a press starts nothing | The same |
| hanji is started a second time | The second start hands over to the first and ends, so the key stays where it is | Both run. The first has the key, and the second tells that another program holds it |

The quick shell lives on in the holder each time, and the next hanji shows it.

Reason: this is what the specs `window` and `windows` say today of closing, of quitting and of a second start. On Windows a program without a window and without a sign on the taskbar would hold a key that the person cannot find. The documents of another terminal for Windows say the same of its key: it works while the terminal runs, and a start at the sign-in is a setting of its own.

Rejected: `hanji.exe` that runs on without a window while a key is set. It needs a sign beside the clock with an item for quitting, which is a unit of its own.

### The shell is that of a drawer, in the home folder

It is the login shell of the person with the environment of a drawer.

Reason for the home folder: the key is pressed in any app, so the shell belongs to no work. The option `new-tab-folder` says where agents begin, and a person can set it to one project. In the default configuration both are the same folder.

Rejected: the folder of the shown tab. The person may not see that tab, and the shell lives longer than the tab is shown.

### The settings of the terminals reach it, and the parts of the window do not

The second `hanji-app` reads the same configuration, so the fonts, the colours, the brightness of bold text, the opacity, the cursor, the Option key, copying, pasting and finding are the same code. It draws the terminal over its whole room without the part `:window`. The option `:start-maximised` is one of the main window: the place and the size of the quick terminal come from its own options alone.

A command sees a window without a tab. So `cmd+w`, which closes the window when there is no tab, hides the quick terminal without a change of the default configuration. What acts on the main window or on a part of it, such as a tab, a drawer, the settings or the minimising of the window, is refused with a reason of its own and told in the quick terminal, also where the same command ends without a word in a main window that has no tab, as the command of the drawer does.

Reason: a key that did nothing without a word would look broken, and an act on a tab of the main window would be one that the person does not see.

A key for the whole of hanji, as `cmd+q`, does what it does in the main window: hanji is quit, and the app in front is not touched. Reason: the window that has the keyboard is one of hanji, and the shells live on in the holder. On Windows Alt with F4 hides the quick terminal as the key to close does, because it closes the window that has the keyboard, and the main window is another one.

The mouse works as in the terminal of a tab, and a find bar that was open at a hiding is open at the next showing: the quick terminal comes back as it was hidden.

### What the person sees when the key cannot be taken

A notice in the main window that stays while the state lasts, with the key and what to do. hanji asks again when the main window gets the keyboard, so that the notice goes when the other program ended.

Reason: the person has just written the key and looks at hanji. There is no quick terminal to tell it in. The keys that hanji got work on.

By the domain two reports differ on whether a hot key of Option alone works while a password is typed. This is not told.

### The settings have no row for it

The three options do nothing without a key, and a key is written in a file. A row that changes nothing visible would mislead.

### The presses are a model before they are code

A Quint model `models/quick-terminal.qnt` holds the presses, the hiding, the loss of the keyboard, the end of the shell and of the second `hanji-app`, and the app of before. It shows that the quick terminal is never shown twice, that no key goes to a hidden quick terminal, and that a press always ends in one of the three rows. `Presses` in Swift and in Rust is the same decision without a call of the system, so that both are tested by the traces of the model as `models/traces.rs` does today.

## The questions of the design levels

This unit touches the levels code, architecture, screen and content.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The key, the place and the presses are three parts. The place is a calculation from the room, the edge and the share. The presses decide without a call of the system | `quick-terminal`: "Each other edge", "Two keys" |
| Code | Are external values kept apart? | The configuration refuses a key by its form. What the system refuses comes back as a message and becomes a notice | `lisp`: "The rules of a key". `quick-terminal`: "A key without a form on Windows" |
| Code | Does success also hold on the combined path? | A test with the three programs presses the key and reads the prompt | `quick-terminal`: "Another app is in front" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns the configuration, the holder the shell, the window program the key and whether the window is shown | `quick-terminal`: "The program of the quick terminal fails" |
| Architecture | What is compatible? | The versions 2, 3 and 4 are spoken on, and never hear of the quick shell | `holder`: "A viewer of the version before attaches" |
| Architecture | How far does a failure reach? | The end of the second `hanji-app` hides the quick terminal and nothing else | `quick-terminal`: "The program of the quick terminal fails" |
| Architecture | Does a later step repair what the product sent? | No such step is added | No scenario |
| Screen | Do the state and the actions match? | Hidden, shown with the keyboard and shown without it, with one thing that a press does in each. A shell that did not start has its text and its button | `quick-terminal`: "The person tries again" |
| Screen | Does a change move only what was asked? | The main window keeps its place, its tab and its size | `quick-terminal`: "The main window is minimised" |
| Screen | Do the changes hand over input? | The keyboard goes to the quick terminal and back to the window of before | `quick-terminal`: "The next letter", "The quick terminal is hidden during a composition" |
| Content | Do the texts say what happened and what to do? | Seven new texts, each with both. Where a text names the window, it is `빠른 터미널` | `quick-terminal`: "Another program holds the key", "The key of a new tab" |

## The trials before the code

Each trial is a small program outside the repository. A trial that fails changes the decision that it stands under, and then the spec.

On a Mac with Apple silicon:

| Trial | What has to be seen | What fails with it |
| --- | --- | --- |
| A Carbon hot key in an app that is signed as hanji is, with another app in front | One event for each press, no question of macOS, and the other app gets no key. Also with Option alone, and while a password field has the keyboard | The way to take the key |
| The same key taken twice, in each order of the plain and the exclusive form | Which of the four gives an error | When the notice can be shown |
| The panel over another app | It has the keyboard, the other app stays active, and the next letter after hiding goes to that app | Giving the keyboard back |
| Hangul in the panel as the first keys | `한` is composed and confirmed, and the list for Hanja shows above the panel | The panel, or the code of the input method |
| The panel over an app in full screen, and on a second Space after it was shown on the first | It is shown, and the Space stays | The behaviour of the window |
| `cmd+c` in the panel while another app is active | hanji gets the key | The menus |
| Two `hanji-app` for one holder, the second with a terminal of 1,512 by 380 points at scale 2 | The memory of the second, shown and hidden for 10 seconds, and the time from the press to the first frame for the first and for the second press | The decision on the second `hanji-app`. The figures go into the spec as a limit |

On a PC with Windows 11:

| Trial | What has to be seen | What fails with it |
| --- | --- | --- |
| `RegisterHotKey` of `winsafe`, with another program in front, also one that runs as administrator | One `WM_HOTKEY` for each press, and `SetForegroundWindow` from it gives the keyboard | Showing it with the keyboard |
| The same keys registered by a second program | The error, and its number | The notice |
| Giving the front back to the window of before | The next letter goes there | Giving the keyboard back |
| A second window on the thread of the first | Both draw and take keys, and Hangul is composed in the second | One thread for both |
| Hiding on one virtual desktop and showing on another | On which desktop it comes back | Whether each showing makes a new window |
| The window over a program in full screen without a frame | It is shown above it | The styles |
| Control and Alt with a letter under a layout with AltGr | Whether AltGr with that letter fires the key | A sentence in the guide |

On a computer of GitHub, before the first test is written:

- Windows: whether a key that a test sends with `SendInput`, as `tests/program_on_windows/strokes.rs` does, fires a registered key while a window of the test is in front.
- macOS: whether `CGEventPost` in a job fires a Carbon hot key. It does: a job on `macos-26` may post events (`CGPreflightPostEventAccess` was true), and each posted press gave one event of the hot key. By the domain macOS has a permission for making events, and whether the image of the runner holds it was not looked up. The answer decides whether a later unit lets the workflow run the tests of `swift/hanji`.

## Which test shows what

| Scenarios | Shown by |
| --- | --- |
| Of `lines`, `lisp` and `settings` | Tests of `crates/hanji-configuration/tests/lines` and of `crates/hanji-app/tests/configuration`, on each computer |
| Of `holder` and `tabs` | Tests of `crates/hanji-holder/tests/serving` and `tests/tabs`, with a shell of the tests, on macOS and on Windows of GitHub |
| The place, the size, the least room, what a press does, the keys of a layout | Tests of the parts without a call of the system, with rooms and layouts that the test writes, in Rust on GitHub and in Swift on a Mac of a person |
| What the quick terminal draws and which commands it takes | Tests of `crates/hanji-app/tests/joining` with a played window program |
| A press in another program, the second press, the keyboard that comes back, a key that another program holds, F12, a program that holds the front, the main window that is closed, the lists of windows, a window as large as the screen | Tests of `crates/hanji-window/tests/program_on_windows` on GitHub, which run alone at the keyboard with a window of the test as the other program. They hang on the trial with `SendInput` |
| The panel, the keyboard, a refused key and the two programs on macOS | Tests of `swift/hanji/Tests` with a played `hanji-app`, on a Mac of a person: by the spec `macos` the workflow runs none of these tests. A press is played by sending the event of the hot key to the program itself |

Only a person can see these, once on each system before the unit is filed:

- the key in a real other app, and Hangul as the first keys with the input method of the system
- two screens, a screen that is unplugged, and the screen without a window with the keyboard
- a second Space or virtual desktop, and an app in full screen on macOS
- the Dock at the edge
- that macOS asks nothing and that neither list of its settings holds hanji
- that nothing moves or fades

## The order of the build

Each part ends with something that runs.

1. The key and an empty window. The window program of macOS takes one key that is written in the code of a trial build, and shows and hides an empty panel. The model of the presses and `Presses` in Swift belong to it. A person can press it in any app.
2. The same on Windows, with `Presses` in Rust.
3. The quick shell. The holder with `open-quick-terminal` and the version 5, and `hanji-app` with the argument for the quick terminal, started by the first press. From here on it is a terminal, on both systems.
4. The key in the configuration: `global:`, the command, the message to the window program, the look-up in the layout, and giving keys back. The key in the code goes away.
5. The three options, the screens and the desktops.
6. What goes wrong: the notice for a key, a shell that does not start or ends at once, a holder of before, the end of the second `hanji-app`, the commands that need a tab.
7. The guide in `README.md`, the figures of the memory, and the look of a person on each system.

The key in the code of the first three parts is never merged: the unit goes into `develop` with the fourth part at the earliest, so that no build takes a key that a person did not set.

## Risks

- The deltas on `hanji lines`, on the options of `lisp`, on the rows of the settings and on the versions of the protocol are written on the text that `develop` gives these requirements after the unit `a-line-names-the-relay`, with its counts. A unit that changes one of them in `develop` before this one is filed has these deltas written anew.
- On macOS the two functions that take a key from the system and give it back are not written, and each key with `global:` is refused there. The two calls of Carbon that the decision on the key of macOS names do not compile under the Swift check of the repository without `unsafe`, which the code of hanji does not hold, and whether they are let in is not decided. Until then a key with `global:` works on a Mac only while a window of hanji has the keyboard, the main window tells that the key cannot open the quick terminal, as `README.md` says, and each scenario that presses the key in another app holds on Windows alone.
- On macOS a key that a shortcut of the system uses does nothing in hanji, and nothing says so.
- A program that takes keys without registering them, such as one that reads the events of the keyboard, may act on the same press. hanji tells what the system refuses, and does not see such a program.
- On Windows a holder of the version before lives on beside the new hanji, because an app ends no holder there and a holder hands its terminals to no newer one. Until a unit gives Windows that handover, the quick terminal says there that signing out of Windows and in again helps, and that the open tabs end then. That signing out ends the holder is a fact of Windows that no run of this unit showed.
- Reading: on Windows a press while a menu or a dialog of hanji is open is lost, because its loop runs inside the handler of a message, and the crate of the window then hands the next message to Windows and not to the desk.
- The holder takes 16 viewers, and the quick terminal is one of them. With 16 others the person reads the text for `too-many-viewers`.
- A program in the quick terminal that a person forgets runs until the computer is restarted, and no list shows it. The next press does.

## Not verified

- The trials ran the calls of the systems alone, and no code of hanji. What the code does rests on a reading.
- What a reader of the screen says of the quick terminal. It is the same view as in the main window, and nobody listened to it.

## Domains read

`macos-app-windows` and `windows-app-windows` of Home. The second holds one line on a key of the whole system and none on virtual desktops: the four documents that this design links to were read for them.

## Scenario review

Three runs searched the 72 requirements and 262 scenarios of the eight delta specs: one the delta `quick-terminal`, one the deltas `holder`, `window`, `windows` and `tabs`, and one the deltas `lisp`, `lines` and `settings`. They returned 291 clauses, 46 of them not shown or shown in part, and 25 behaviors.

A fourth run searched the three requirements of the delta `holder` whose sentences the version 5 of the protocol changed after that review: "The version 4 of the protocol is spoken beside the version 5", "A new version of the protocol comes with a newer version of the programs" and "The version 4 of the protocol brings the message that names the relay". It returned 17 clauses, 12 of them shown in part, and 1 behavior.

Ended: 2026-12-29T11:58:32Z

Ended: 2026-12-29T16:36:02Z

Cut:

- Reworded, `quick-terminal`, requirement "A press of the key shows the quick terminal with the keyboard": the scenario "The key is held" showed a behavior that no sentence held, so the sentence on a held key was added. The sentence promised the keyboard whichever app is in front, and the design names a case in which Windows refuses it, so it points to the spec `windows` for that case.
- Reworded, `quick-terminal`, requirement "Hiding gives the keyboard back to the app of before": the scenario "The app of before ended" had no sentence. The design says that the system chooses then.
- Reworded, `quick-terminal`, scenario "A click into another app", now "A click into another window": it names the main window too, because the clause treats each other window alike.
- Taken out, `quick-terminal`, scenario "A click into the main window": its condition stands in "A click into another window".
- Written, `quick-terminal`, scenario "A share that is no whole pixel": the clause on the rounding had none.
- Reworded, `quick-terminal`, scenario "The Dock is at the edge", now "Something of the system stands at the edge": the clause lists the menu bar, the Dock, the housing of the camera and the taskbar and treats them alike, and the scenario named the Dock alone.
- Written, `quick-terminal`, scenario "A small share at the left edge": the clause names 20 columns, and the one scenario showed the rows.
- Written, `quick-terminal`, scenario "The screen has less room than 5 rows": the clause "at most the free room" had none.
- Reworded, `quick-terminal`, scenario "The file is saved while the quick terminal is shown": the clause lists the position and the size, and the scenario changed the position alone.
- Reworded, `quick-terminal`, requirement "The quick terminal has a fixed place": "no button" went against the button `다시 시도` of "A quick terminal without a shell says why". It names the buttons of a window now.
- Written, `quick-terminal`, scenario "What is around the terminal": the clause on the title bar and the buttons had none.
- Written, `quick-terminal`, scenario "A drag inside it": the clause says that the person cannot move it, and the one scenario showed the size.
- Written, `quick-terminal`, scenario "The quick terminal is still shown on another virtual desktop": the requirement says where a press shows it, and no scenario had it shown on another desktop at the press.
- Reworded, `quick-terminal`, scenario "An app in full screen on macOS": it did not show that the app stays as large as it is and in view.
- Reworded, `quick-terminal`, scenario "A window as large as the screen on Windows": for the same reason.
- Split, `quick-terminal`, requirement "The quick terminal is listed among no windows": which app is active is another behavior, and stands in the new requirement "The app in front stays the active one on macOS".
- Reworded, `quick-terminal`, scenario "The lists on macOS": it holds the menu alone after the split.
- Written, `quick-terminal`, scenario "Another app is active": it holds the other half of the scenario "The lists on macOS".
- Reworded, `quick-terminal`, scenario "It is shown for the second time": the clause names the place of the first frame, and the scenario did not.
- Written, `quick-terminal`, scenario "It is hidden": the clause speaks of showing and of hiding, and no scenario showed the hiding.
- Reworded, `quick-terminal`, requirement "The quick terminal goes when its shell ends": it said of every end what "The quick terminal stays open when its shell fails at the start" says otherwise. It names that exception now.
- Written, `quick-terminal`, scenario "The shell ends without a fault right after its start": an end with 0 within 2 seconds lies between the two requirements and had none.
- Reworded, `quick-terminal`, scenario "A startup file of the shell is broken": the clause lists an exit status other than 0 and a signal, and the scenario named the first alone.
- Split, `quick-terminal`, scenario "The startup file was mended": Enter and the hiding have a clause each, and are now "Enter is pressed after the failure" and "The quick terminal is hidden after the failure".
- Reworded, `quick-terminal`, requirement "A quick terminal without a shell says why": the scenario "The shell cannot be started" showed that the main window has no notice, which no sentence held.
- Reworded, `quick-terminal`, scenario "The holder cannot be started", now "The holder cannot be reached": the row of the table points to the texts of the spec `window` for four results, and the scenario named one.
- Split, `quick-terminal`, requirement "The settings of the terminals hold in the quick terminal": what the quick terminal draws is another behavior, and stands with the scenario "The person has a window part of their own" in the new requirement "The quick terminal draws the terminal alone".
- Reworded, `quick-terminal`, scenario "The key of the drawer", now "The keys of the drawer and of the settings": the clause lists the drawer and the settings and treats them alike.
- Taken out, `quick-terminal`, scenario "The key of the settings": its condition stands in "The keys of the drawer and of the settings".
- Split, `quick-terminal`, requirement "No key is taken from the other apps until the person sets one": when a program of the quick terminal starts is another behavior. Its sentence and the scenario "The programs before the first press", whose lines are unchanged, stand under "The quick terminal runs beside the main window".
- Reworded, `quick-terminal`, requirement "The quick terminal runs beside the main window": it holds the sentence of the line before, and the 1 s that the scenario "hanji is quit" showed and no sentence held.
- Written, `lines`, scenario "A key that is refused": the clause on what the spec `lisp` refuses had no scenario for a key that is wrong by itself.
- Split, `lisp`, requirement "A key with `global:` is a key of the quick terminal": the rules of the key and its being one with the key without `global:` stand in the new requirement "A key with `global:` and the same key without it are one key", with the scenarios "The rules of a key", "A function key without a modifier" and "One key with `global:` and without it", whose lines are unchanged.
- Written, `lisp`, scenario "The other values and the ends of the size": the table names values and two ends that no scenario showed as taken.
- Split, `lisp`, requirement "A command in the quick terminal acts on the quick terminal": it stated four behaviors. New are "A command in the quick terminal sees a window without a tab", "An operation that needs the main window is refused in the quick terminal" and "A value that a command sets in the quick terminal holds there alone", each with its scenario, whose lines are unchanged.
- Written, `lisp`, scenario "What hides the quick terminal": the clauses on `(close-window)` and `(toggle-quick-terminal)` had none.
- Written, `lisp`, scenario "What does the same as in the main window": the clause on `(reload-configuration)` and `log-message` had none.
- Split, `holder`, requirement "The holder has one quick shell": the scenario "The environment of the quick shell" showed a behavior that no sentence held. The new requirement "The quick shell has the environment of a drawer shell" holds the sentence and that scenario, whose lines are unchanged.
- Split, `holder`, requirement "The quick shell ends with its holder and is not saved": the handover and the records are two behaviors. They are now "A handover carries the quick shell" and "The quick shell is in no record".
- Reworded, `holder`, scenario "The computer is restarted", now "The holder starts again": its name spoke of the computer and its lines of the holder. The clause treats both alike, and the scenario names both.
- Reworded, `holder`, scenario "The quick shell is asked for under the version 3", now "The quick shell is asked for under an older version": the clause names the versions 2, 3 and 4 and treats them alike.
- Written, `holder`, scenario "A viewer attaches while the quick shell runs" of the modified requirement "A viewer that attaches gets the present state": the unit changes the clause to the terminals of a tab, and no scenario had a terminal of no tab.
- Split, `windows`, requirement "A key of the quick terminal has the keys of its form on Windows": F12 has its form and is refused for another reason. The new requirement "F12 is no key of the quick terminal on Windows" holds it with the scenario "F12", whose lines are unchanged.
- Reworded, `windows`, scenario "Each form": the clause names Control alone, and no key of the scenario had it.
- Written, `windows`, scenario "A form without keys": the clause on a key without keys had none in this delta, and the one of `quick-terminal` names `cmd` with `opt` alone.
- Written, `windows`, requirement "The quick terminal is shown without the keyboard when Windows refuses it": the design holds this behavior, and no sentence of a delta did.
- Written, `windows`, scenario "The program in front holds the front": for that requirement.
- Written, `windows`, scenario "The next press": for that requirement.
- Nothing was cut in `tabs`, `window` and `settings`, nor in the text of a modified requirement of the other deltas.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `quick-terminal`, "A press of the key shows the quick terminal with the keyboard": A second press that comes before the quick terminal is in view is lost. | Presses count in their order, however fast they come: a second one hides the quick terminal also when it comes before the quick terminal is in view. | Two presses before the quick terminal is in view |
| `quick-terminal`, "A press of the key hides the quick terminal while it has the keyboard": No program gets the key, the app of before and the program of a tab included. |  | The second press |
| `quick-terminal`, "A press of the key hides the quick terminal while it has the keyboard": The find bar is still open with its text after a hiding and takes the keys. | A find bar that is open then is open again the next time that the quick terminal is shown, with its text and with the keyboard. | The quick terminal comes back with its find bar |
| `quick-terminal`, "A press of the key gives the keyboard to a quick terminal that is shown without it": A press while no window has the keyboard hides the shown quick terminal or does nothing. | A press of a key of the quick terminal while the quick terminal is shown without the keyboard leaves it shown and gives it the keyboard, whether another window has the keyboard or none. | The keyboard is in no window |
| `quick-terminal`, "Hiding gives the keyboard back to the app of before": The app of before has the keyboard after each other way of hiding. |  | Each other way of hiding |
| `quick-terminal`, "Hiding gives the keyboard back to the app of before": When the window of before is gone, the system chooses the window that gets the keyboard. |  | The window of before was closed |
| `quick-terminal`, "Hiding gives the keyboard back to the app of before": Hiding a quick terminal without the keyboard moves the keyboard away from the window in which the person types. | Hiding a quick terminal that does not have the keyboard leaves the keyboard where it is. | The quick terminal is hidden without the keyboard |
| `quick-terminal`, "The quick terminal hides when it loses the keyboard": With autohide on, the quick terminal stays shown when it loses the keyboard and no other window gets it. | While the option `quick-terminal-autohide` is `on`, which it is by default, the quick terminal is hidden as soon as it loses the keyboard, whether another window gets the keyboard or none. | The person goes to an app without a window |
| `quick-terminal`, "The quick terminal opens on the desktop in use": With autohide off, no sentence says whether the quick terminal goes along to another Space or virtual desktop. | When the person goes to another one while the quick terminal stays shown, the quick terminal goes along on macOS, and stays on its virtual desktop until the next press on Windows. | The person goes to another Space; The person goes to another virtual desktop |
| `quick-terminal`, "The quick terminal is there or not": The quick terminal is shown without a fading. |  | It is shown for the second time |
| `quick-terminal`, "The quick terminal is there or not": Nothing is in view until a slow shell has started. | It is in view at the press and waits for no shell: the terminal in it is empty until the shell has started, and then shows what the shell writes. | The shell is slow to start |
| `quick-terminal`, "The quick shell lives on while the quick terminal is hidden": After hanji was quit and started again, the next press shows what the shell wrote before and meanwhile. |  | hanji is quit and started again |
| `quick-terminal`, "The quick terminal goes when its shell ends": The quick terminal is hidden when its shell ends with a fault later than 2 seconds after its start. |  | The shell ends with a fault later |
| `quick-terminal`, "A quick terminal without a shell says why": The button `다시 시도` stands beside the text for the holder of before. |  | The holder of before runs on |
| `quick-terminal`, "A quick terminal without a shell says why": The main window shows no notice for a holder that cannot be reached or is of the version before. |  | The holder cannot be reached; The holder of before runs on |
| `quick-terminal`, "A quick terminal without a shell says why": The text for a missing `hanji-app` or `hanji-holder` is that of the spec `window`. | \| The holder cannot be reached, or a program of hanji is missing \| That of the spec `window` for a window without a holder \| | A program of hanji is missing |
| `quick-terminal`, "A quick terminal without a shell says why": The connection to the holder breaks while the quick terminal is shown, and it says nothing. | When the connection to the holder breaks, the quick terminal does what the requirement "A lost holder is shown" of the spec `window` says of the window: it says so in the notice of that requirement while it tries to attach again, and it shows the reason with the button `다시 시도` when no further try can help. | The connection breaks while the quick terminal is shown; The connection of the quick terminal comes back; No further try can help |
| `quick-terminal`, "The settings of the terminals hold in the quick terminal": The settings are those of the configuration in force, also when the files on disk were broken before the first press. | The main window and the quick terminal read the same files: the quick terminal when its `hanji-app` starts, and both of them each time one of them reads the files again. When the files do not work at the start of that `hanji-app`, the quick terminal does what the main window does at a start with such files, as the spec `lisp` says. | The files are read again; The files were broken before the first press |
| `quick-terminal`, "The keys of a terminal work in the quick terminal": The mouse does nothing in the quick terminal. | The mouse does in the quick terminal what the spec `window` says of it for the terminal of a tab: it selects text, its wheel scrolls, a click with Command opens a link, and a program that asked for the mouse gets its events. On Windows the keys Control and Shift stand for Command there too. | Each use of the mouse |
| `quick-terminal`, "A key for tabs does nothing to the tabs from the quick terminal": `cmd+m` in the quick terminal minimises the main window without a notice. | A key whose act is on the main window or on a part of it, such as a tab, a drawer or the settings, changes nothing while the quick terminal has the keyboard, and no program gets it. | The key to minimise |
| `quick-terminal`, "A key for tabs does nothing to the tabs from the quick terminal": `cmd+q` in the quick terminal quits hanji or the app in front. | A key that acts on the whole of hanji does in the quick terminal what it does in the main window. So `cmd+q` quits hanji, and the quick shell and the programs of the tabs live on in the holder. The app in front is not touched. | hanji is quit from the quick terminal |
| `quick-terminal`, "The key to close hides the quick terminal": Alt with F4 in the quick terminal ends `hanji.exe`. | `cmd+w` in the quick terminal hides it as a press of its key does, and so does Alt with F4 on Windows. hanji and the quick shell run on. | Alt and F4 on Windows |
| `quick-terminal`, "No key is taken from the other apps until the person sets one": Without a key with `global:` hanji takes no key from another app, whichever key it is. |  | No key with `global:` |
| `quick-terminal`, "A key that hanji could not take is told": The notice shows the key as the configuration writes it. |  | The modifiers are written in another order |
| `quick-terminal`, "A key that hanji could not take is told": Another program acts on the same keys, the system refuses nothing, and no notice is shown. | hanji tells what the system refuses and nothing else: a program that acts on the same keys without holding them, such as one that reads the events of the keyboard, gives no notice. | Another program reads the events of the keyboard |
| `quick-terminal`, "The key is found by its Latin letter in every input source": A key with a sign or a digit is found by the rule of the spec `window`. | A key of the quick terminal with a letter, a digit or a sign is the key that gives this letter, digit or sign by the rule of the spec `window` for a shortcut, with the input source or the layout that is in use at the press. | A digit and a sign in Korean |
| `quick-terminal`, "The settings of the terminals hold in the quick terminal": Not in the file of findings, from the run that cut the scenarios: `start-maximised` gives the quick terminal another size. | The option `start-maximised` acts on the main window alone, and the quick terminal has the size of its own options whatever that one says. | The maximised start is on |
| `quick-terminal`, "A quick terminal without a shell says why": Not in the file of findings, number 15: on Windows the notice for a holder of the version before names an act that does not help. | \| On Windows the holder that runs is of such a version \| That of the spec `windows` \| | A holder of the version before runs on Windows (delta windows) |
| `quick-terminal`, "A quick terminal without a shell says why": Not in the file of findings, number 17: a new build was put in place while hanji runs, and the key is pressed for the first time. | \| Another build was put in the place of hanji since hanji was started \| `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요` \| | hanji was updated while it runs |
| `holder`, "The holder has one quick shell": The holder ends the quick shell when the last viewer that asked for it leaves. | The quick shell needs no viewer: it runs on when the last one that asked for it leaves. | The last viewer that asked leaves |
| `holder`, "The quick shell is told to the viewers that asked for it alone": The list of the tabs does not hold the quick shell. |  | The list of the tabs changes |
| `holder`, "The version 4 of the protocol is spoken beside the version 5": Every message other than open-quick-terminal has under the version 4 the form that it has under the version 5. |  | A viewer of the version before attaches (its WHEN and THEN name the other messages of a viewer), A program of the version before reports, The holder tells a viewer of the version before |
| `holder`, "The version 4 of the protocol is spoken beside the version 5": On Windows the app of 0.5.0 attaches to a holder of 0.4.0 that stays, and each press shows a notice whose advice, to quit hanji and open it again, changes nothing. | Where the holder that runs is of a version that does not know the quick shell, the quick terminal shows on Windows a text that names signing out and in again, and that the open tabs end then. | `windows`: "A holder of the version before runs on Windows" |
| `holder`, "A program that outlived a failed holder is ended by the next one": The holder ends no program that the agent started in another process group, while the agent itself still runs. |  | A program that the agent started is in another process group |
| `holder`, "A program that outlived a failed holder is ended by the next one": A program that was started while the records could not be saved is in them, and is ended, once a write succeeded. |  | The records are saved after the start |
| `window`, "hanji takes keys only while it is active": cmd+q in the quick terminal quits hanji while another app is active. | While another app is active, no key does anything in hanji, except a key that the configuration binds with `global:` and each key that the person presses while the quick terminal has the keyboard, of which the spec `quick-terminal` tells. |  |
| `window`, "hanji takes keys only while it is active": The scenario A bound key in another app went against the exception for the quick terminal (outside the two parts of the report, number 20). |  | A bound key in another app |
| `window`, "hanji takes keys only while it is active": The scenario Other keys in another app went against the exception for the quick terminal (outside the two parts of the report, number 20). |  | Other keys in another app |
| `window`, "Hanji.app holds its four programs": After a new build was put in place, the first press starts the hanji-app of the new build beside the running hanji. | It is of the same build as the `hanji` that runs: where a new build was put in place meanwhile, no `hanji-app` of it serves the quick terminal, which shows the text that the spec `quick-terminal` has for this. | A new build is in place at the first press (in window, and under the same name in windows, The window program of Windows speaks the messages of the window program of macOS) |
| `windows`, "A key of the quick terminal has the keys of its form on Windows": A key of cmd with opt has no keys in other programs, which get what the person presses. |  | A form without keys |
| `windows`, "F12 is no key of the quick terminal on Windows": hanji asks Windows for F12 with modifiers, and shows no notice. | hanji does not ask Windows for it, with or without modifiers, and the notice of the spec `quick-terminal` is shown for each such key. | F12 with modifiers |
| `windows`, "The quick terminal is shown without the keyboard when Windows refuses it": While the program in front goes on holding the front, no press hides the quick terminal. | A quick terminal that was hidden is then shown, and one that was shown without the keyboard is hidden. | Windows refuses the next press too |
| `windows`, "hanji opens one window on Windows": None of the three programs opens a console window, also at the first press, which starts the second hanji-app.exe and the quick shell. |  | The first press |
| `lisp`, "A key with `global:` is a key of the quick terminal": A press of the key runs a function of the person where the configuration defines the command `toggle-quick-terminal` anew, and no quick terminal is shown. | A press of it does what the operation `(toggle-quick-terminal)` does. It runs no function of the configuration, also where the configuration defines a command of that name, and it waits for no command of the main window. | The configuration defines the command anew |
| `lisp`, "A key with `global:` is a key of the quick terminal": A press of the key waits its turn behind a command of the main window that waits for the holder. | It runs no function of the configuration, also where the configuration defines a command of that name, and it waits for no command of the main window. | A command of the main window waits |
| `lisp`, "A key with `global:` and the same key without it are one key": The two are one key also for a key of the default configuration and for `unbind-key`. |  | A default key is bound with `global:`; A default key is taken away with `global:` |
| `lisp`, "Options set the place of the quick terminal": `:quick-terminal-size` takes a number with a decimal between 10 and 100. |  | The other values and the ends of the size |
| `lisp`, "A command in the quick terminal sees a window without a tab": `:font-size`, `:window` and `:focused` in the view of a command of the quick terminal are those of the main window. | In a command that a key in the quick terminal runs, each entry of `(view)` tells of the quick terminal, which is a window of this computer without a tab. `:window`, `:font-size` and `:connection` are its own and not those of the main window, `:device` names this computer, and `:focus` is `:agent`, as in a main window without a tab. | The view of such a command |
| `lisp`, "A command in the quick terminal sees a window without a tab": `:device` in the view of a command of the quick terminal is the other computer that the main window shows. | `:window`, `:font-size` and `:connection` are its own and not those of the main window, `:device` names this computer, and `:focus` is `:agent`, as in a main window without a tab. | The view of such a command |
| `lisp`, "A command in the quick terminal acts on the quick terminal": `(reload-configuration)` reads the files again for the window of the command alone. | In the table of the requirement "Operations on the app act on this window only": `(reload-configuration)` reads the configuration again after the command has ended, for the main window and for the quick terminal, whichever of the two the command runs in. | The quick terminal reads the configuration again for both windows; The main window reads the configuration again for both windows |
| `lisp`, "An operation that needs the main window is refused in the quick terminal": Each operation on tabs and on the app that the requirement on the quick terminal does not name is refused, and not the four alone that the scenario named. |  | Each operation that needs the main window |
| `lisp`, "A value that a command sets holds in the window of that command": A value that a command of the main window sets reaches the quick terminal. | A value of `define-value` that a command sets holds in the window in which the command runs, the main window or the quick terminal, and in no other. | A value that the main window sets |
| `lisp`, "A refusal is a value with a reason": The reasons are the results of the specs `tabs` and `holder`, and ten of the app, `quick-terminal` among them. |  | Reasons of the holder and of the app; under "A request that gets no answer any more is refused at once": Each reason is read |
| `lisp`, "Operations on the app act on this window only": `(toggle-quick-terminal)` shows or hides the quick terminal, as a press of its key does. |  | A command shows and hides the quick terminal |
| `lisp`, "Operations on the app act on this window only": `(set-font-size! size)` takes 6 to 72 points, with both ends and no size outside them. |  | The ends of the size of the font |
| `lisp`, "Operations on the app act on this window only": The operations change what this window shows and what no other viewer shows, beyond `select-tab`. |  | Another viewer shows the same tab |
| `lisp`, "A key is written as modifiers and a name": `global:` may stand before the whole key. |  | `global:` before the whole and inside it |
| `lisp`, "A key is written as modifiers and a name": The modifiers are `cmd`, `ctrl`, `opt` and `shift`, each of them accepted. |  | Each modifier |
| `lisp`, "A key is written as modifiers and a name": A sign is written as the key gives it without Shift, so `cmd+shift+1` is written and not `cmd+!`. |  | A sign that the key gives with Shift |
| `lisp`, "A key is written as modifiers and a name": Another string is an error that says which part was not understood: an unknown key name, a missing key and an unknown word before the colon. |  | Another part that is not understood |
| `lisp`, "Options set what is not drawn by a part": `set-options!` takes the properties of the quick terminal beside those of its table. |  | An option of the quick terminal beside another |
| `lisp`, "Options set what is not drawn by a part": `:bright-bold` draws bold text in each of the named colours 0 to 7 in the bright one. |  | The maximised start and the bright bold text are on |
| `lines`, "`set` gives an option of the quick terminal its value": `quick-terminal-size` takes a number with a decimal and `%` after it. |  | The other values |
| `lines`, "`set` gives an option of the quick terminal its value": The rules of the requirement "`set` gives an option its value" hold, also for a line with fewer values than the option takes. |  | No value or two values |
| `settings`, "The settings offer the options that can be chosen": The size that `cmd+-` gave the window for now ends with the choice. |  | The size is changed after a key changed it |
| `quick-terminal`, "The settings of the terminals hold in the quick terminal": The default configuration is chosen in the main window, and the quick terminal keeps the files of the person. | While the main window uses the default configuration, the quick terminal uses it too. | The default configuration is chosen |
| `lisp`, "The Lisp reaches nothing but the operations": The first `(toggle-quick-terminal)` has a second `hanji-app` and the quick shell started, which the main requirement on what the Lisp reaches did not name. | `toggle-quick-terminal`, after which `hanji` starts the `hanji-app` of the quick terminal, which asks the holder to start the quick shell. | The operation of the quick terminal starts no program by itself |
| `holder`, "The version 4 of the protocol is spoken beside the version 5": The holder speaks the versions 2 and 3, which stood in the WHEN of one scenario alone. |  | A viewer of the version before attaches, The holder tells a viewer of the version before (each names the versions 4, 3 and 2), A program of the version before reports (the versions 4 and 3) |
| `holder`, "The version 4 of the protocol is spoken beside the version 5": The app sends no `open-quick-terminal` to a holder with which it agreed on an older version. |  | The key is pressed beside a holder of the version before |
| `holder`, "The version 4 of the protocol is spoken beside the version 5": The messages of the second socket have under the version 4 the form that they have under the version 5. |  | The other messages keep their bytes |
| `holder`, "The version 4 of the protocol is spoken beside the version 5": A build of 0.5.0 gives a message such as `history` another form under the version 4 and under the version 5 alike, and an app of 0.4.0 cannot read it. | Every other message, those of the second socket among them, has under the versions 4 and 5 the form that it had before the version 5. | The other messages keep their bytes |
| `holder`, "A new version of the protocol comes with a newer version of the programs": The list leaves out its first version, or holds no entry. |  | The list leaves out a version (it names the three lists) |
| `holder`, "A new version of the protocol comes with a newer version of the programs": An entry names an older version than the entry before it, and the entry stands before the last. |  | An entry before the last names no newer version |
| `holder`, "A new version of the protocol comes with a newer version of the programs": The scenario "A holder from before the raised version runs" named no system, and on Windows a holder hands its terminals to no newer one. |  | A holder from before the raised version runs (it names macOS), and of the delta `windows`: A holder of the version before runs on Windows |
| `holder`, "The version 4 of the protocol brings the message that names the relay": The app sends no `relay` to a holder whose first answer named the version 2. |  | The holder is of the version before (it names a holder of the version 2 alone) |
| `holder`, "The version 4 of the protocol brings the message that names the relay": Every other message has under the versions 2 and 3 the form from before the version 4: the messages under the version 2, `start report`, and what the holder tells unasked. |  | Of the requirement on the versions 4 and 5: A viewer of the version before attaches, A program of the version before reports, The holder tells a viewer of the version before, The other messages keep their bytes |

Asked:

- none. Each behavior that nothing written answered is a detail that the request leaves to the build, and the section Decisions holds what was settled for it.

Dropped:

- `quick-terminal`, "A press of the key shows the quick terminal with the keyboard": The main window stays as it is, also when it is open behind the app in front. Shown by: A key with `global:` in another app (delta window)
- `quick-terminal`, "No key is taken from the other apps until the person sets one": The default configuration binds no key with `global:`. Shown by: The lines of the default configuration (delta lines)
- `holder`, "The holder has one quick shell": The quick shell belongs to no tab. Shown by: tabs: The quick shell runs beside a tab
- `holder`, "The version 4 of the protocol is spoken beside the version 5": The app speaks the version 2 too. Shown by: holder, The version 2 of the protocol is spoken beside the version 3: The app attaches to a holder of the version before
- `holder`, "A viewer sends these messages": The message open quick terminal carries a request number and the room for the quick shell. Shown by: holder, The holder has one quick shell: The first request
- `holder`, "The holder sends these messages": The answer accepted names the terminal for an open-quick-terminal. Shown by: holder, The holder has one quick shell: The first request
- `window`, "Hanji.app holds its four programs": The quick terminal has a second hanji-app. Shown by: quick-terminal, The quick terminal runs beside the main window: After the first press
- `windows`, "The window program of Windows speaks the messages of the window program of macOS": The quick terminal has a second hanji-app.exe. Shown by: quick-terminal, The quick terminal runs beside the main window: After the first press
- `lisp`, "Options set the place of the quick terminal": `:quick-terminal-position` names the edge of the screen for each of its four values. Shown by: spec quick-terminal: The default; Each other edge
- `lisp`, "Options set the place of the quick terminal": `:quick-terminal-size` is the share of the width at the left and at the right edge. Shown by: spec quick-terminal: Each other edge
- `lisp`, "Options set the place of the quick terminal": With `:quick-terminal-autohide` at `#t` the quick terminal hides when it loses the keyboard. Shown by: spec quick-terminal: A click into another window
- `holder`, "The version 4 of the protocol is spoken beside the version 5": The app speaks the versions 2 and 3. Shown by: holder, The version 2 of the protocol is spoken beside the version 3: The app attaches to a holder of the version before, and holder, The version 4 of the protocol brings the message that names the relay: The holder is of the version before
- `holder`, "A new version of the protocol comes with a newer version of the programs": A later build speaks the lower versions too. Shown by: holder, The version 4 of the protocol is spoken beside the version 5: A viewer of the version before attaches
- `holder`, "A new version of the protocol comes with a newer version of the programs": The app brings its own holder beside a holder of 0.2.0 or of 0.3.0. The clause treats each older holder alike, and the requirement "The app brings the newer holder" has its scenarios. Shown by: A holder from before the raised version runs
- `holder`, "The version 4 of the protocol brings the message that names the relay": The holder of this build speaks the versions 2 and 4. Shown by: holder, The version 4 of the protocol is spoken beside the version 5: A viewer of the version before attaches
- `holder`, "The version 4 of the protocol brings the message that names the relay": The app agrees on the version 2. Shown by: The holder is of the version before

Not searched: each scenario and each sentence that the table names, the requirements "The quick terminal shows a lost holder", "The mouse works in the quick terminal" and "A key for the whole of hanji works in the quick terminal" of the delta `quick-terminal`, the requirement "The notice of a holder of the version before names signing out on Windows" of the delta `windows`, and the modified requirement "The Lisp reaches nothing but the operations" of the delta `lisp`.
