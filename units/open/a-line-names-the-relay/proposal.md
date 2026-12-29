# A line names the relay

## Why

Two computers with hanji reach each other through a relay. An installed copy of hanji does not know one: the address was a value of the build, and no build is given it. So a person who installs hanji cannot connect two computers, and is not told why. Making 내 기기 ends with "이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요", and trying again changes nothing.

One public build serves each group. The address therefore belongs to the person who installs hanji, who names the relay of their group.

## What Changes

- **The option `relay` is new**: `set relay relay.example.org` in the file of lines, and `:relay "relay.example.org"` in Scheme. `off`, and `#f` in Scheme, means none, which is what the default configuration has. The address can have `wss://` before it.
- **A name that cannot be a relay is refused where the configuration is checked**: another scheme, a path, a port, an address made of numbers, or a word that is no name of a host. The fault has the place of the line, as each other bad value.
- **Where no relay is named, hanji says so at the press that needs one**, with the line to write: choosing another computer, `켜기` of 다른 기기에서 열기, `기기 추가`, `코드 입력` and `지금 다시 연결`. It makes no attempt to connect.
- **What needs no relay works without one**: making 내 기기 or an organisation, setting the computer up anew, making a member an administrator, renewing a place, letting a device of the organisation in, going back to 이 컴퓨터, and each act that takes something away. Today the first three fail.
- **A saved change of the line is in force while hanji runs.** The connections go over to the new relay at once. A window that shows another computer keeps its last rows and shows that computer again by itself, as after a cut.
- **The default configuration leaves the relay as it is.** While it is in force in the place of a configuration of the person, the relay that the last configuration of the person named goes on. So a person who turns to it because a look or a file is wrong keeps the way to and from the other computers. `set relay off`, or a file that loads without the line, turns the relay off.
- **The settings of 이 컴퓨터 show the relay.** Under the list of computers, above 다른 기기에서 열기, stands `중계 서버 relay.example.org`, also while the default configuration is in force and after the files were deleted. It is read there and changed in the file. Where a relay is wanted and none is named, the text for a missing relay stands in that place.
- **The holder keeps the relay that the app told it last**, so a computer can be opened after a login at which nobody opened the app.
- **`HANJI_RELAY` is gone from the build.**

On Windows the line is read and checked, so that one file serves both systems. Nothing there connects to a relay yet.

## What it costs

- Both computers have to name the same relay. When a person changes the line at one of them, the other is not reached until its line is changed too, at that computer or through another way. The text for a computer that is not connected does not name this cause: the person compares the relay that each of the two shows.
- A line of the relay that has a fault is left out, as each line with a fault is, and the computer then has no relay. A person who opens that computer from afar loses it until somebody corrects the line there.
- The protocol gets a version and the programs with it, because the app tells the holder something new. An app that could not bring its newer holder cannot tell the older one the relay, and that holder uses none. Each press that needs a relay then does nothing but say so, with what the person can do, and the settings of 이 컴퓨터 hold the same text.

## What stays out

- A relay that hanji ships or offers.
- More than one relay, and one relay for each group.
- A port other than 443.
- A connection to a relay on Windows.
- A row for the relay in the settings of the window, and a way to change it in the settings of 이 컴퓨터.
- A name of a relay that travels with the code of a pairing.

## Capabilities

### Modified Capabilities

- `lines`: the line `set relay`, its host in quotes, and what `hanji lines` prints.
- `lisp`: the option `:relay` and what it takes.
- `remote`: which relay is used, also under the default configuration, where a person sees which one it is, what they see without one, and what a change of it does.
- `holder`: how the holder learns of the relay and keeps it, and the version 4 of the protocol.
- `settings`: the relay is written in a file.
- `windows`: the option is read there and not used yet.

## Impact

- `crates/hanji-configuration`: the option, its line and its check.
- `crates/hanji-protocol`: the message `relay` of the second socket, the version 4 and its entry in the list of the versions.
- `crates/hanji-holder`: the relay in a file that the next holder reads, also after a handover, connections that end and begin with another relay, and keys that are read and made without one.
- `crates/hanji-app`: telling the holder, the relay kept beside the copy of the last configuration, the relay in the settings of 이 컴퓨터, the text for a missing relay and the one for a holder of a version before, both there and at each press, and the ways to a relay that change with the configuration.
- `configuration/`: the default value, and the option in the values of the examples.
- `README.md`: the line, that both computers name one relay, where hanji shows it, and how the relay is turned off: with `set relay off`, or by taking the line out of a file that loads, and not by the default configuration.
- `Cargo.toml`: the version of the programs.
- `relay/`, `swift/`, `crates/hanji-window`, `crates/hanji-engine`, `crates/hanji-channel`, `crates/hanji-trust`, `catalog/` and `web/`: nothing changes.
