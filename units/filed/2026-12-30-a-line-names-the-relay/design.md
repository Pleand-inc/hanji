# Design: a line names the relay

What this design says of the code is known by reading it at the commit in `base`. No program was run for it.

## Context

### Where the relay comes from today

The address is a value of the build. Two places read the variable `HANJI_RELAY` while the programs are compiled:

| Program | Place | What it does with the address |
| --- | --- | --- |
| `hanji-app`, which shows other computers | `crates/hanji-app/src/main/on_unix.rs:37` | Makes a `Reach`, which `Others` keeps from the start to the end of the app |
| `hanji-holder`, which lets others in | `crates/hanji-holder/src/main/on_unix.rs:86` | Makes a `Reach`, reads the keys of the computer with it, and watches the network |

`Reach::over` (`crates/hanji-holder/src/serving/reach.rs:58`) makes a `Relay` of the host and of the port 443 (line 9). `request_to` (`crates/hanji-holder/src/carrier/place.rs:97`) builds `wss://<host>:<port><path>` from it, with the path `/group` or `/room`. The relay serves these two paths and no other (`relay/src/worker.ts:46`).

No workflow, no script and no document that a person reads sets or names the variable. The one text that does is a filed design (`units/filed/2026-12-24-a-terminal-for-agents/design.md:2404`). So each copy that is built as the repository builds it has no relay.

### What happens without one

`hanji-app` writes `no other computer is reached: RelayNotNamed` to its error output and goes on without a `Reach`. The holder writes `relay-not-named` into its log (`crates/hanji-holder/src/serving/setting_up.rs:53`) and goes on without one. The keys of the computer hang on the same `Reach`: without it the holder neither reads them (`setting_up.rs:24`) nor makes them (`setting_up.rs:147`).

What a person sees:

| What the person does | What hanji shows today |
| --- | --- |
| Opens `컴퓨터 선택` | The list with 이 컴퓨터 alone, and its settings |
| Presses `내 기기 만들기` or `조직 만들기`, types a code, or sets the connection up anew | "이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요" (`crates/hanji-app/src/others.rs:257`) |

A computer without keys gets no further. A computer that has keys from a build with a relay shows this without one:

| What the person does | What hanji shows today |
| --- | --- |
| Chooses another computer | "이 hanji에는 중계 서버가 정해져 있지 않아서 다른 컴퓨터를 열 수 없어요. 중계 서버가 정해진 hanji를 설치해 주세요" (`others/why_not.rs:158`) |
| Presses `기기 추가` | The page that waits for a code, and after 10 seconds "중계 서버가 응답하지 않아서 코드를 만들지 못했어요. 다시 시도해 주세요" (`others/adding.rs:11`, `others/pages_of_a_pairing.rs:16`) |
| Types a code | The text for another computer, after the code was typed (`others/pairing.rs:381`) |
| Presses `켜기` of 다른 기기에서 열기 | The switch turns on, and nobody can open the computer. No text says so |

None of these texts names a thing that the person can do. The holder no longer reads the keys either, so such a computer meets the first table after its holder started again.

### Windows

`컴퓨터 선택` stands in the menu, and choosing it does nothing: `let_it_reach_others` is empty there (`crates/hanji-app/src/main/on_windows.rs:21`), and `open_the_list_of_computers` finds nobody to open the list (`crates/hanji-app/src/session/other_computers.rs:177`). The holder has neither the carrier nor TLS among its dependencies there (`crates/hanji-holder/Cargo.toml:17`).

This stays. A person on Windows who writes the line sees no fault and no other change, and one who writes a name that cannot be a relay sees the fault that macOS gives. No text for a missing relay appears, because nothing there asks for a relay. The list of computers does not open there, so nobody on Windows sees the settings of 이 컴퓨터 and the relay that they show on macOS. Nothing is hidden by that: no relay is in use on that computer.

## The names

| Thing | In a line | In Scheme | Value for none |
| --- | --- | --- | --- |
| The relay that this copy of hanji uses | `relay` | `:relay` | `off`, and `#f` in Scheme |

The message from the app to the holder is `relay` as well.

Dropped:

| Name | Why not |
| --- | --- |
| `relay-host`, `relay-address` | The value shows what it is, as in `new-tab-folder`, which is no `new-tab-folder-path` |
| `remote-relay` | hanji has one relay, and the spec `remote` calls it the relay |
| `server`, `relay-server` | A server can be the holder too. The spec `remote` has one word for this thing |
| `none` as the word for no relay | `off` is the word of `new-tab-resume-command` and of three colours |

On the screen the thing is `중계 서버`, as in the texts that hanji has.

## Where the setting goes

| Place | Does it hold the relay? | Reason |
| --- | --- | --- |
| `hanjirc` | Yes | A line sets each option |
| A look | No | A `set` of an option is `not-allowed-here` in a look, so a look of another person sends no computer to another relay |
| `set-options!` in Scheme | Yes | The lines name what the Lisp has |
| `hanji lines` | Yes, `set relay off` | It prints each thing that a line may set |
| `hanji check` | Yes | It reads the lines and the forms the same way as the app |
| The settings of the window (spec `settings`) | No row | The relay is written in a file, and the settings of 이 컴퓨터 show it |
| The settings of 이 컴퓨터 in the list of computers (spec `remote`) | Shown, and not changed there | The decision "The settings of 이 컴퓨터 show the relay" gives the reason |
| `save-option` | Yes | It takes what `set-options!` takes |

## Decisions

### The address is a setting of the person

Reason: one public build serves each group. A build with the address of one group in it would be a second build. The address is no secret: the relay lets a device in by its key (spec `remote`), so the line can stand in a file that a person shares.

Rejected: `HANJI_RELAY` as the value when no line names one. Two sources of one value would need a rule for which one holds, and the public build gives the variable no value. The variable goes.

### The value is a host, with or without `wss://`

`request_to` adds the scheme, the port and the path. The option therefore takes the one part that hanji does not know. `wss://` before the host is taken, because it is the scheme that hanji uses, and an operator who hands over an address may write it so.

Refused with the place of the line: another scheme, any path, a port, an address made of numbers, and a word that is no name of a host. A path is refused also where it is `/group`, `/room` or a single `/`: hanji adds the path itself, and one rule is easier to know than three exceptions. An address made of numbers is refused because the certificate is checked for the name of the relay.

`ServerName::try_from`, which reads the host today, also takes an address made of numbers, a `_` and a `.` at the end. `hanji-configuration` cannot use it on Windows, where rustls is no dependency, and one file must have the same faults on both systems. So the check is written in `hanji-configuration`, as narrow as the spec `lisp` says. Each name that it takes is one that `ServerName` takes as well.

The check looks nothing up. `hanji check` asks no network, and a relay that does not answer is told when hanji connects.

Rejected: taking a port. The port is 443 in the code, and a port in the line would be a second new thing. It can be added later without a change of the lines that exist.

### `off` without quotes is none

Reason: `new-tab-resume-command` reads it so already, and `hanji lines` needs a word to print. In quotes it is the host with the name `off`.

### The default configuration leaves the relay as it is

One rule says which relay is used: the one that the last configuration of the person that was applied named, and none where that configuration named none or where no configuration of the person was ever applied. The copy of the last configuration that worked is a configuration of the person. So the default configuration cuts nothing, whichever way it came into force: by the item `기본 설정 사용`, by the argument, because no configuration of the person works, or because the files are gone.

Reason: the default configuration is what a person turns to when the look or a file is wrong. A person who reaches the computer from afar could not come back after it, if it took the relay away.

A person who wants no relay writes `set relay off`, or takes the line out of a file that loads. To delete every file does not turn the relay off, because no configuration of the person comes into force by that.

Rejected: the relay of the configuration in force, as for each other option. A press of `기본 설정 사용` would cut the other computers off, and the text for a missing relay would ask for a line that the file has.

`Effect::CameIntoForce` names where a configuration came from (`crates/hanji-configuration/src/runtime.rs`), so the app tells one of the person, `User` or `Copy`, from `Default`. An app that starts with the default configuration has none of the person to read the relay from. So the app writes the relay beside the copy of the last configuration each time one of the person comes into force, and reads it there at its start. It writes the host in the letters of the person, because the settings of 이 컴퓨터 show it so.

Rejected: reading the relay out of the copy. The copy is a configuration that has to be loaded, and the default configuration is in force also where the copy does not load.

Rejected: a message by which the holder tells the app the relay that it keeps. It would be a second new message, and an app beside a holder of the version before would know no relay.

### The app tells the holder the relay

The holder of a computer that is open to others connects without an app: it runs from the login on. The configuration is read by `hanji-app` alone. So the app sends its own holder the relay over the second socket, each time a configuration of the person comes into force and each time it reaches the holder after that, and the holder keeps it on disk.

What follows from it:

- A computer can be opened after a login at which nobody opened the app.
- A line that is saved while no app runs reaches the holder when the app is opened next.
- Before a first configuration of the person is in force the app sends nothing, so that the start of an app cuts no connection. An app that starts with the default configuration sends nothing at all, and the holder goes on with what it has.

Rejected: the holder reads the files of the configuration. It would need the Lisp, `settings.scm`, the copy of the last configuration that worked and the menu item for the default configuration, and would be a second judge of which configuration is in force.

Rejected: a file that the app writes and the holder reads. The holder would have to watch a file of another program, and would not know which version of the app wrote it.

### One file holds the relay for the next holder

The holder writes the relay into a file in its folder. The next holder reads that file, after a handover as after a login or a kill, and a handover carries no relay.

Reason: two sources of one value would need a rule for which one holds.

Cost: when the file could not be written, the holder after a handover uses the relay from before until the app tells it again, which the app does as soon as it reaches the second socket.

A file that cannot be read keeps no holder from its start, because the terminals need no relay. It is kept aside, as the records of the tabs are, and the holder has no relay until an app tells it one. The app does not say so: the text for `set-aside` says that the saved tabs could not be read, which would not be true here.

### The message is no act on trust

It is not signed and asks the person nothing. A relay opens no shell: the holder decides by its own records, and the relay can neither read nor change what passes. What another relay can do is hold frames and statements back, and see which devices connect. A program of the user that could send the message can edit the file of lines as well.

Rejected: a signed act. The question of the system would appear at each change of the file.

### The message comes with the version 4 of the protocol

A holder that does not know a message of the second socket closes that connection (`Fault::UnknownKind`, `crates/hanji-protocol/src/trust.rs:105`), and the app would open it anew each second and lose what the list of computers shows. The second socket agrees on no version. So the app sends `relay` only to a holder whose answer to its viewer connection named the version 4.

An app that is newer brings its newer holder, so this matters only where the handover was refused. The decision "Beside a holder of a version before hanji uses no relay and says so" gives what happens there.

Another unit that is open at the same time, `a-quick-terminal`, raises the protocol to 4 and the programs to 0.4.0 as well. The documents of this unit hold the numbers that follow `develop` at the commit in `base`. The unit that is merged second takes the next numbers, so those of this unit move, in the spec `holder` and in the code, when the other one is merged first.

### Keys and groups need no relay

`Reach` is taken apart: the Secure Enclave and the clocks are there from the start, and the relay with its TLS comes and goes. So the holder reads and makes the keys without a relay. Making 내 기기 or an organisation and setting the computer up anew work without one, and the text for a missing relay comes at `기기 추가`.

One rule parts the acts: what this computer does by itself, also with a signature of its own, works without a relay, and what another computer has to answer needs one. So making a member an administrator, renewing a place and letting a device of the organisation in work too, and so does going back to 이 컴퓨터. `켜기` of 다른 기기에서 열기 takes no answer of another computer and is refused all the same, for the reason that its own decision gives.

A new administrator and a renewed place are statements that the other computers have to get, as a removal is. While no relay is named the app therefore says of them:

> 다른 컴퓨터는 아직 이 변경을 몰라요. 연결되면 바로 알릴게요

It is the text for a removal with `변경` in the place of `제거`. Letting a device in is no statement: the list stays on this computer, and nothing of it is told to another one later. So the text does not stand there, where it would promise what does not happen.

Reason: these acts take a signature and no other computer. A removal and a turning off have to work on a computer whose line was deleted, and they need the keys and the records, which a holder without a relay does not read today.

Rejected: showing the text at these acts and doing nothing, so that a person writes the line first. It would refuse what hanji can do.

### The settings of 이 컴퓨터 show the relay

> 중계 서버 relay.example.org

This is the first line under the title `이 컴퓨터의 연결 설정` in the list of computers, above the texts on what is wrong and above 다른 기기에서 열기. It is a text without a button, and the relay is changed in the file alone. The host stands in the letters that the person wrote, without `wss://`, so that two computers whose lines differ in the scheme alone show one text.

Reason: the relay outlives the file that named it. It goes on under the default configuration and after the files were deleted, and no command prints it. A state that a person cannot see cannot be put right. A person opens this list when another computer is not reached, so whether both computers name one relay is answered where the question comes up.

Reason for the place: 다른 기기에서 열기 and each other thing of these settings goes over this relay. The first line stands in one place on each computer, however many devices and groups follow it, so that two computers are easy to compare. It is there also on a computer without keys, which has no row for 다른 기기에서 열기.

The app shows the relay that it knows itself and does not ask the holder. So the line is there also while the holder is not reached.

Where a relay is wanted and missing, the text for that stands in this place. Where nothing wants one, nothing stands there, so that a person who uses one computer does not read of a relay.

Labels that were dropped:

| Label | Why not |
| --- | --- |
| `중계 서버 주소` | The value shows that it is an address |
| `사용 중인 중계 서버` | The settings show what is so now, and no other relay stands beside it |
| `연결된 중계 서버` | Untrue while the computer is not connected to it |
| A sentence, such as `relay.example.org 중계 서버를 써요` | The host is there to be compared, and a sentence hides it among words |

Rejected: a line under 다른 기기에서 열기 or at the end. The devices and the groups between would move it, and a computer without keys has no such row.

Rejected: a row in the settings of the window. The relay would stand apart from the other computers, for which it is there.

### One text says that the relay is missing

> 중계 서버가 정해져 있지 않아서 다른 컴퓨터와 연결할 수 없어요. ~/.config/hanji/hanjirc에 set relay relay.example.org처럼 중계 서버 주소를 적어 주세요

It says what is so, and then what the person can do. It takes the place of the text of `WhyNot::RelayNotNamed`. The file is named with its folder, because the item `설정 파일 열기` of the menu opens `init.scm`, and because a person who never wrote a line has no such file yet.

Reason for one text: the cause and the way out are the same at each press.

Rejected: a text that names the act, such as that no code can be made. Five texts would say one thing.

### The text comes at the press, before anything opens

`기기 추가` opens no page that waits for a code, and `코드 입력` no field. A field that was open before the relay was taken away stays, and the entering of a code in it is a press that needs a relay. The text is a notice, which leaves by itself.

Reason: a page that cannot end well keeps the person waiting, and a code that was typed for nothing has to be typed again.

The settings of 이 컴퓨터 hold the text without a press, in the place of the relay, as long as one is wanted and missing. Reason: nobody presses anything when a line is deleted on a computer that is open to others, and there the person can see why nobody gets in.

### `켜기` without a relay leaves 다른 기기에서 열기 off

The press shows the text for a missing relay, and the system asks nothing.

Reason: the switch never says that a computer can be opened that cannot.

Rejected: turning it on and showing the text, so that the line can be written later without a second press. The switch would then say so until the line is there.

### Beside a holder of a version before hanji uses no relay and says so

> 터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. hanji를 종료하고 다시 열어 주세요

While a relay is named and the holder cannot be told it, each press that needs a relay shows this text and does nothing, also the choice of another computer, which the app could reach as a viewer. The settings of 이 컴퓨터 hold it in the place of the relay.

Reason: the switch would turn on and the settings would show a relay, while nobody can open the computer and nothing says so.

The holder is `터미널` in the text, as in the texts of the spec `window` for a holder that cannot be used. The way out is to open hanji again, because the app asks for the handover when it attaches (spec `holder`, "The app brings the newer holder").

The texts that hanji has do not fit:

| Text | Why not |
| --- | --- |
| `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` | Says that all goes on, and names nothing that the person can do |
| `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` | The new version is installed already |

### The text for a computer that is not connected stays as it is

The text does not name the relay as a thing to check. The README says that both computers name one relay, and the settings of 이 컴퓨터 show the relay at each of them.

Reason: the text names four things already, and a fifth would stand in each such text for a case that the list of computers answers, where the person chose the computer.

Cost: a person who changed the line at one computer alone does not find the cause in the text, and has to compare the settings of 이 컴퓨터 at both.

### A change of the relay is a cut, with an attempt at once

The app and the holder end what goes over the relay before. Where a connection is wanted, they connect to the new one as after a wake: at once, with the wait set back. A computer that is not open to others, has no removal to hand over and shows itself connects to nothing. A channel ends without a reason inside it, so each end treats it as cut, and all that the spec `remote` says of a cut holds: the terminals go on, the last rows stay faint, and the present screen comes by itself.

Reason: the person did not end their work on the other computer. An end with a reason would make them choose that computer again.

What the relay before had said is forgotten: a refusal, and that another connection took the place of this one (`channels.replaced`). Both speak of that relay alone. A change to none forgets them too, and a relay that is named again later is asked anew.

A choice that did not open yet and a pairing that is under way end with the texts for a cut that hanji has. Reason: a room of a pairing is an object of the relay before, and nobody can enter it at the new one.

Whether the relay is another one is judged by the host, without the case of its letters and without `wss://`. So a saved file that changes another line cuts nothing.

Rejected: keeping the connection to the relay before until the new one takes the device. The two computers would then be at two relays without a sign of it.

### Without a relay the notice of a cut says so

The text for a missing relay stands in the place of the time since the cut, as each reason does that waiting does not cure (`stands_in_the_place_of_the_time`, `others/why_not.rs:97`).

### A removal goes to each new relay

The holder marks each removal that a relay has (`is_at_the_relay`, `crates/hanji-holder/src/trusting/removals.rs:9`). The mark speaks of one relay, so the holder keeps with it which relay that is. A relay that comes into use gets each removal that is not marked for it, whatever was named in between. While no relay is named the mark stays, so a removal that the relay before took wants no connection then.

Reason: a new relay can hold an older record of the group, in which the removed device is a member. The relay would then pass its frames on, and a computer that was off during the removal would learn of it from nobody. A removal that the relay has already changes nothing there.

Cost: until the new relay has it, the app says again that the other computers do not know of the removal, also where they told that they do.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear? | `hanji-configuration` says what a relay is called. The app says which one the last configuration of the person named. The holder keeps it and connects | `lisp`: "The option `:relay` takes the name of a host"; `remote`: "The last configuration of the person names the relay"; `holder`: "The holder uses the relay that it was told last", "The next holder has the relay without an app" |
| Code | Are external values kept apart from internal assumptions? | A name is checked where the configuration is read, and again by the holder, which any program of the user can reach | `lisp`: "Another scheme, a path or a port", "A text that is no name"; `lines`: "A value that the option does not take"; `holder`: "Another program sends a name with a path" |
| Code | Does success also hold on the combined path? | A saved line goes through the configuration, the app and the second socket to a connection at the relay | `remote`: "Both computers name one relay", "The person writes the line" |
| Architecture | Who owns the data and the rules? | The last configuration of the person that was applied owns the relay. What the app and the holder have on disk are copies, which the next configuration of the person replaces | `holder`: "The file changes while no app runs"; `remote`: "The app starts with the default configuration" |
| Architecture | What is compatible? | A configuration without the option works as before. An app and a holder of the version before go on without the message. An earlier version of hanji leaves the line out and applies the rest, and refuses a Scheme file with `:relay` | `holder`: "The holder is of the version before", "The app is of the version before", "Programs of the version before use each socket"; `remote`: "A press needs a relay beside a holder of the version before" |
| Architecture | How far does a partial failure reach? | A relay that cannot be written to the disk is used until the holder ends, and by the app until the app ends. A file of the relay that cannot be read costs the relay alone, until an app tells it again. A line with a fault leaves this computer without a relay, and the rest of the file is applied | `holder`: "The disk takes no write", "The file of the relay cannot be read"; `remote`: "The line gets a fault" |
| Architecture | Does a later step put right what the product sent unfinished? | No. `wss://` before a host is taken from a person, and hanji sends the holder the host alone | `lisp`: "A host with the scheme that hanji uses" |
| Screen | Do the current state and the available actions match? | Each press that needs a relay answers at once. The settings of 이 컴퓨터 show the relay that is named, and say what is missing where one is wanted | `remote`: "What needs a relay says that none is named", "The settings of this computer show which relay is named", "The settings of this computer say that a relay is missing where one is wanted" |
| Screen | Does a change of state move only what the user asked to move? | The window keeps its tab, its rows and the place of the keyboard through a change of the relay. The default configuration changes the look and cuts no computer off. Another relay takes the place of the one before in the settings of 이 컴퓨터. The text for a missing relay is longer than the relay, so what stands under it moves down when it comes | `remote`: "Both computers go over", "The default configuration is chosen", "Another relay is named while the list is open", "The line is deleted and written again while the list is open" |
| Layout | Where does the relay stand, and what does it take from what is around it? | First in the settings of 이 컴퓨터, in one line, which is all that it takes. The text for a missing relay has the same place | `remote`: "A line named the relay", "A relay is wanted and none is named" |
| Content | Are the words those of the user? | `중계 서버` is the word of the other texts, and the label of the relay. The host stands as the person wrote it. The text for a missing relay gives the file and an example of the line | `remote`: "A line named the relay", "Another computer is chosen, or a way to one is opened" |
| Catalog | Which entries change? | None. The text for a missing relay stands in the notice and in the list of computers as they are, and the relay is a text of that list | |

## Risks

- A person who opens a computer from afar and edits its line there can cut themselves off: a fault in the line, a deleted line or another relay ends the connection over which they type, and nobody gets in until the line is right again at that computer.
- Deleted files keep the relay, and so does the choice of the default configuration. The person sees it in the settings of 이 컴퓨터, and turns it off with `set relay off` in a file that comes into force. The settings show the relay and do not say how it is turned off, which the README does.
- Where no relay is named while the default configuration is chosen by the item or by the argument, the text for a missing relay asks for a line that does nothing yet: a saved file comes into force only after the item was chosen again, or after a start without the argument.
- An app that could not bring its newer holder told that holder no relay. When the newer holder comes at a later start of the app with the default configuration, the app knows the relay and shows it, and the holder has none until a configuration of the person comes into force.
- Two apps of one user with two configurations tell one holder two relays. The holder uses the one that it was told last, and each app shows the one of its own configuration.
- The list of computers breaks a text at its spaces alone (`lines_within`, `crates/hanji-app/src/others/panel.rs`). By the widths that it reckons with, a host of more than 68 letters is wider than the list at its widest, and its end may not be read there.
- An example address in a text can be copied as it is. The relay is then not reached, and the text for that says so.
- The operator of a new relay has to list the group before it takes a device. Until then the app shows the identity of the group and says so, as today.
- Beside a holder of a version before, which reads and makes no keys, making 내 기기 or an organisation and setting the computer up anew still end with the text of today, "만들지 못했어요. 다시 시도해 주세요", and not with the text for a holder of a version before. This lasts until the newer holder takes over.
- A relay file that the holder kept aside is told to no viewer. The app tells the holder the relay again when it attaches, so the damaged file is felt only by a holder that starts without an app.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Whether the notice shows the whole text at the width of a usual window. It is one line and longer than most texts of hanji | A look at the built app at 1200 points, and at the least width |
| Whether the relay is found and read at the top of the settings of 이 컴퓨터, which stand under the list of the computers | A look at the built app with a group of several computers |
| That a computer is reached from another one over a real relay that a line names, and goes over to another one | Two Macs with two deployed relays. The tests use the relay of the tests on one computer |
| That the holder connects after a login at which no app is opened | A restart of a Mac that is open to others |
| Which scenarios only the tests of `swift/hanji/Tests` would show, which no workflow runs and which were not run | None. The window program gets the notice and the list as a drawn picture, and nothing of this unit is built in Swift. This is a reading of the scenarios and of the code, and no run |
| What Windows does with the item `컴퓨터 선택` and with a line of the relay on a PC | A look on a PC with Windows 11. That the item does nothing is known from the code alone |

## Domains read

The guide to the Lisp of hanji, and of `disciplines/design` the levels, software design, UI/UX, layout and content, all in the notes of the team that are kept outside this repository.

## Scenario review

One run searched the 32 requirements and the 155 scenarios of the six delta specs. It returned 156 clauses, 20 of them not shown or shown in part, and 8 behaviors that every scenario of their requirement passed.

A second run searched the requirement "The Lisp reaches nothing but the operations" of the spec `lisp` alone, which the delta took in after the first run because the app keeps the relay in a file that the requirement did not list. It returned 13 clauses, 3 of them not shown or shown in part, and 1 behavior that every scenario passed.

Ended: 2026-12-29T13:59:55Z

Ended: 2026-12-29T14:56:56Z

Cut:

- `remote`, "The configuration names the relay": split and reworded. It became "The last configuration of the person names the relay" and "Two devices meet at the relay that both name", because which relay is used and whether two devices reach each other are two behaviors. It names the last configuration of the person, and no longer the one in force.
- `remote`, "The last configuration of the person names the relay", scenarios "A line names a relay" and "No configuration of the person ever came into force": written. The first shows that no other relay is connected to, which "Both computers name one relay" showed beside the channel. No scenario showed the second.
- `remote`, "The configuration that comes does not work": moved from "A configuration without a relay ends the connections", because it shows that a configuration that did not come into force names nothing. Its THEN lost the configuration in force, which the spec `lisp` shows.
- `remote`, "The default configuration leaves the relay as it is": written, for the decision that the relay goes on under the default configuration. Its scenarios are "The default configuration is chosen", "The app starts with the default configuration" and "The last configuration of the person names none".
- `remote`, "The default configuration is chosen": moved there from "A configuration without a relay ends the connections" and turned round. The connections go on. It names the deleted files too, because the requirement treats both alike while the app runs.
- `remote`, "Without a relay hanji makes no attempt to connect", scenario "A computer is open to other devices": reworded and named "A computer is open and shows another one". No scenario showed that the app makes no attempt for a window that shows another computer.
- `remote`, "A removal waits": reworded. That the removal is in force went out, because "Something is taken away" shows it.
- `remote`, "What needs a relay says that none is named", scenarios "Another computer is chosen", "다른 기기에서 열기 is turned on", "A device is added" and "A code is to be typed": made one, "Another computer is chosen, or a way to one is opened", because one clause lists the presses and treats them alike. "The person connects again" stays apart, because it starts from a window that shows another computer.
- `remote`, "The settings of this computer say that a relay is missing where one is wanted", scenarios "The computer is open and names no relay" and "A removal has nowhere to go": made one, "A relay is wanted and none is named", because one clause lists both causes and treats them alike.
- `remote`, "Another relay takes the place of the one before while hanji runs": split. What the relay before had said became "What a relay said counts no more after a change of the relay", because going over and forgetting are two behaviors.
- `remote`, "Another relay takes the place of the one before while hanji runs": reworded. It says that the app and the holder do not go back, because "The new relay does not take the group" showed that and no sentence of this requirement held it.
- `remote`, "The holder goes over": reworded and named "The app and the holder go over", because no scenario showed the connection of the app.
- `remote`, "The attempt at the new relay fails": written, for the wait that is set back to the first.
- `remote`, "The relay before it had given the place to another connection": written, because no scenario showed that a replaced copy of the app connects to the new relay.
- `remote`, "A change of the relay cuts what goes over the one before it": split. A choice and a pairing under way became "A choice and a pairing under way end at a change of the relay", because they end for good and a channel comes back.
- `remote`, "The line is deleted": reworded and named "The line is deleted, or names `off`", because the requirement treats both alike. The text of the notice went out, because "No relay is named" shows it.
- `remote`, "The app says since when another computer is cut off", scenario "No relay is named": reworded. It names a configuration of the person, because the default configuration takes no relay away.
- `holder`, "The app tells the holder which relay the configuration names": reworded and named "The app tells the holder which relay the last configuration of the person names", for the decision on the default configuration.
- `holder`, "The default configuration comes into force" and "The app is opened with the default configuration": written, for the same decision.
- `holder`, "The holder is reached again": reworded. The default configuration is in force there, because the app still sends the relay of the last configuration of the person.
- `holder`, "The app tells the holder which relay the configuration names": split. "The message that names the relay is no act on trust" holds the sentence on trust, with "Another device sends it" and a sentence that the second socket alone takes the message, which no sentence held.
- `holder`, "The relay changes on a computer with a group": written, because no scenario showed that the message asks nothing and lets no device in.
- `holder`, "The holder keeps the relay that it was told last": split into "The holder uses the relay that it was told last" and "The next holder has the relay without an app", because the use of the last message and the relay on the disk are two behaviors.
- `holder`, "Two apps name two relays": written, for the words "whichever app sent it".
- `holder`, "Both speak the version 4": reworded. It names a configuration of the person, because the app sends no `relay` without one.
- `lisp`, "The option `:relay` takes the name of a host", scenario "A host": reworded. It names a host with a digit and a `-`, and one of a single part, because a check that refuses them passed every scenario of this spec.
- `lisp`, "Another scheme", "A path after the host" and "A port after the host": made one, "Another scheme, a path or a port", because one clause lists them and treats them alike.
- `lisp`, "A value that is no string": taken out. The requirement speaks of strings, and "A value that each of the other options refuses" shows a value that is none.
- `lisp`, "A value that each of the other options refuses": reworded. It names `#t` for `:relay`, which stood in the scenario that was taken out.
- `lisp`, "No relay in a Scheme file": written, because no scenario showed `#f`.
- `lines`, "A name that cannot be a relay": taken out. The clause on a value that the option does not take treats every option alike, the spec `lisp` shows each name that is refused and that `hanji check` prints the fault of a line.
- `lines`, "A value that the option does not take": reworded. It names `set relay https://relay.example.org`, for the scenario that was taken out.
- `windows`, "The name of a relay is read on Windows and not used yet": split into "The name of a relay is read on Windows as on macOS" and "hanji on Windows connects to no relay", because the reading and the missing connection are two behaviors.
- `windows`, "One file for both systems": reworded. It names a Scheme file too, which no scenario showed, and the connection went to "A line names a relay on Windows", which was written.
- `settings`: read against the shape, and nothing was cut.
- `remote`, "The settings of this computer show which relay is named": written, for the decision that the settings of 이 컴퓨터 show the relay. Its scenarios are "A line named the relay", "The settings are opened under the default configuration", "The computer is in no group, or its holder is not reached", "The person clicks on the relay" and "Another relay is named while the list is open", one for each clause.
- `remote`, "The settings of this computer say that a relay is missing where one is wanted": reworded. The text stands in the place in which a relay that is named is shown, and comes and goes while the list is open.
- `remote`, "A relay is wanted and none is named": reworded. The settings begin with the text and hold no host, for the place that the requirement gives it.
- `remote`, "Nothing wants a relay": reworded. The settings hold neither the text nor a host, because the place of the relay is empty there.
- `remote`, "The line is deleted and written again while the list is open": written, because no scenario showed that the text and the relay take each other's place in an open list.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `lisp`, "The option `:relay` takes the name of a host": The last part of the name is no number, also where the name is no address of four numbers. | none, a clause | A name whose last part is a number |
| `windows`, "The name of a relay is read on Windows as on macOS": On Windows `:relay` is checked in a Scheme file as on macOS. | none, a clause | A name that cannot be a relay in a Scheme file on Windows |
| `holder`, "The app tells the holder which relay the last configuration of the person names": The app sends `relay` each time a configuration of the person comes into force, also when it names the relay that was sent before. | none, a clause | A configuration with the same relay comes into force |
| `holder`, "The message that names the relay is no act on trust": A `relay` is not signed and takes no number. | none, a clause | The relay changes on a computer with a group |
| `holder`, "The message that names the relay is no act on trust": The holder takes a `relay` over the second socket alone, and from no viewer of this computer either. | none, a clause | A viewer sends it |
| `holder`, "The next holder has the relay without an app": When the write fails, the next holder has the relay that was written last, also after a handover. | The next holder reads that file, and so has the relay before an app tells it: after a login, after an end of the holder and after a handover, which carries no relay itself. | The disk takes no write |
| `holder`, "The next holder has the relay without an app": The file of the relay is damaged or cannot be read, and the holder does not start or takes no viewer. | A file that is damaged, has a form that the holder does not know, or cannot be read keeps no holder from its work: the holder starts, takes viewers and runs the terminals, and has no relay until an app tells it one. | The file of the relay cannot be read |
| `holder`, "The version 4 of the protocol brings the message that names the relay": Every other message has under the versions 2 and 3 the form that it had before the version 4, those of `report`, `send text` and the acts on trust included. | none, a clause | Programs of the version before use each socket |
| `holder`, "The version 4 of the protocol brings the message that names the relay": The holder speaks the versions 2 and 3 alone, a line names a relay, the person presses 켜기, and the switch turns on while nothing says that the holder never connects. | While a relay is named and the app is attached to such a holder of its own computer, each press that the requirement "What needs a relay says that none is named" lists does nothing but show the text for a holder of a version before in a notice, at once. | remote, "A press needs a relay beside a holder of the version before", "The settings are opened beside a holder of the version before" and "The newer holder takes over while the list is open", under the new requirement "hanji says that a holder of a version before uses no relay" |
| `remote`, "The last configuration of the person names the relay": The copy that the app uses when the files do not work is a configuration of the person too. | none, a clause | The app starts with the copy |
| `remote`, "The default configuration leaves the relay as it is": The relay goes on when the person took the files away while no app ran. | none, a clause | The app starts with the default configuration |
| `remote`, "What needs a relay says that none is named": The window shows another computer, no relay is named, and the choice of 이 컴퓨터 is refused. | So while no relay is named, a person can make 내 기기 and an organisation, set the computer up anew, make a member an administrator, renew a place, let a device of the organisation in, turn 다른 기기에서 열기 off, take a device off the list, remove a device, this computer too, and choose 이 컴퓨터 while the window shows another one. | The person goes back to 이 컴퓨터 without a relay |
| `remote`, "What needs a relay says that none is named": The field of 코드 입력 is open, a configuration without a relay comes into force, the person enters a code, and nothing or a text on the connection shows. | While no relay is named, a press of one of these does nothing but show the text for a missing relay in a notice, at once: a computer other than 이 컴퓨터 in the list of computers, 켜기 of 다른 기기에서 열기, 기기 추가, 코드 입력, the entering of a code in a field that was open before, and 지금 다시 연결. | A code is entered after the relay was taken away |
| `remote`, "What needs no relay works without one": While no relay is named, a person can remove this computer itself from an organisation. | none, a clause | This computer leaves an organisation |
| `remote`, "What needs no relay works without one": No relay is named, and the app refuses to make a member an administrator, to renew a place or to let a device of the organisation in. | An act that this computer does by itself, also one with a signature of its own, needs no relay. | The person signs for a member of the organisation |
| `remote`, "The settings of this computer say that a relay is missing where one is wanted": The text comes when a device is removed in the open list, and goes when 다른 기기에서 열기 is turned off there. | none, a clause | "A removal begins to wait while the list is open" and "다른 기기에서 열기 is turned off while the list is open" |
| `remote`, "Another relay takes the place of the one before while hanji runs": 다른 기기에서 열기 is off, the window shows 이 컴퓨터, no removal waits, a configuration names another relay, and the app or the holder begins a connection. | Where neither wants one, the change begins no connection. | Nothing wants a connection |
| `remote`, "What a relay said counts no more after a change of the relay": The relay refused the group, a configuration without a relay comes into force, and the settings go on saying what that relay said. | After each change of the relay, also one to none, two things that the relay before it said count no more: that it refused the group, and that it gave the place of this device to another connection. | The relay that refused the group is taken away and named again |
| `remote`, "A change of the relay cuts what goes over the one before it": The holder treats the channel as cut too, and counts the device as attached no longer. | none, a clause | The computer to which a device is attached goes over |
| `remote`, "A change of the relay cuts what goes over the one before it": The window shows the other computer again as soon as both computers are connected to one relay. | A window that shows another computer keeps its last rows and shows the notice of a cut, and shows that computer again without an act of a person as soon as both computers are connected to one relay, 60 seconds after that at the latest. | Both computers go over |
| `remote`, "A choice and a pairing under way end at a change of the relay": A pairing under way ends also when the relay changes at the device that entered the code. | none, a clause | The relay changes at the device that entered the code |
| `remote`, "A configuration without a relay ends the connections": A choice and a pairing under way end when a configuration without a relay comes into force, as at a change of the relay. | none, a clause | A choice or a pairing is under way when the relay is taken away |
| `remote`, "A removal goes to each relay that takes the place of another": The new relay gets each removal that this device signed, and not the newest alone. | none, a clause | The person removed two devices |
| `remote`, "A removal goes to each relay that takes the place of another": A relay took a removal, then no relay is named, then another one is, and the removal does not go to the new relay. | When another relay comes into use, the holder hands it each removal that this device signed and that this relay did not take yet, whatever was named in between. | No relay was named in between |
| `lisp`, "The Lisp reaches nothing but the operations": the app keeps the relay that a configuration of the person names in a file beside the copy | | "The relay of the person is kept" |
| `lisp`, the same: a configuration of the person that names no relay leaves the relay of the one before in the file, and the default configuration uses it again | "No relay is named where that configuration names none", of the requirement "The last configuration of the person names the relay" of `remote`; the requirement now says that the app keeps that it names none | "That the person names no relay is kept" |
| `lisp`, the same: `edit-configuration` has macOS open `init.scm`, and the scenario said only "a file" | | "What the names reach", which now names `init.scm` and no other file |

Asked:

- none was asked of a team member. Each of the 8 behaviors is answered by a decision of this design and stands under Added.

Dropped:

- `lisp`, "Options set what is not drawn by a part": The default configuration sets `:relay` to `#f`. lines, "The lines of the default configuration"
- `holder`, "The version 4 of the protocol brings the message that names the relay": The holder and the app speak the version 2 beside the versions 3 and 4. holder, "A viewer of the version before attaches", under "The version 2 of the protocol is spoken beside the version 3"
- `remote`, "The last configuration of the person names the relay": No relay is named where the last configuration of the person names none. remote, "The line is deleted, or names `off`", under "A configuration without a relay ends the connections"
- `remote`, "A cut connection comes back by itself": While no relay is named a device makes no attempt at all. remote, "A computer is open and shows another one" and "A change that would start an attempt", under "Without a relay hanji makes no attempt to connect"
- `lisp`, "The Lisp reaches nothing but the operations": no name outside the listed exceptions reads or writes a file, which "What the names reach" shows with one list of files for all names together and not name by name. The sentence and that list stand in the main spec as they are, and this unit adds one file to the list and changes nothing of which name reaches which file. Dropped by a reading of the lead session, without a scenario that shows it name by name

Not searched: the 24 additions above and the 3 of the second run, with the requirement "hanji says that a holder of a version before uses no relay" of the spec `remote`, which the sorting wrote.
