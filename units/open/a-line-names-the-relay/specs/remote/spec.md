# remote

## ADDED Requirements

### Requirement: The last configuration of the person names the relay

The app and the holder of a computer connect to the relay that the option `:relay` of the spec `lisp` names in the last configuration of the person that came into force, and to no other. The copy that the app uses when the files do not work is a configuration of the person too. No relay is named where that configuration names none, and where no configuration of the person ever came into force: hanji ships without the name of a relay. What the holder uses while no app runs is in the spec `holder`.

#### Scenario: A line names a relay

- **GIVEN** a computer in a personal group on which 다른 기기에서 열기 is on
- **WHEN** a configuration comes into force whose file of lines holds `set relay relay.example.org`, and the person chooses 회사 맥
- **THEN** the holder and the app are connected to `relay.example.org`, and to no other relay

#### Scenario: No configuration of the person ever came into force

- **GIVEN** a computer on which hanji was just installed, without a file of the configuration
- **WHEN** the person opens the app and presses 코드 입력
- **THEN** the notice shows the text for a missing relay, and neither the app nor the holder began a connection

#### Scenario: The configuration that comes does not work

- **GIVEN** this computer is open to other devices and connected to `relay.example.org`
- **WHEN** the person saves `init.scm` with a `)` missing and the file of lines without the line of the relay
- **THEN** the holder is still connected to `relay.example.org`

#### Scenario: The app starts with the copy

- **GIVEN** a computer that is open to other devices, whose holder has no relay, and an app that was ended and kept a copy of the last configuration that worked, which names `relay.example.org`
- **WHEN** the app is started with an `init.scm` that has a `)` missing, and the person chooses 회사 맥
- **THEN** the holder and the app are connected to `relay.example.org`

### Requirement: The default configuration leaves the relay as it is

While the default configuration is in force in the place of one of the person, the app and the holder go on with the relay that the last configuration of the person named, or with none where it named none, and no connection ends. That holds when the person chose the default configuration by the item of the menu or by the argument, when no configuration of the person works at the start of the app, and when the person took the files away.

#### Scenario: The default configuration is chosen

- **GIVEN** this computer is open to other devices, and the window shows 회사 맥, both over `relay.example.org`
- **WHEN** the person chooses 기본 설정 사용 in the menu, and in another case deletes the only file of the configuration
- **THEN** the default configuration comes into force, the holder is connected as before, and the channel to 회사 맥 is the same as before

#### Scenario: The app starts with the default configuration

- **GIVEN** a computer that is open to other devices and connected to `relay.example.org`, which the last configuration of the person named, and an app that was ended
- **WHEN** the app is started with `--default-configuration`, in another case with files that do not work and without a copy that works, and in a third one after the person deleted the only file of the configuration while no app ran, and the person chooses 회사 맥
- **THEN** the connection of the holder did not end, and the channel to 회사 맥 opens over `relay.example.org`

#### Scenario: The last configuration of the person names none

- **GIVEN** a computer whose holder was connected to `relay.example.org` until a configuration with `set relay off` came into force
- **WHEN** the person chooses 기본 설정 사용 in the menu
- **THEN** no connection to a relay is begun

### Requirement: Two devices meet at the relay that both name

A device opens another one over the relay that both name. Where the two name different relays, neither reaches the other.

#### Scenario: Both computers name one relay

- **GIVEN** 이 컴퓨터 and 회사 맥 in one personal group, both with `set relay relay.example.org` in the file of lines, and 다른 기기에서 열기 turned on at 회사 맥
- **WHEN** the person chooses 회사 맥
- **THEN** the channel opens over `relay.example.org`

#### Scenario: The computers name two relays

- **GIVEN** 이 컴퓨터 names `relay.example.org`, and 회사 맥 `other.example.org`
- **WHEN** the person chooses 회사 맥
- **THEN** no channel opens, and the app says the text for a computer that is not connected

### Requirement: Without a relay hanji makes no attempt to connect

While no relay is named, neither the app nor the holder opens a connection to one. That holds while 다른 기기에서 열기 is on, while the window shows another computer, while a removal was not handed over, and at each change that would start an attempt at once.

#### Scenario: A computer is open and shows another one

- **GIVEN** 다른 기기에서 열기 is on, the window shows 회사 맥, whose channel is cut, and no relay is named
- **WHEN** an hour passes
- **THEN** no name of a host was looked up and no connection was begun

#### Scenario: A removal waits

- **GIVEN** no relay is named
- **WHEN** the person removes a device from a group
- **THEN** no connection is begun, and the app says "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요"

#### Scenario: A change that would start an attempt

- **GIVEN** 다른 기기에서 열기 is on, and no relay is named
- **WHEN** the computer wakes, its network changes, or the person presses 지금 다시 연결
- **THEN** no connection is begun

### Requirement: What needs a relay says that none is named

While no relay is named, a press of one of these does nothing but show the text for a missing relay in a notice, at once: a computer other than 이 컴퓨터 in the list of computers, 켜기 of 다른 기기에서 열기, 기기 추가, 코드 입력, the entering of a code in a field that was open before, and 지금 다시 연결. The text is "중계 서버가 정해져 있지 않아서 다른 컴퓨터와 연결할 수 없어요. ~/.config/hanji/hanjirc에 set relay relay.example.org처럼 중계 서버 주소를 적어 주세요".

#### Scenario: Another computer is chosen, or a way to one is opened

- **GIVEN** the window shows 이 컴퓨터, which is in a personal group with 회사 맥, 다른 기기에서 열기 is off, and no relay is named
- **WHEN** the person chooses 회사 맥, presses 켜기, presses 기기 추가 and presses 코드 입력, one at a time
- **THEN** each time the notice shows the text at once, and the list of computers stays, with no page that waits for a code and no field for one
- **AND** the window goes on showing 이 컴퓨터, the system asks nothing, and 다른 기기에서 열기 is still off

#### Scenario: The person connects again

- **GIVEN** the window shows 회사 맥, whose channel is cut, and no relay is named
- **WHEN** the person presses 지금 다시 연결
- **THEN** the notice shows the text, and the rows of 회사 맥 stay faint

#### Scenario: A code is entered after the relay was taken away

- **GIVEN** the person pressed 코드 입력 while `relay.example.org` was named, and the field for the code is open
- **WHEN** a configuration of the person that names no relay comes into force, and the person enters a code
- **THEN** the notice shows the text at once, and no text on the connection to the internet or to the relay

#### Scenario: The person writes the line

- **GIVEN** the notice shows the text after a press of 기기 추가
- **WHEN** the person saves the file of lines with `set relay relay.example.org`, and presses 기기 추가 again within 2 seconds after it came into force
- **THEN** the page for the code opens, and a room is asked for at `relay.example.org`

### Requirement: hanji says that a holder of a version before uses no relay

A holder that does not speak the version 4 of the protocol cannot be told the relay, as the spec `holder` says, and uses none. While a relay is named and the app is attached to such a holder of its own computer, each press that the requirement "What needs a relay says that none is named" lists does nothing but show the text for a holder of a version before in a notice, at once. The settings of 이 컴퓨터 hold that text too, in the place in which they show a relay that is named, until a holder that speaks the version 4 takes over. The text is "터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. hanji를 종료하고 다시 열어 주세요".

#### Scenario: A press needs a relay beside a holder of the version before

- **GIVEN** a running holder that speaks the versions 2 and 3 alone, a new version that lies ready and fails in its trial, a configuration that names `relay.example.org`, and 다른 기기에서 열기, which is off
- **WHEN** the person presses 켜기, chooses 회사 맥, presses 기기 추가 and presses 코드 입력, one at a time
- **THEN** each time the notice shows the text at once, and no page and no field for a code opens
- **AND** the system asks nothing, 다른 기기에서 열기 is still off, and the window goes on showing 이 컴퓨터

#### Scenario: The settings are opened beside a holder of the version before

- **GIVEN** the holder and the configuration of the scenario before
- **WHEN** the person opens the list of computers
- **THEN** the settings of 이 컴퓨터 begin with the text, and "중계 서버 relay.example.org" is not there

#### Scenario: The newer holder takes over while the list is open

- **GIVEN** the settings of 이 컴퓨터 begin with the text, because the holder answered `busy` when the app asked for a handover
- **WHEN** the new version takes over
- **THEN** the settings show "중계 서버 relay.example.org" in the place of the text, without an act of the person, and a press of 코드 입력 opens the field for a code

### Requirement: What needs no relay works without one

An act that this computer does by itself, also one with a signature of its own, needs no relay. An act that another computer has to answer needs one, and so does 켜기 of 다른 기기에서 열기, which is there for other computers alone. So while no relay is named, a person can make 내 기기 and an organisation, set the computer up anew, make a member an administrator, renew a place, let a device of the organisation in, turn 다른 기기에서 열기 off, take a device off the list, remove a device, this computer too, and choose 이 컴퓨터 while the window shows another one. The holder makes and keeps the keys and the records as it does with a relay. Of a new administrator and of a renewed place the app says while no relay is named, as it does of a removal, that the others do not know of it: "다른 컴퓨터는 아직 이 변경을 몰라요. 연결되면 바로 알릴게요".

#### Scenario: A group is made

- **GIVEN** a computer without keys, and no relay is named
- **WHEN** the person presses 내 기기 만들기, in another case 조직 만들기, and confirms the question of the system
- **THEN** the group exists, and holds this computer

#### Scenario: The computer is set up anew

- **GIVEN** a computer in a personal group, and no relay is named
- **WHEN** the person sets the connection up anew and confirms it
- **THEN** the computer has new keys and is in no group

#### Scenario: Something is taken away

- **GIVEN** 다른 기기에서 열기 is on with 지수의 맥 on the list, 집 맥북 is in the personal group, and no relay is named
- **WHEN** the person takes 지수의 맥 off the list, removes 집 맥북, and turns 다른 기기에서 열기 off
- **THEN** each of the three is in force

#### Scenario: This computer leaves an organisation

- **GIVEN** a computer that is a member of an organisation group and no administrator of it, and no relay is named
- **WHEN** the person removes this computer from the organisation and confirms the question of the system
- **THEN** the computer is no member of it, and the app says "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요"

#### Scenario: The person signs for a member of the organisation

- **GIVEN** a computer that is an administrator of an organisation group with 회사 맥 and with 지수의 맥, whose place ends within 30 days, and no relay is named
- **WHEN** the person makes 회사 맥 an administrator, presses 연장 for the place of 지수의 맥, and lets 지수의 맥 in, and confirms each question of the system
- **THEN** each of the three is in force at this computer, and no notice shows the text for a missing relay
- **AND** the app says "다른 컴퓨터는 아직 이 변경을 몰라요. 연결되면 바로 알릴게요" of the new administrator and of the renewed place

#### Scenario: The person goes back to 이 컴퓨터 without a relay

- **GIVEN** the window shows 회사 맥, whose channel is cut, and no relay is named
- **WHEN** the person chooses 이 컴퓨터 in the list of computers
- **THEN** the window shows the tabs of 이 컴퓨터, and no notice shows the text for a missing relay

#### Scenario: The holder starts without a relay

- **GIVEN** a computer in a personal group, and no relay is named
- **WHEN** the holder ends, the next one starts, and the person opens the list of computers
- **THEN** the list holds the members of the group

### Requirement: The settings of this computer show which relay is named

While a relay is named, the settings of 이 컴퓨터 in the list of computers begin with "중계 서버" and the host of that relay, before 다른 기기에서 열기. The host stands there in the letters in which the last configuration of the person wrote it, and without `wss://`. While the default configuration is in force it stands there too, and so it does while this computer is in no group and while the app has no connection to the holder of its own computer. Beside a holder of a version before another text has its place, as the requirement "hanji says that a holder of a version before uses no relay" says. The relay is read there and not changed. When another relay is named while the list is open, the settings show that one, without an act of the person.

#### Scenario: A line named the relay

- **GIVEN** a computer on which 다른 기기에서 열기 is on, and a configuration in force whose file of lines holds `set relay wss://Relay.example.org`
- **WHEN** the person opens the list of computers
- **THEN** the settings of 이 컴퓨터 begin with "중계 서버 Relay.example.org", 다른 기기에서 열기 stands under it, and the text for a missing relay is not there

#### Scenario: The settings are opened under the default configuration

- **GIVEN** the last configuration of the person named `relay.example.org`
- **WHEN** the person chooses 기본 설정 사용 in the menu, in another case deletes the only file of the configuration, and in a third one starts the app with `--default-configuration`, and opens the list of computers
- **THEN** the settings of 이 컴퓨터 begin with "중계 서버 relay.example.org"

#### Scenario: The computer is in no group, or its holder is not reached

- **GIVEN** `relay.example.org` is named on a computer without keys, and in another case on one whose app has no connection to the holder of its own computer
- **WHEN** the person opens the list of computers
- **THEN** the settings of 이 컴퓨터 begin with "중계 서버 relay.example.org"

#### Scenario: The person clicks on the relay

- **GIVEN** the settings of 이 컴퓨터 show "중계 서버 relay.example.org"
- **WHEN** the person clicks on it
- **THEN** no field and no page opens, and the settings are as before

#### Scenario: Another relay is named while the list is open

- **GIVEN** the list of computers is open, and the settings of 이 컴퓨터 show "중계 서버 relay.example.org"
- **WHEN** a configuration that names `other.example.org` comes into force
- **THEN** the settings show "중계 서버 other.example.org" in its place, and the list stays open

### Requirement: The settings of this computer say that a relay is missing where one is wanted

While no relay is named and the holder of this computer would connect to one, because 다른 기기에서 열기 is on or because a removal of this device was not handed over, the settings of 이 컴퓨터 in the list of computers hold the text for a missing relay in the place in which they show a relay that is named. At any other time they do not hold it. The text comes and goes while the list is open, without an act of the person.

#### Scenario: A relay is wanted and none is named

- **GIVEN** the line of the relay was deleted while 다른 기기에서 열기 was on, and in another case 다른 기기에서 열기 is off and the person removed a device while no relay was named
- **WHEN** the person opens the list of computers
- **THEN** the settings of 이 컴퓨터 begin with the text, no host stands there, and 다른 기기에서 열기 is as it was

#### Scenario: Nothing wants a relay

- **GIVEN** 다른 기기에서 열기 is off, no removal waits, and no relay is named
- **WHEN** the person opens the list of computers
- **THEN** the settings of 이 컴퓨터 hold neither the text nor "중계 서버" with a host

#### Scenario: The line is deleted and written again while the list is open

- **GIVEN** 다른 기기에서 열기 is on, the list of computers is open, and the settings of 이 컴퓨터 show "중계 서버 relay.example.org"
- **WHEN** a configuration of the person that names no relay comes into force, and later one that names `relay.example.org`
- **THEN** the settings hold the text in the place of the relay after the first one, and "중계 서버 relay.example.org" in the place of the text after the second one

#### Scenario: A removal begins to wait while the list is open

- **GIVEN** 다른 기기에서 열기 is off, no removal waits, no relay is named, and the list of computers is open
- **WHEN** the person removes a device in the list
- **THEN** the settings of 이 컴퓨터 hold the text from then on, while the list stays open

#### Scenario: 다른 기기에서 열기 is turned off while the list is open

- **GIVEN** 다른 기기에서 열기 is on, no removal waits, no relay is named, and the list of computers is open with the text in the settings of 이 컴퓨터
- **WHEN** the person turns 다른 기기에서 열기 off
- **THEN** the text is gone, while the list stays open

### Requirement: Another relay takes the place of the one before while hanji runs

When a configuration that names another relay comes into force, the app and the holder of the computer end their connections to the relay before it within 1 second, and do not go back to it. Where a connection to a relay is wanted, each starts an attempt at the new one at once, with the wait set back to the first. The holder wants one while 다른 기기에서 열기 is on and while it has a removal to hand over, and the app while the window shows another computer that it connects to by itself. Where neither wants one, the change begins no connection. A configuration that names the same relay ends no connection.

#### Scenario: The app and the holder go over

- **GIVEN** a computer that is open to other devices, and whose window shows 회사 맥, both over `relay.example.org`
- **WHEN** a configuration that names `other.example.org` comes into force
- **THEN** within 1 second the connections of the app and of the holder to `relay.example.org` have ended, and each has begun an attempt at `other.example.org`

#### Scenario: Nothing wants a connection

- **GIVEN** a computer on which 다른 기기에서 열기 is off, whose person removed no device, and whose window shows 이 컴퓨터
- **WHEN** a configuration that names `other.example.org` in the place of `relay.example.org` comes into force, and an hour passes
- **THEN** neither the app nor the holder looked up `other.example.org` or began a connection to it

#### Scenario: The attempt at the new relay fails

- **GIVEN** the waits of a device had grown to 60 seconds at `relay.example.org`
- **WHEN** a configuration that names `other.example.org` comes into force, and the attempt that this starts fails
- **THEN** the device waits at most 1 second before the next attempt at `other.example.org`

#### Scenario: The configuration names the same relay

- **GIVEN** the window shows 회사 맥 over `relay.example.org`
- **WHEN** a configuration comes into force that has another size of the letters, and later one that names `wss://Relay.example.org`
- **THEN** no connection ends, and the channel to 회사 맥 is the same as before

#### Scenario: The new relay does not take the group

- **WHEN** a configuration that names `other.example.org` comes into force, and that relay refuses the group with `group not admitted`
- **THEN** the app says the text for a relay that does not take the group, and does not go back to the relay before it

### Requirement: What a relay said counts no more after a change of the relay

After each change of the relay, also one to none, two things that the relay before it said count no more: that it refused the group, and that it gave the place of this device to another connection. The app says neither any more, and neither keeps the device from the relay that is named next. A relay that is named again later is asked anew.

#### Scenario: The relay before it had refused the group

- **GIVEN** `relay.example.org` refused the group with `group not admitted`, and the next attempt is 60 seconds away
- **WHEN** a configuration that names `other.example.org` comes into force, and that relay takes the group
- **THEN** the holder is connected without waiting for the 60 seconds, and the settings of 이 컴퓨터 do not say any more that the relay does not take the group

#### Scenario: The relay that refused the group is taken away and named again

- **GIVEN** 다른 기기에서 열기 is on, `relay.example.org` refused the group with `group not admitted`, and the next attempt is 60 seconds away
- **WHEN** a configuration with `set relay off` comes into force, and 5 seconds later one that names `relay.example.org`
- **THEN** the settings of 이 컴퓨터 do not say any more after the first one that the relay does not take the group, and the holder begins an attempt at once after the second one

#### Scenario: The relay before it had given the place to another connection

- **GIVEN** a copy of the app shows 회사 맥, was told by `relay.example.org` that it was replaced by a second copy, and the second copy was ended since
- **WHEN** configurations that name `other.example.org` come into force at 이 컴퓨터 and at 회사 맥
- **THEN** the copy shows the present rows of 회사 맥 without a press of 지금 다시 연결, and does not say any more that hanji was opened once more on this computer

### Requirement: A change of the relay cuts what goes over the one before it

A channel over the relay before the change ends without a reason inside it, and both ends treat it as cut. The terminals of the computers go on. A window that shows another computer keeps its last rows and shows the notice of a cut, and shows that computer again without an act of a person as soon as both computers are connected to one relay, 60 seconds after that at the latest.

#### Scenario: Both computers go over

- **GIVEN** the window shows the third tab of 회사 맥 over `relay.example.org`
- **WHEN** configurations that name `other.example.org` come into force at 이 컴퓨터, and a minute later at 회사 맥
- **THEN** the rows are faint in between, and the window shows the third tab of 회사 맥 with its present rows within 60 seconds after both computers are connected to `other.example.org`, without an act of a person

#### Scenario: The computer to which a device is attached goes over

- **GIVEN** 집 맥북 is attached to this computer over `relay.example.org`, and the app on this computer shows "집 맥북에서 보고 있어요"
- **WHEN** a configuration that names `other.example.org` comes into force at this computer
- **THEN** within 2 seconds the holder counts 집 맥북 as attached no longer and the text is gone, and the terminals go on

#### Scenario: One computer alone goes over

- **GIVEN** the window shows 회사 맥 over `relay.example.org`
- **WHEN** a configuration that names `other.example.org` comes into force at 회사 맥 alone, and 3 minutes pass
- **THEN** the program in the tab of 회사 맥 runs on, and the notice says "회사 맥과 3분 전에 연결이 끊겼어요. 다시 연결하고 있어요"

### Requirement: A choice and a pairing under way end at a change of the relay

A choice of a computer that did not open yet, and a pairing that is under way, end at a change of the relay as they do when the connection to the relay is cut.

#### Scenario: A pairing is under way

- **GIVEN** the page of 기기 추가 shows a code of a room at `relay.example.org`
- **WHEN** a configuration that names `other.example.org` comes into force
- **THEN** the pairing ends, the page says "중계 서버와 연결이 끊겨서 추가를 마치지 못했어요. 인터넷 연결을 확인하고 새 코드로 다시 시도해 주세요", and neither device changed

#### Scenario: The relay changes at the device that entered the code

- **GIVEN** 집 맥북 entered the code of 회사 맥 in a room at `relay.example.org`, and 회사 맥 asks its person whether to add it
- **WHEN** a configuration that names `other.example.org` comes into force at 집 맥북
- **THEN** the pairing ends, 집 맥북 says "추가를 마치지 못했어요. 새 코드를 만들어 다시 입력해 주세요", and neither device changed

#### Scenario: A choice is under way

- **GIVEN** the person chose 회사 맥 at 이 컴퓨터, and its tabs are not there yet
- **WHEN** a configuration that names `other.example.org` comes into force
- **THEN** the choice is over, the app says the text for a computer that is not connected, and the window goes on showing 이 컴퓨터

### Requirement: A configuration without a relay ends the connections

When a configuration of the person that names no relay comes into force after one that names a relay, the app and the holder end their connections to it within 1 second, and what goes over them ends as at a change of the relay. When a relay is named again, the window shows that computer again without an act of a person.

#### Scenario: The line is deleted, or names `off`

- **GIVEN** the window shows 회사 맥, and this computer is open to other devices
- **WHEN** the person saves the file of lines without the line of the relay, and in another case with `set relay off`
- **THEN** within 1 second after that configuration came into force the app and the holder have no connection to a relay, and the rows of 회사 맥 are faint

#### Scenario: A choice or a pairing is under way when the relay is taken away

- **GIVEN** the person chose 회사 맥 at 이 컴퓨터, and its tabs are not there yet, and in another case the page of 기기 추가 shows a code of a room at `relay.example.org`
- **WHEN** a configuration with `set relay off` comes into force
- **THEN** the choice is over, the app says the text for a computer that is not connected, and the window goes on showing 이 컴퓨터
- **AND** in the other case the pairing ends, the page says "중계 서버와 연결이 끊겨서 추가를 마치지 못했어요. 인터넷 연결을 확인하고 새 코드로 다시 시도해 주세요", and neither device changed

#### Scenario: The line is written again

- **GIVEN** the window shows 회사 맥 faint since the line of the relay was deleted
- **WHEN** the person saves the file of lines with the line in it again, and 회사 맥 is connected to that relay
- **THEN** the window shows the present rows of 회사 맥 without a press of 지금 다시 연결

#### Scenario: The line gets a fault

- **GIVEN** this computer is open to other devices and connected to `relay.example.org`
- **WHEN** the person saves the file of lines with `set relay relay.example.org/`
- **THEN** the line is left out as the spec `lines` says, and the holder has no connection to a relay

### Requirement: A removal goes to each relay that takes the place of another

When another relay comes into use, the holder hands it each removal that this device signed and that this relay did not take yet, whatever was named in between. That holds also where 다른 기기에서 열기 is off and where the relay before it had the removal.

#### Scenario: The relay before it had the removal

- **GIVEN** a computer on which 다른 기기에서 열기 is off, and whose person removed a lost laptop while `relay.example.org` was named and took the removal
- **WHEN** a configuration that names `other.example.org` comes into force, whose record of the group lacks the removal
- **THEN** `other.example.org` gets the removal, and the connection of the holder is ended after that

#### Scenario: The person removed two devices

- **GIVEN** a computer whose person removed a lost laptop and later a second one, and `relay.example.org` took both removals
- **WHEN** a configuration that names `other.example.org` comes into force, whose record of the group lacks both
- **THEN** `other.example.org` gets both removals

#### Scenario: No relay was named in between

- **GIVEN** a removal that `relay.example.org` took, and a configuration with `set relay off` that came into force after that
- **WHEN** a configuration that names `other.example.org` comes into force
- **THEN** `other.example.org` gets the removal

#### Scenario: The new relay does not answer

- **GIVEN** a removal that `relay.example.org` took
- **WHEN** a configuration that names `other.example.org` comes into force, and that relay does not answer for 10 minutes
- **THEN** the app says "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요" in that time, and the relay has the removal within 60 seconds after it answers

## MODIFIED Requirements

### Requirement: A cut connection comes back by itself

After a cut a device connects again without an act of a person, and without a new pairing. It waits up to 1 second before the first attempt, doubles the longest wait after each failure up to 60 seconds, and draws each wait at random between half of the longest wait and the whole. A connection that held for 60 seconds sets the wait back to the first. A refusal with a reason is a failure like the others, and the app shows its reason in the place of the notice of a cut. A device whose record holds its own removal makes no attempt for that group, except to hand over a removal that it signed itself and that the relay does not have yet. While no relay is named a device makes no attempt at all, as the requirement "Without a relay hanji makes no attempt to connect" says.

#### Scenario: Attempt after attempt fails

- **WHEN** a connection is cut, and the seven attempts after it fail
- **THEN** the longest waits before these attempts are 1, 2, 4, 8, 16, 32 and 60 seconds, and the longest wait after the seventh is 60 seconds

#### Scenario: Many devices wait

- **WHEN** 1,000 waits are drawn while the longest wait is 60 seconds
- **THEN** each is between 30 and 60 seconds, and they are spread over the whole of that range

#### Scenario: The relay refuses the group

- **GIVEN** the relay refuses a holder with `group not admitted`
- **WHEN** the operator lists the group a day later
- **THEN** the holder is connected within 60 seconds after that, without an act of a person
- **AND** until then the app says that the relay does not take the group

#### Scenario: A removed device waits for its next attempt

- **WHEN** a device gets the removal of itself
- **THEN** it makes no further attempt for that group

#### Scenario: A device removes itself while the relay does not answer

- **GIVEN** the relay does not answer
- **WHEN** a member of an organisation group removes itself, and the relay answers again 10 minutes later
- **THEN** the device goes on with its attempts until the relay has the removal, and makes none for that group after that

#### Scenario: The relay is replaced by a new version

- **GIVEN** a viewer is attached to a holder
- **WHEN** the relay cuts all its connections and takes new ones at once
- **THEN** both ends are connected and the channel is open again within 5 seconds, with no question to a person

#### Scenario: The relay is gone for an hour

- **WHEN** the relay does not answer for an hour
- **THEN** the device makes at most 130 attempts in that hour, and is connected within 60 seconds after the relay answers again

#### Scenario: The line drops every few seconds

- **WHEN** each connection is cut 5 seconds after it was made
- **THEN** the waits go on growing up to 60 seconds

#### Scenario: A connection held for a minute

- **GIVEN** the waits of a device had grown to 60 seconds
- **WHEN** its next connection holds for 60 seconds and is cut then
- **THEN** it waits at most 1 second before the first attempt

### Requirement: The app says since when another computer is cut off

While a cut channel is not open again, the app shows the last rows faint and without a cursor, and a notice with the name of the computer and the time since the cut: `방금` under one minute, then whole minutes, and from 60 minutes on whole hours. The list of the computers offers the button 지금 다시 연결 beside that computer. When the other computer or the relay refuses the reconnection with a reason, the notice says that reason in the place of the time, and while no relay is named, the text for a missing relay.

#### Scenario: The reconnection is refused

- **GIVEN** the channel to 회사 맥 is cut
- **WHEN** 회사 맥 refuses the new one with `not let in`, `not a member` or `version not supported`
- **THEN** the notice says why 회사 맥 cannot be opened, and no longer that the app is connecting again

#### Scenario: The relay refuses the reconnection

- **GIVEN** the channel to 회사 맥 is cut
- **WHEN** the relay refuses the new connection with `group not admitted`
- **THEN** the notice says "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요" in the place of the time since the cut

#### Scenario: The connection is cut

- **WHEN** the channel to 회사 맥 was cut 3 minutes ago
- **THEN** the shown rows are faint and without a cursor
- **AND** the notice says "회사 맥과 3분 전에 연결이 끊겼어요. 다시 연결하고 있어요", and the list of the computers has 지금 다시 연결 beside 회사 맥

#### Scenario: The cut grows from seconds to hours

- **WHEN** the channel to 회사 맥 was cut 59 seconds ago, and later 119 minutes ago
- **THEN** the notice says "회사 맥과 방금 연결이 끊겼어요. 다시 연결하고 있어요", and later "회사 맥과 1시간 전에 연결이 끊겼어요. 다시 연결하고 있어요"

#### Scenario: The channel is open again

- **WHEN** the channel is open again
- **THEN** the present rows and the cursor are shown, and the notice is gone

#### Scenario: No relay is named

- **GIVEN** the channel to 회사 맥 is cut
- **WHEN** a configuration of the person that names no relay comes into force
- **THEN** the notice says the text for a missing relay in the place of the time since the cut
