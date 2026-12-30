# Design: the quick terminal as a service of macOS

## Context

`swift/hanji/Sources/HotKey.swift` answers each key of the configuration as one that cannot be taken, because the call of macOS that takes a key, `RegisterEventHotKey`, needs `unsafe`, which the check of the Swift code refuses. `KeysToHold.swift` holds the work around that call. Everything behind the press is there: `QuickTerminal.press()` shows and hides the panel.

The statements on macOS below were seen in trials on a computer of GitHub with macOS 26 and an Apple processor, with a made-up app, unless they say otherwise. The trials pressed the keys with `CGEvent`. What the app of this unit did there is in [The app in the trial](#the-app-in-the-trial).

## Decisions

### The key comes from a service of macOS

An app names its services in its property list, and macOS lets a person give each one a key. The app in front finds the key in its menu `서비스` and calls the service. No permission is asked, and the code needs no `unsafe`.

Left out:

- `RegisterEventHotKey`, also behind a package of others: the pointer stays, in another place.
- `NSEvent.addGlobalMonitorForEvents`: it needs the permission of `손쉬운 사용`, and the key still reaches the app in front.
- An App Intent and an address that hanji opens: each brings hanji to the front, and a person needs a further app to give it a key.

### A program of its own offers the service

macOS activates the app that offers a service. When `hanji` itself offered it, `hanji` was the app in front after each press. A program with `LSBackgroundOnly` is not brought to the front: the app in front stayed the active one, the panel got the keyboard, also over an app in full screen, and hiding gave the keyboard back.

| What | Value |
| --- | --- |
| The program | `hanji-service`, in Swift, `swift/hanji-service/Sources` |
| Its place | `Contents/Helpers/hanji-service.app`, the folder that Apple names for helpers. macOS finds a service only in the property list of a bundle, so it is no file of `Contents/MacOS` |
| Its identifier | `kr.co.salesmaker.hanji.service` |
| How it tells `hanji` | A distributed notification, `kr.co.salesmaker.hanji.quick-terminal`, delivered at once. `OnlyOneApp` of `hanji` uses the same way for a second start |
| Its memory | 6.7 MB of footprint in the trial |

A press reached the made-up app 60 to 90 ms after it when the program ran, and about 130 ms after it when it did not. The first start after an installation took about 3 s.

The program stays until `hanji` ends and does not end after each press, because on a computer under load a start takes longer than on an idle one, and the quick terminal is for the moment. It learns of the end of `hanji` from `NSWorkspace.didTerminateApplicationNotification`, which also came after `kill -9`. When a press finds no `hanji`, it ends.

### `hanji` registers the program at its start

macOS found the service of a program inside the bundle only after the app called `LSRegisterURL` for it: 0 entries before, and there after. `NSUpdateDynamicServices` then has macOS read the services anew. Both run at the start of a `hanji` that has an identifier, which a program without a bundle, such as one of a test, does not have.

### `hanji` reads the key of the service itself

While the quick terminal has the keyboard, the press comes to `hanji` and to no service. The menu `서비스` of AppKit does not serve it: AppKit fills that menu when a key of the menu bar matches, so asking it means giving the menu bar the key before the configuration, and it kept the key of before when the key was changed while the app ran.

macOS keeps the keys of the services in its settings `pbs`, under `NSServicesStatus`. `hanji` reads the entry of its own service there at a press with Command, Control or Option, or of a function key, and compares it with the event. It does so in `sendEvent` of its `NSApplication`, the one place that each event of a key passes before a menu, a field or a window, also while no window has the keyboard. The trial saw a changed key at the next press. The name of the entry is made from the property list of `hanji-service`, so that the name of the service stands in one place.

The form of these settings is described by no document of Apple. When it changes, the second press goes to the shell, and the quick terminal is hidden by `cmd+w`, by another window or by the service in the menu. Showing it does not rest on them.

The key is compared by the rule of a shortcut: by its Latin letter, so that it is found while the input source is Korean. In the trial Control, Option and K, Command, Option, Shift and K, and F5 reached the service from two apps with the Korean input source.

### The quick terminal is hidden when the key is let go

The menu of an app calls the service again for each repetition of a held key: 7 calls for one press with 6 repetitions. If the quick terminal were hidden at the press, the repetitions would go to the app of before, and show it again. So the hiding waits until the key is let go. It does not end at the release of a modifier: the key that is still down would then be repeated into the app of before.

The showing does not wait. A repetition or a release goes on to a program only when `hanji` saw the press of that key while the present window had the keyboard. This one rule passes over what is left of the press that another app got, whether or not its modifiers are still down.

### A key with `global:` is told, and not set

hanji could write the key of the configuration into the settings of macOS. It does not: they are the settings of the person, the apps that run did not learn of a key that was written with `defaults`, and macOS describes no way to do it.

The app asks the window for the keys as before, and on macOS the window answers each of them as a key without a use while the service has no key. It answers again each time the main window gets the keyboard, so that the notice goes when the person comes back from the settings. The text for it is one for each system, as for the holder of before (`crates/hanji-app/src/session/quick.rs`).

### What goes

`HotKey`, `HoldsKeys`, `HotKeysOfMacOS`, `KeysToHold.swift`, and the following of the keyboard layout, with their tests. They served the call that is not made.

## What a person meets

- A key that is given in the window of the settings works at once, also in an app that was open before: TextEdit in the trial. A key that was written with `defaults` did not reach such an app.
- Option with a letter or with the space bar as the whole key did not reach the service from an app with a text field.

## Design levels

- Content: the name of the service says what it does and begins with `hanji`, because the menu `서비스` lists the services of every app. The notice names the place and then the key.
- State: `hanji` keeps the key of the service nowhere. It reads it at each press.
- Failure: when `LSRegisterURL` refuses, `hanji` writes the status to its error output and runs on.

## The app in the trial

`Hanji.app` of this unit, signed with a certificate that the run made, was opened from `/Applications` of a computer of GitHub with macOS 26. The keys were pressed with `CGEvent`, and the windows were read from the list of the window server.

| What was done | What was seen |
| --- | --- |
| The first start | The services of macOS held the entry once, where they had held none. `LSRegisterURL` took 57 and 83 ms, `NSUpdateDynamicServices` 4 and 2 ms |
| The key was given in the Korean window of the settings | The service stood under `일반`, switched on and with the key `없음`. The field was opened by an action of accessibility, because the double click of the trial opened none. macOS wrote `~^k`, and the notice of hanji went when the main window came back |
| Control, Option and K, Control, Option and Enter, Command, Option and K, and F5 from TextEdit, and the first of them from Safari | The quick terminal was shown at the first press and hidden at the second. The app in front stayed the active one |
| The key was held in the quick terminal, and in another run its modifiers were let go first | It was hidden at the release of the key, and TextEdit got nothing |
| The key was held in TextEdit, and its modifiers were let go while the quick terminal came | The quick shell got the text that was typed after it, and no byte before |
| The key in the main window, and with that window in the Dock | The quick terminal was shown and hidden |
| The service was called with `NSPerformService` | The quick terminal was shown and hidden |
| `hanji-service` was ended with `kill -9` | The next press showed the quick terminal, and the program ran again |
| `hanji` was ended with `kill -9`, and was quit | 1 s later neither `hanji-app` nor `hanji-service` ran |
| A press after the `kill -9` | No window came, TextEdit got nothing, and 5 s later neither `hanji` nor `hanji-service` ran |
| The app was replaced by a copy of it and opened | The key in the settings was the same, and it worked |
| The Korean input source, with K, 2 and the backtick, each with Control and Option | The quick terminal was shown and hidden, and TextEdit got nothing |

The tests of the window in Swift ran on the same kind of computer: 219 of 226 passed. The other 7 failed in the same way with the code of before this unit. They are tests of the zoom, of a closed and a minimised window and of the memory that such a window gives back.

## Not verified

- A choice of the service in the menu `서비스` with the mouse, and an app without that menu.
- A double click of a person on the key in the window of the settings.
- A key of the service while a question or a field of the main window has the keyboard: by a reading, `sendEvent` takes the key before both.
- A Mac with an Intel processor.

## Scenario review

11 requirements were searched. The run returned 62 clauses, 24 clauses that no scenario of their requirement showed or that the scenarios showed in part, and 10 behaviors.

A second run searched "A key with `global:` is told on macOS" again, because its rule changed after the first: the notice goes when the service has a key. It returned 10 clauses, 3 clauses that no scenario showed or that the scenarios showed in part, and no behavior.

Ended: 2026-12-30T22:39:33Z

Cut:

- `quick-terminal`, "On macOS the key belongs to a service of macOS": the sentence on how a line with `global:` in a scenario is read on macOS was taken out of the requirement and put into the purpose, because it is no behavior.
- Nothing else was cut. The requirements that only count the programs of the bundle took the number five in the place of four.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| An app without the menu keeps the key | | "An app without the menu" |
| The service in the menu does what a press does | | "The service is chosen while the quick terminal is shown" |
| `lisp` called a key with `global:` a key of the quick terminal on every system | | "The key is bound" of `lisp` and of `lines` names what a press does |
| The key of the person is gone after a new build | "hanji writes no key into the settings of macOS and takes none out of them, also after a new build" | "The settings after a start" |
| hanji gives its service a key by itself | the same sentence | "The settings after a start" |
| The key comes before a field, and no program gets it | | "A field has the keyboard", "The configuration binds the same key" |
| hanji is the active app without a window, and the key does nothing | "While hanji on macOS is the active app" | "No window of hanji has the keyboard" |
| The rest of a held key goes to the app of before, or to the quick shell | "hidden when the person lets go of the key, also when they let go of a modifier before", "no program gets its repetitions or its release" | "A modifier is let go before the key on macOS", "The key is still held when the quick terminal comes" |
| The notice for a line that is added, the key as it is written, no other notice | | "The line is added", "Two keys" |
| The quick terminal shows the notice too | "the main window, and not the quick terminal" | "Two keys" |
| hanji looks for the key of the service at the start and at each return to the main window | | "The service has a key at the start", "The person takes the key of the service away" |
| `hanji-service` starts together with hanji, or ends after a while | "it runs until `hanji` ends" | "A press from another app", "hanji is ended from outside" |
| `hanji-service` alone is ended, and the next press is lost | "the next press outside hanji starts it again" | "The program is ended alone" |
| The key works from the first configuration on | | "The key is pressed right after the start" |
| No app gets the key while hanji does not run, and nothing says so | "no program gets it on macOS" | "hanji is quit" |
| Both `hanji-app` end with a `hanji` that is ended from outside, also while the quick terminal is hidden | | "hanji is ended while the quick terminal is hidden" |
| The first press outside hanji | | "After the first press" names another app |
| The places of the programs in the bundle | | "The places of the programs" |

Asked:

- none. What macOS does with a key while hanji does not run cannot be changed by hanji, and stands under what the change costs

Dropped:

- Two `hanji` on one Mac: a second start hands over to the one that runs, as "A second start" of `window` says.
- A key with `global:` that is held in the quick terminal: it runs the operation `(toggle-quick-terminal)`, which this unit does not change.
- `hanji-service` started without a `hanji` ends and starts nothing: "hanji is quit on macOS" shows it.
- `hanji-service` offers the service, and the quick terminal has a second `hanji-app`: "The service is there after the first start" and "After the first press" of `quick-terminal` show them.
- Other apps keep a key with `global:` on macOS: "The same key with `global:`" shows it.

Not searched: the sentences and the scenarios of the table above.
