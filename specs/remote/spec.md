# remote

## Purpose

A person opens the terminals of one computer from another computer, without a VPN, through a relay that can neither read nor change what passes. What opens a shell is the key of a device and the approval of a person. This spec says how a device gets its keys, joins the devices of a person or of an organization, is let in by a computer and is removed, how the channel between two devices behaves, what the relay does and learns, and what happens after a cut or a loss.

The words of this spec:

- A device is a computer that holds the keys of hanji. The holder is the process of a computer that owns its terminals, and a viewer is a process that attaches to a holder; both are in the spec `holder`, with the viewer protocol that they speak.
- A group is a set of devices that may reach each other. A personal group holds the devices of one person, and an organization group holds the devices of the members of one organization.
- The record of a group is the set of its statements. A statement is signed by a device of the group and founds the group, approves a device, makes an administrator, renews devices or removes a device.
- A member is a device that the record of a group admits at this moment.
- The approving device is the member at which a person lets a new device in.
- A channel is the encrypted connection between a viewer on one device and the holder of another, through the relay.
- A computer is open to other devices when its person turned that on. Its list is the set of devices of the organization that its person let in.
- An act on trust is a change of who may open a computer, or the end of a channel, that a person makes at that computer. The requirement on handing acts over lists them. The second socket, over which the holder takes them, is in the spec `holder`.

The tabs that a viewer shows are in the spec `tabs`, and what a notice is and how it leaves is in the spec `window`.

## Requirements

### Requirement: A device holds keys that do not leave it

When a person first sets up remote access on a computer, hanji makes a device key, with which the device proves itself, and an approval key, with which it signs statements. Both are held by the Secure Enclave of the computer, and no operation of hanji gives out their private parts. What hanji stores of them works on that computer alone.

#### Scenario: Remote access is set up

- **WHEN** a person sets up remote access on a computer with a Secure Enclave
- **THEN** the computer has a device key and an approval key that differ, and its Secure Enclave made and holds the private part of each
- **AND** the files of hanji hold neither private part in a form that another computer can use

#### Scenario: The files are copied to another computer

- **GIVEN** the files of hanji of a device were copied to a second computer
- **WHEN** hanji starts on the second computer
- **THEN** it reports `keys of another computer`, opens no channel and offers to set up remote access anew
- **AND** the terminals of the second computer work as before

#### Scenario: The device proves itself and signs a statement

- **WHEN** a device answers a challenge of the relay and signs the approval of another device
- **THEN** the answer verifies with its device key alone, and the approval with its approval key alone

#### Scenario: What hanji gives out is searched

- **WHEN** what the commands, the sockets and the logs of hanji gave out during a pairing and a session is searched for the two private parts
- **THEN** neither is found

### Requirement: The channel key opens nothing by itself

hanji also makes a channel key, which it uses for channels alone. Its private part lies in a file that the user alone can read. Without the device key of the same device it opens no channel.

#### Scenario: The channel key is made

- **WHEN** remote access was set up
- **THEN** the channel key differs from the device key and the approval key, and a process of another user than root cannot read its file

#### Scenario: The file of the channel key is copied

- **GIVEN** a program on a second computer has a copy of the channel key of a member
- **WHEN** it asks for a channel in the name of that member
- **THEN** no channel opens

### Requirement: Keys are made anew only after the person was told what is lost

While a computer is a member of a group, hanji makes new keys only after the app, or `hanji device reset`, named each group in which the computer loses its place by them, and the person confirmed that in the window or gave the command the option for it. A computer with new keys is in no group, its list is empty, and 다른 기기에서 열기 is off.

#### Scenario: The person cancels the setting up anew

- **GIVEN** a computer that is a member of a personal group and of the organization group 플랜드
- **WHEN** its person sets up remote access again and cancels, and in another case runs `hanji device reset` without its option
- **THEN** the app, or the command, named both groups, and the keys and the places are as they were

#### Scenario: The person confirms the setting up anew

- **GIVEN** a computer that is a member of a group, with a device on its list and 다른 기기에서 열기 on
- **WHEN** its person sets up remote access again and confirms, and in another case runs `hanji device reset` with its option
- **THEN** it has new keys and is in no group, its list is empty, and 다른 기기에서 열기 is off

### Requirement: A computer without a Secure Enclave has no remote access

hanji refuses to set up remote access on a computer without a Secure Enclave, with the result `no secure enclave`. It does not fall back to a key that can be copied.

#### Scenario: The computer has no Secure Enclave

- **WHEN** a person sets up remote access on a computer without a Secure Enclave
- **THEN** the result is `no secure enclave`, and the app says "이 컴퓨터에는 Secure Enclave가 없어서 다른 기기와 연결할 수 없어요"
- **AND** no key is made, and the terminals of the computer work as before

### Requirement: The app hands an act on trust to the holder of its own computer

The app gives each act on trust to the holder of the computer that it runs on, over the second socket of the spec `holder`, whichever holder its window shows. That spec says who may connect there and what the holder does with an act that fails its check. The acts are these:

| Act | Carries | Signed |
| --- | --- | --- |
| A statement | The statement: a group founded, a device approved or removed, an administrator made, places renewed | yes |
| Joining a group | The record that a pairing brought | yes |
| Joining a personal group and turning 다른 기기에서 열기 on | The record that a pairing brought | yes |
| Letting a device of the organization in | The identity of the device | yes |
| Turning 다른 기기에서 열기 on | Nothing more | yes |
| Turning 다른 기기에서 열기 off | Nothing more | no |
| Taking a device off the list | The identity of the device | no |
| Ending the channel of a device | The identity of the device | no |

#### Scenario: The window shows another computer

- **GIVEN** the window of the app at 집 맥북 shows the holder of 회사 맥
- **WHEN** the person turns 다른 기기에서 열기 off for 집 맥북
- **THEN** the holder of 집 맥북 is no longer open to other devices, and nothing of the act passes in the channel to 회사 맥

#### Scenario: Each act is handed over

- **GIVEN** the window of the app at 집 맥북 shows the holder of 회사 맥
- **WHEN** the person at 집 맥북 does each act of the table
- **THEN** the holder of 집 맥북 gets each one over its second socket with what the table names, signed where the table says yes and without a signature elsewhere
- **AND** nothing of an act passes in the channel to 회사 맥

### Requirement: An act is shown as done only after the holder took it

The app shows an act on trust as done after the holder answered `accepted`. When the holder gives no number for a signed act or no answer to an act within 10 seconds, the app says that it does not know whether the act is in force, and hands it over again only when the person does it again.

#### Scenario: The holder takes the act

- **WHEN** the person turns 다른 기기에서 열기 on, and the holder answers the act with `accepted` after 5 seconds
- **THEN** the app does not show it as on in these 5 seconds, and shows it as on from the answer on

#### Scenario: The holder does not answer

- **WHEN** the person turns 다른 기기에서 열기 off, and the holder of this computer cannot be reached
- **THEN** the app does not show it as off, and says "적용됐는지 확인하지 못했어요. 잠시 뒤에 다시 시도해 주세요"
- **AND** when the holder is reached again, the app shows the state that the holder tells

#### Scenario: The holder gives no number or no answer in time

- **WHEN** the person turns 다른 기기에서 열기 on and the holder gives no number within 10 seconds, and later turns it on again and the holder gives a number and no answer to the act within 10 seconds
- **THEN** the app says "적용됐는지 확인하지 못했어요. 잠시 뒤에 다시 시도해 주세요" each time, and does not show it as on
- **AND** it asks for no further number and hands over no further act until the person turns 다른 기기에서 열기 on once more

### Requirement: The signature of an act covers the number that the holder gave for it

A signed act carries the number that the holder gave for it, as the spec `holder` says, and a signature of the approval key of the computer of that holder that covers the act and the number.

#### Scenario: The number of a signed act is changed

- **WHEN** a program puts a new number of the holder into an act that was signed for another number, and hands it over
- **THEN** it gets `act-refused` with `not signed`

#### Scenario: The act is changed, or another computer signed it

- **WHEN** a program puts another device into a signed act that lets a device in and keeps its number, or hands over an act with a number of this holder that the approval key of another member signed
- **THEN** it gets `act-refused` with `not signed`

#### Scenario: A signed act comes without a number

- **WHEN** a program hands over a signed act that turns 다른 기기에서 열기 on and holds no number
- **THEN** the act is not carried out, and its connection is closed, as the spec `holder` says of a faulty act

### Requirement: A statement from another device is taken without a check of its number

A statement holds the number in itself, and a device that gets the statement from another device does not check the number.

#### Scenario: A statement reaches another member

- **WHEN** a statement that one holder took with its number arrives at another member a day later
- **THEN** the other member takes it into its record, and the statement still holds the number of the first holder under its signature

### Requirement: An act on trust that fails its check is refused with a reason

An act that fails one of these checks gets `act-refused`, as the spec `holder` says, with the first reason that fits:

| Reason | The check that failed |
| --- | --- |
| `not signed` | A signed act has a signature of the approval key of this computer over this act and its number |
| `number not valid` | The holder takes the number of a signed act, as the spec `holder` says |
| `not allowed to sign` | This device may sign the statement in its group |
| `not a member` | The device to let in is a member of the organization group of this computer, and the device that a statement makes an administrator, renews or removes was approved in its group |
| `record not valid` | The record of the group to join founds that group and admits this device |
| `already in a group` | This device founds or joins its first group of that kind |
| `device was removed` | The device that a statement approves, makes an administrator, renews or removes was not removed from the group |
| `name not allowed` | The name of the device to approve, or of the group to found, keeps the bounds of a name |
| `group is full`, `record is full` | The statement fits into the bounds of a record |
| `not saved` | The change of an act that gives trust is on disk, as the spec `holder` says |

#### Scenario: The signature is of another key

- **WHEN** a program of the user hands over an act that turns 다른 기기에서 열기 on, signed by a key of its own
- **THEN** it gets `act-refused` with `not signed`, and the computer is not open to other devices

#### Scenario: The act was taken before

- **GIVEN** the person turned 다른 기기에서 열기 on and then off again
- **WHEN** a program of the user hands over the signed act of the turning on once more
- **THEN** it gets `act-refused` with `number not valid`, and the computer is not open to other devices

#### Scenario: The device may not sign the statement

- **WHEN** a member of an organization group that is no administrator hands its holder an approval that it signed
- **THEN** it gets `act-refused` with `not allowed to sign`, and the record is as it was

#### Scenario: The device to let in is a stranger

- **WHEN** the person lets in a device whose removal from the organization group arrived just before
- **THEN** the app gets `act-refused` with `not a member`, and the list is as it was

#### Scenario: The record does not admit this computer

- **WHEN** a program hands over a signed act to join a group with a record that does not found that group, or that does not admit this device
- **THEN** it gets `act-refused` with `record not valid`, and this device is in no new group

#### Scenario: Two checks fail

- **WHEN** a member of an organization group that is no administrator hands its holder an approval that it signed for a number that the holder already took
- **THEN** it gets `act-refused` with `number not valid`

#### Scenario: Two other checks fail

- **WHEN** a program hands over an act whose signature does not hold and whose number the holder already took, and an administrator the approval of a removed device in a group of 64 members
- **THEN** the first gets `act-refused` with `not signed`, and the second with `device was removed`

#### Scenario: The group or the record does not take the statement

- **WHEN** the app hands over the joining of a second personal group, the approval of a removed device, the approval of a sixty-fifth member, and an approval into a record of 768 statements
- **THEN** it gets `act-refused` with `already in a group`, `device was removed`, `group is full` and `record is full`, in this order

#### Scenario: A statement is about a device that is not in the group

- **WHEN** an administrator hands over statements that make an administrator of a device that the group never approved, renew it and remove it, and then the same three about a removed device
- **THEN** it gets `act-refused` with `not a member` for the first three and with `device was removed` for the others, and the record is as it was

### Requirement: A person reads why an act was refused

When the holder refuses an act of the app, the app shows the state before the act and says why it was not applied. The text for `number not valid` is in the requirement on a confirmation that no longer counts. The others are these:

| Reason | Text |
| --- | --- |
| `not signed` | 이 컴퓨터에서 확인한 요청이 아니라서 적용하지 못했어요. 다시 시도해 주세요 |
| `not allowed to sign` | 조직의 관리자만 할 수 있어요. 관리자에게 요청해 주세요 |
| `not a member` | 이 그룹에 없는 기기라서 적용하지 못했어요. 기기 목록을 다시 확인해 주세요 |
| `record not valid` | 받은 그룹 정보가 맞지 않아서 참여하지 못했어요. 새 코드로 다시 시도해 주세요 |
| `already in a group` | 이미 다른 그룹에 참여한 컴퓨터예요. 그룹을 바꾸려면 이 컴퓨터의 연결 설정을 새로 해 주세요 |
| `device was removed` | 그룹에서 제거한 기기예요. 그 기기에서 연결 설정을 새로 하면 다시 추가할 수 있어요 |
| `name not allowed` | 이름은 1자부터 64자까지 쓸 수 있어요. 이름을 바꿔 주세요 |
| `group is full` | 한 그룹에는 기기를 64대까지 추가할 수 있어요. 쓰지 않는 기기를 제거해 주세요 |
| `record is full` | 이 그룹에는 더 추가할 수 없어요. 새 그룹을 만들어 주세요 |
| `not saved` | 저장하지 못해서 적용하지 못했어요. 디스크 공간을 확인하고 다시 시도해 주세요 |

When the holder answers an act that takes trust away with `accepted` and `not-saved`, the app shows the act as done and says `적용했지만 저장하지 못했어요. 저장하기 전에 컴퓨터나 hanji가 다시 시작하면 적용이 풀려요. 디스크 공간을 확인해 주세요` until the holder tells that it is saved.

#### Scenario: A removal is in force and not saved

- **GIVEN** a disk that takes no write
- **WHEN** the person takes a device off the list, and the holder answers `accepted` with `not-saved`
- **THEN** the list is shown without the device, and the app says the text for an act that is in force and not saved

#### Scenario: Each reason is met

- **WHEN** the holder refuses an act of the app with each reason of the table
- **THEN** the app says the text of the table for it, and does not show the act as done

### Requirement: A person whose confirmation no longer counts is told so

When the holder refuses an act of the app with `number not valid`, the app says "확인이 만료돼서 적용하지 못했어요. 다시 시도하고 1분 안에 확인해 주세요". It does not hand the act over again by itself. The app and the holder keep no copy of the signed bytes of an act that was refused, write them to no file and give them to no other device and not to the relay.

#### Scenario: The person confirms after two minutes

- **WHEN** the person turns 다른 기기에서 열기 on and answers the question of the system two minutes later
- **THEN** the app says the text for a confirmation that no longer counts, and 다른 기기에서 열기 is off
- **AND** the holder got the act once

#### Scenario: An approval is confirmed too late

- **GIVEN** a group with two members, and a new device that waits for its approval
- **WHEN** the person confirms the approval after the time of its number, and the holder refuses it with `number not valid`
- **THEN** no file of hanji on that computer holds the signed approval, the relay and the other member got nothing of it, and the new device is a member nowhere

### Requirement: The app learns of trust and of channels from the holder of its own computer

Over the second socket the app gets from the holder of its own computer the records of its groups, the list, whether the computer is open to other devices, the devices that are attached, and the members that have not told that they have a removal. It gets them when it connects, and each of them again when it changes. While it has no connection to that holder, it says so in their place and shows none of them as the present state.

#### Scenario: The app is opened

- **GIVEN** a computer that is open to other devices, to which 집 맥북 is attached, with 지수의 맥 on its list and a removal that 회사 맥 did not tell to have
- **WHEN** the app on that computer is opened
- **THEN** it shows that 다른 기기에서 열기 is on, the members of the groups, 지수의 맥 on the list, that 집 맥북 is attached, and that 회사 맥 does not have the removal yet
- **AND** it got all of this over the second socket

#### Scenario: Each of them changes

- **GIVEN** the app is open
- **WHEN** the holder takes in an approval, a device is taken off the list, 다른 기기에서 열기 is turned off, and 회사 맥 tells that it has a removal
- **THEN** the app gets each change over the second socket and shows it

#### Scenario: The holder of this computer is lost

- **GIVEN** the app shows that nobody is attached
- **WHEN** it loses its connection to the holder of its own computer
- **THEN** it says that it does not know who is attached and whether 다른 기기에서 열기 is on, until it is connected again

#### Scenario: Something changes while the window shows another computer

- **GIVEN** the window of the app at 집 맥북 shows the holder of 회사 맥
- **WHEN** 지수의 맥 opens a channel to 집 맥북
- **THEN** the app at 집 맥북 shows "지수의 맥에서 보고 있어요" within 1 second

### Requirement: An act that widens or changes trust asks for a person at the computer

The approval key signs an act on trust only after the system confirmed, for that one act, a person at the screen of the signing computer by Touch ID or by the password of the Mac. The question names the act and the device it is about. An act that is not signed only narrows who opens the computer, and asks nothing.

#### Scenario: The person confirms

- **WHEN** a person approves the device named 집 맥북 and confirms the question of the system, by Touch ID or by the password of the Mac
- **THEN** one statement is signed, and the question named the act and 집 맥북

#### Scenario: The person cancels

- **WHEN** the person cancels the question of the system
- **THEN** no statement is signed and the record is as it was

#### Scenario: A second act follows the first

- **WHEN** a person removes a device right after approving another one
- **THEN** the system asks again

#### Scenario: The act was started from a shell opened from another device

- **GIVEN** a viewer on another device is attached and nobody is at the computer
- **WHEN** a program in one of its terminals starts the approval of a device
- **THEN** the question appears on the screen of the computer alone
- **AND** no statement is signed while nobody answers it

#### Scenario: The act only narrows

- **WHEN** the person takes a device off the list, turns 다른 기기에서 열기 off or ends the channel of a device
- **THEN** the act is carried out without a question of the system

#### Scenario: Something else answers the question

- **WHEN** a program closes the question of the system, or somebody confirms it in another way than by Touch ID and by the password of the Mac
- **THEN** no statement is signed

#### Scenario: Each signed act is named

- **WHEN** a person starts the removal of 집 맥북, making it an administrator, the renewal of three places, the joining of a group, the letting in of 지수의 맥, and the turning on of 다른 기기에서 열기
- **THEN** each question names its act, and 집 맥북, the three devices, the approving device of the group, 지수의 맥 or this computer with it

### Requirement: A question follows one press or one command

The app raises the question of the system once for each press of a person in its window that leads to one, and once for each command that the spec `device-commands` has ask. No other command of hanji raises it, and that spec says when a command may not.

#### Scenario: One press and one command

- **WHEN** the person presses 켜기 and confirms, presses 끄기, and then `hanji device access on` runs and the person confirms
- **THEN** the system asked twice in all

#### Scenario: The person cancels and presses nothing more

- **WHEN** the person cancels the question of a command, and a program then runs each command of hanji within the next 5 minutes
- **THEN** hanji raises no further question

### Requirement: The device key works without a person

The device key signs without a question, also while the screen is locked, so that a computer that nobody sits at is reached and reconnects. After a start of the computer this holds from the first sign-in of its person on, and until then no other device reaches the computer.

#### Scenario: Nobody signed in since the start

- **GIVEN** a computer that is open to other devices and that started again after a power cut
- **WHEN** another device chooses it before its person signed in
- **THEN** no channel opens, and the app says the text for a computer that is not connected

#### Scenario: The screen is locked

- **GIVEN** a computer that is open to other devices, whose person signed in once since it started
- **WHEN** its connection to the relay is cut while its screen is locked
- **THEN** it connects again and no question appears

### Requirement: The approving device shows a code for one new device

A person starts the pairing at a member. The member shows a code of 12 decimal digits in three parts of four: 4 digits name the room at the relay, 7 digits are a secret drawn at random, and the last digit checks the other 11. The member shows no code when the relay does not answer within 10 seconds.

#### Scenario: A person adds a device

- **WHEN** a person presses 기기 추가 on a member
- **THEN** the app shows a code such as 4821 7301 9426, the words "추가할 기기에서 이 코드를 입력해 주세요. 이 코드를 다른 사람에게 보내지 마세요", and the time of day until which it holds

#### Scenario: The relay cannot be reached

- **WHEN** a person presses 기기 추가 and the relay does not answer within 10 seconds
- **THEN** no code is shown, and the app says that the relay did not answer and that the person can try again

#### Scenario: Many codes are made

- **WHEN** a member makes 1,000 codes while its clock stands still
- **THEN** the 7 secret digits of each are drawn from the random numbers of the system, each of the 10,000,000 values with the same chance

### Requirement: A member has one code at a time

A new code of a member ends the one before it and the pairing of that code.

#### Scenario: 기기 추가 is pressed while a code holds

- **GIVEN** a member shows a code that holds for 4 more minutes
- **WHEN** the person presses 기기 추가 again
- **THEN** a new code is shown, and the one before it is refused

### Requirement: The relay cannot test guesses at the secret digits

The secret digits of a code go to the relay in no form that lets it test a guess without the other end, neither during the pairing nor afterwards. The last digit, which follows from them, does not go to the relay either.

#### Scenario: Two genuine ends pair

- **WHEN** a pairing runs from the code to its end
- **THEN** what the relay received from both ends holds neither the secret digits nor the last digit, and nothing in it tells a right guess from a wrong one

#### Scenario: The code is shown

- **WHEN** a member shows a code
- **THEN** what the relay received holds the first 4 digits and none of the 7 secret digits

#### Scenario: An attacker goes on guessing after its attempt

- **GIVEN** an attacker who controls the relay used the one attempt of a code with a wrong guess
- **WHEN** it compares every other guess with all that the relay received
- **THEN** nothing tells it which guess is right

### Requirement: A slip of the finger does not use up a code

The new device checks the last digit before it contacts the relay. The check finds every single wrong digit and every exchange of two neighbouring digits that differ.

#### Scenario: One digit is wrong or two neighbouring digits are exchanged

- **WHEN** a person types the code with one digit changed, or with two neighbouring digits that differ exchanged
- **THEN** the new device says "코드가 맞지 않아요. 다시 확인해 주세요", sends nothing, and the code still holds

### Requirement: A code allows one attempt

The first device that enters the room of a code uses the code up, whatever comes of it. An attacker who controls the relay has at most one guess among 10,000,000 for each code that a person starts: the approving device itself gives the code up after one proof that fails, whatever the relay does.

#### Scenario: A device leaves the room before its proof

- **WHEN** a device enters the room of a code and leaves it, or is cut off, before it proved anything
- **THEN** the code is refused from then on

#### Scenario: The relay leads a second attempt to the approving device

- **GIVEN** a relay in the hand of an attacker, and a code of which one proof failed
- **WHEN** the relay passes a second attempt with that code on to the approving device
- **THEN** the approving device does not answer it, with the right digits too

#### Scenario: The device in the room does not know the secret

- **WHEN** a device enters the room and fails to prove that it knows the 7 secret digits
- **THEN** both ends end the pairing with `code did not match`, and the approving device shows neither a name nor a question
- **AND** the code is refused from then on, with the right digits too

#### Scenario: A second device enters the room

- **GIVEN** a device is in the room of a code
- **WHEN** a second device enters the same room
- **THEN** the second device gets `room in use` and the pairing of the first goes on

#### Scenario: A code is used after it served

- **GIVEN** a device was approved with a code
- **WHEN** another device enters that code
- **THEN** it gets `no such code`

### Requirement: A code ends after five minutes

A pairing whose new device was not approved within 5 minutes after its code was shown ends with `code expired`. It ends earlier when the person cancels it or when the approving device loses its connection to the relay.

#### Scenario: Nobody enters the code

- **WHEN** 5 minutes pass after the code was shown
- **THEN** the code is refused, and the approving device offers to show a new one

#### Scenario: The approval comes too late

- **GIVEN** the new device entered the code after 4 minutes
- **WHEN** the person confirms the question of the system 6 minutes after the code was shown
- **THEN** the pairing has ended with `code expired` and the record is as it was

#### Scenario: The person cancels or the approving device loses the relay

- **WHEN** the person presses 취소 while the code is shown, or the approving device loses its connection to the relay
- **THEN** the code is refused at once

### Requirement: Failed codes stop the pairing for a while

After three failed codes in a row a device shows no new code for 10 minutes, and these 10 minutes empty the row. A code failed when it ended with `code did not match`, and when a device entered its room and the code ended before the proof of that device, whatever ended it. A code that no device entered before it ended neither counts nor breaks the row. The row and the 10 minutes go on when the app is started again.

#### Scenario: The third code fails

- **WHEN** the third code in a row ends with `code did not match`
- **THEN** the app says that three attempts did not match, and at what time of day, 10 minutes later, the next code can be made
- **AND** 기기 추가 shows no code until then, and shows one from then on

#### Scenario: A code fails after the 10 minutes

- **GIVEN** three codes in a row failed, and the 10 minutes after the third passed
- **WHEN** the next code fails
- **THEN** a new code can be made at once

#### Scenario: The app is started again in the 10 minutes

- **GIVEN** three codes in a row failed
- **WHEN** the person ends the app and starts it again within the 10 minutes
- **THEN** 기기 추가 shows no code before the time of day that the app named

#### Scenario: The app is started again after two failed codes

- **GIVEN** two codes in a row failed
- **WHEN** the person ends the app and starts it again, and the next code fails
- **THEN** 기기 추가 shows no code for 10 minutes

#### Scenario: The app ends while a device is in the room of the third code

- **GIVEN** two codes in a row failed, and a device entered the room of the third and proved nothing
- **WHEN** the app ends and is started again
- **THEN** 기기 추가 shows no code for 10 minutes

#### Scenario: The app ends after a device proved the code

- **GIVEN** two codes in a row failed, and a device proved the third and was not approved yet
- **WHEN** the app ends and is started again, and the next code fails
- **THEN** a new code can be made at once

#### Scenario: A device leaves each room before its proof

- **WHEN** a device enters the rooms of three codes in a row and leaves each before its proof
- **THEN** 기기 추가 shows no code for 10 minutes

#### Scenario: Codes that a device entered end before the proof

- **WHEN** a device enters the rooms of three codes in a row and proves nothing, and the first code ends by its time and the other two by 취소
- **THEN** 기기 추가 shows no code for 10 minutes

#### Scenario: Codes that a device entered end by a new code and by the loss of the relay

- **WHEN** a device enters the rooms of three codes in a row and proves nothing, and the first two codes end because the person presses 기기 추가 again, and the third because the approving device loses its connection to the relay
- **THEN** 기기 추가 shows no code for 10 minutes

#### Scenario: A code that nobody entered comes in between

- **GIVEN** two codes in a row failed
- **WHEN** the next code ends by its time or by 취소 without a device in its room
- **THEN** 기기 추가 shows the code after it at once
- **AND** when that code fails, 기기 추가 shows no code for 10 minutes

#### Scenario: A code serves in between

- **GIVEN** two codes in a row failed
- **WHEN** the next code brings in a device, and the code after it fails
- **THEN** a new code can be made at once

### Requirement: Nothing of a device is told before both ends proved the code

Neither end sends a key, a name or a part of the record before each proved to the other that it knows the secret of the code.

#### Scenario: The relay puts itself between the two ends

- **WHEN** the relay answers each end in the place of the other, without knowing the secret
- **THEN** both ends end the pairing with `code did not match`
- **AND** the relay saw no key, no name and no statement, and neither device changed

### Requirement: What follows the proof of the code is between the two ends

What the two ends of a pairing send after both proved the code can be read and changed by these two ends alone. Each end takes these messages from the other end alone, unchanged, once and in the order in which they were sent. An end that gets any other message ends the pairing without a word to the other, which learns it when the room ends.

#### Scenario: The relay reads what follows the proof

- **WHEN** the relay keeps every message that follows the proof
- **THEN** it can read no key, no name and no statement in them

#### Scenario: The relay learns the code after the pairing

- **GIVEN** the relay kept every message of a pairing that ended
- **WHEN** it learns all 12 digits of the code
- **THEN** it can read no key, no name and no statement in the messages

#### Scenario: The relay changes a message after the proof

- **WHEN** the relay changes one byte of a message that follows the proof and is not the one with which the new device tells that it joined
- **THEN** the receiving end ends the pairing with `pairing broken`, and the new device is in no group
- **AND** it sends no message about it, and the other end ends the pairing with `other end left` when the room ends

#### Scenario: The relay changes the message that tells the joining

- **WHEN** the relay changes one byte of the message with which the new device tells that it joined
- **THEN** the approving device ends the pairing with `pairing broken`, and does not take the new device as joined

#### Scenario: The relay delivers a message twice

- **WHEN** the relay delivers the message with the keys and the name of the new device twice
- **THEN** the approving device ends the pairing with `pairing broken`, and the new device is in no group

#### Scenario: The relay delivers messages in another order

- **GIVEN** a record of 100 KiB, which the approving device sends in two messages
- **WHEN** the relay delivers the second of them before the first
- **THEN** the new device ends the pairing with `pairing broken`, and is in no group

#### Scenario: The relay sends a message back

- **WHEN** the relay delivers the message with the keys and the name of the new device to the new device itself
- **THEN** the new device ends the pairing with `pairing broken`, and is in no group

### Requirement: A new device proves that it holds its keys

The new device sends the public parts of its keys and its name, signed by its device key over this one pairing. The approving device refuses it with `keys not proven` unless that signature holds, and refuses with the same result a device that sends a key under which the record names another device. The text for that result says at both ends that the two computers need the same version of hanji, because a device of a version before 0.7.0 shows its keys in another way.

#### Scenario: One signature does not hold

- **WHEN** a device sends a signature that does not hold, or one that was made over another name, another channel key or another approval key than the one it sends
- **THEN** it is refused with `keys not proven` and no question is shown

#### Scenario: A key is of another device

- **WHEN** a device sends the channel key of a member beside a device key and an approval key of its own, and in another case the approval key of a member beside a device key and a channel key of its own
- **THEN** it is refused with `keys not proven` and no question is shown

#### Scenario: A device of an earlier version

- **WHEN** a device that signs with both of its keys, as the versions before 0.7.0 do, enters a code of this version
- **THEN** it is refused with `keys not proven`, and the approving device says "추가할 기기를 확인하지 못했어요. 두 기기의 hanji 버전이 같은지 확인하고 새 코드로 다시 시도해 주세요"

#### Scenario: The other device is of an earlier version

- **WHEN** a device of this version enters a code, and the other end refuses it with `keys not proven`
- **THEN** it says "이 컴퓨터를 확인하지 못했어요. 두 기기의 hanji 버전이 같은지 확인하고 새 코드로 다시 시도해 주세요"

#### Scenario: A signature is of another pairing or of another use

- **WHEN** a device sends a signature that it made in an earlier pairing, or one that its approval key made in the place of its device key
- **THEN** it is refused with `keys not proven` and no question is shown

### Requirement: A person approves the device by its name

After the proofs the approving device shows the name of the new device and what it will be able to do, and approves it only when the person presses 추가 and confirms the question of the system. In a pairing of `hanji device add` the command prints this in the place of the screen, and the question follows it without a press. Closing the list of computers before that ends the pairing as 취소 does.

#### Scenario: The person approves

- **WHEN** 집 맥북 passed the proofs and the person presses 추가 and confirms
- **THEN** the approving device signs an approval of the keys that 집 맥북 proved, and of no other key
- **AND** it says "집 맥북을 추가했어요"

#### Scenario: A command adds the device

- **WHEN** 집 맥북 passed the proofs in a pairing of `hanji device add`
- **THEN** the command prints its name, its digits and that it can open every computer of the group on which 다른 기기에서 열기 is on, and the question of the system follows without a press

#### Scenario: The person refuses

- **WHEN** the person presses 취소 in the place of 추가
- **THEN** the new device gets `not approved`, the record is as it was, and the code is used up

#### Scenario: The person closes the list of computers

- **GIVEN** 집 맥북 passed the proofs, and the approving device offers 추가 and 취소
- **WHEN** the person closes the list of computers
- **THEN** 집 맥북 gets `not approved`, the record is as it was, and the code is used up

#### Scenario: The person presses 추가 and cancels the question

- **WHEN** the person presses 추가 and cancels the question of the system
- **THEN** no approval is signed and the record is as it was
- **AND** the screen offers 추가 and 취소 until the code ends

#### Scenario: The device joins a personal group

- **WHEN** the group of the pairing is a personal group, and 집 맥북 passed the proofs
- **THEN** before the person presses 추가 the screen shows the name 집 맥북 and says that the device can open every computer of the group on which 다른 기기에서 열기 is on

#### Scenario: The device joins an organization group

- **WHEN** the group of the pairing is the organization group of 플랜드
- **THEN** the screen names 플랜드, and says that the device can open only the computers whose person lets it in

### Requirement: A name has 1 to 64 characters

The name of a device is the host name of its Mac without `.local` at the end. A group knows a device by the name in the signed statement that founded the group or approved the device, and a host name that is changed after that changes nothing in the group. The approving device refuses a new device whose name is longer than 64 characters or empty, with `name not allowed`. Characters are counted as a reader counts them (grapheme clusters). A name also takes at most 1,024 bytes of UTF-8 and has at least one character that can be seen. The name of an organization group keeps the same bounds. The bounds are checked where a device is approved and where a group is founded. The field in which a person types the name of a group takes no character with which the name would pass 1,024 bytes. In a statement that another device signed, the bytes of a name alone are checked.

#### Scenario: The name is too long or empty

- **WHEN** a new device sends a name of 65 characters or an empty one
- **THEN** it is refused with `name not allowed` and no question is shown

#### Scenario: The name takes many bytes or cannot be seen

- **WHEN** a new device sends a name of 64 characters that takes 1,025 bytes, or one of spaces, line breaks and marks of direction alone
- **THEN** it is refused with `name not allowed` and no question is shown

#### Scenario: A character of the name is made of two

- **WHEN** a new device sends a name of 64 times the letter `e` with an accent that is a code point of its own, 128 code points in all
- **THEN** the approving device does not refuse it, and shows the name

#### Scenario: A device takes the name of its Mac

- **WHEN** a person sets up remote access on a Mac whose host name is `jisu-macbook.local`
- **THEN** the name of the device is `jisu-macbook`

#### Scenario: The host name of a Mac is changed after the approval

- **GIVEN** a device was approved under the name `jisu-macbook`
- **WHEN** the host name of its Mac becomes `jisu-air.local`, and the app and the holder there are started again
- **THEN** every other member goes on showing the device as `jisu-macbook`, and the record is as it was

#### Scenario: Another member approved a name outside the bounds

- **WHEN** a member receives two approvals that another member signed, one with a name of 65 characters that takes 195 bytes and one with a name that takes 1,025 bytes
- **THEN** it takes the first into its record and not the second

#### Scenario: An organization gets a name outside the bounds

- **WHEN** a person founds an organization group with an empty name, one of 65 characters, or one of spaces, line breaks and marks of direction alone
- **THEN** the app gets `act-refused` with `name not allowed`, and no group is founded

#### Scenario: The holder is asked to found a group whose name takes many bytes

- **WHEN** an app asks its holder to found an organization group with a name of 64 characters that takes 1,025 bytes
- **THEN** no group is founded

#### Scenario: A person types the name of an organization that takes many bytes

- **WHEN** a person types a name of 64 characters that takes 1,025 bytes into the field for the name of the new organization, and presses 만들기
- **THEN** the field took no character with which the name would pass 1,024 bytes, and the group has the name that the field shows

### Requirement: A name is shown without characters that disguise it

The approving device shows no control character of a name and no character that changes the direction of the text. The same holds for every other place at which hanji shows the name of a device or of a group, the question of the system and the log of access among them.

#### Scenario: The name holds a line break

- **WHEN** a new device sends a name that holds a line break and a mark that turns the direction of the text
- **THEN** the approving device shows the name on one line without either

#### Scenario: Another device shows the name

- **GIVEN** a member and an organization group whose names hold a line break and a mark that turns the direction of the text
- **WHEN** a device that approved neither shows them in the list of computers, in a question of the system, in the text for an attached device and in the log of access
- **THEN** each place holds the name on one line without either

### Requirement: Two devices of one name are told apart

The approving device tells a new device apart from a member that has the same name. Two names are the same when they are equal in one form of Unicode (NFC), without the spaces at their ends and without characters that cannot be seen. Every other device numbers the devices of one name as well, in the order in which they were approved, and counts the removed ones, so that no number passes to another device.

#### Scenario: The name is taken

- **GIVEN** a member is named 집 맥북
- **WHEN** a new device sends the name 집 맥북
- **THEN** the approving device shows it as 집 맥북 (2), and says that a device of that name exists

#### Scenario: The name only looks the same

- **GIVEN** a member is named 집 맥북
- **WHEN** a new device sends that name in decomposed Hangul, with a space at its end or with a character of no width in it
- **THEN** the approving device shows it with (2), and says that a device of that name exists

#### Scenario: Two members approved a device of one name

- **GIVEN** two members each approved a device named 집 맥북 before either had the approval of the other
- **WHEN** a third device has both approvals, and then the removal of the device that was approved first
- **THEN** it shows the two as 집 맥북 and 집 맥북 (2), and after the removal the one that is left still as 집 맥북 (2)

### Requirement: A person compares what the keys give and not a name

A name is what a device or the sign-in says, and no trust follows from it. A screen on which a person approves a device, lets one in or removes one, and the question of the system for it, show beside the name the digits of that device: 20 decimal digits in five parts of four, which follow from its three public keys. A device shows its own digits when a code is entered at it and beside 이 컴퓨터 in the list of computers. Before a device is approved or let in, the screen asks the person to go on only when both show the same digits.

#### Scenario: Somebody else entered the code

- **GIVEN** a stranger who saw the code entered it before 집 맥북 did, and sent the name 집 맥북
- **WHEN** the approving device shows the screen with 추가
- **THEN** the digits on it differ from those that 집 맥북 shows
- **AND** it says "추가할 기기에 같은 숫자가 보일 때만 추가해 주세요. 이름은 그 기기가 보낸 거예요"

#### Scenario: The sign-in gives a name

- **GIVEN** the sign-in says that a device of the organization belongs to 지수
- **WHEN** the person of a computer is about to let that device in
- **THEN** the screen and the question of the system show its digits and the name that its approval holds, and 지수 as the name that the sign-in gave

### Requirement: The new device checks the record it is given

The new device joins only when the record that it receives founds the group, admits the approving device and admits the new device by the keys that it sent, and when a person at the new device confirms the question of the system. That is the one question at the new device. Before it the screen, or the command that joins, names the group and the approving device, and for a personal group says that its devices can open this computer while 다른 기기에서 열기 is on.

#### Scenario: The code came from a stranger

- **WHEN** a person types a code that a stranger sent, and the record of the personal group of the stranger is right
- **THEN** the screen and the question of the system name that group and the device of the stranger before the person confirms
- **AND** the screen says that the devices of the group can open this computer while 다른 기기에서 열기 is on
- **AND** `hanji device join` prints both in the place of the screen

#### Scenario: The record is right

- **WHEN** the record admits the approving device and the new device, and the person at the new device confirms
- **THEN** the new device keeps the record and shows the name of the group and of the device that let it in
- **AND** the system asked once at the new device from the code to the end

#### Scenario: The person at the new device cancels

- **WHEN** the record is right and the person at the new device cancels the question of the system
- **THEN** the new device keeps nothing of the record, and a pairing with a new code asks again

#### Scenario: The record fails a check

- **WHEN** the record does not found the group, does not admit the approving device, or holds no approval of the keys that the new device sent
- **THEN** the new device ends the pairing with `record not valid` and keeps nothing of it

#### Scenario: The other person did not approve yet

- **GIVEN** a person entered the code at 집 맥북, in the window or with `hanji device join`
- **WHEN** the approving device shows 집 맥북 and its person did not approve it yet
- **THEN** the system asked nothing at 집 맥북

### Requirement: A device keeps the group that it joined

A device that joined a group keeps the identity of that group from then on, and takes no other record in its place.

#### Scenario: A record of another group comes later

- **GIVEN** a device that joined a group
- **WHEN** it receives a record that another device founded
- **THEN** it refuses that record and its group is as it was

### Requirement: A pairing that is cut can be run again

A pairing that ends before the approval leaves both devices as they were. One that is cut after the approval is finished by a new code, without a second entry of the device.

#### Scenario: The connection is cut before the approval

- **WHEN** the connection is cut while the approving device asks the person
- **THEN** the question goes away, and neither device changed

#### Scenario: The connection is cut after the approval

- **GIVEN** the approval was signed and the connection was cut before the record reached the new device
- **WHEN** the person runs the pairing again with a new code
- **THEN** the new device receives the record and joins, and the record holds the device once

### Requirement: A device that was approved and did not join is shown

Until the new device told that it joined, or a channel opened between the two devices in either direction, the approving device shows it as approved and not joined, says that a new code finishes the pairing, and offers to remove it. This also holds after the app was started again.

#### Scenario: The pairing is cut after the approval

- **WHEN** the connection is cut after the approval was signed and before the record reached the new device
- **THEN** the approving device shows 집 맥북 as approved and not joined, and says "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요"
- **AND** the new device says "추가를 마치지 못했어요. 새 코드를 만들어 다시 입력해 주세요"

#### Scenario: The person at the new device never confirms

- **WHEN** the approval was signed, and the person at the new device cancelled the question of the system
- **THEN** the approving device shows the new device as approved and not joined, and offers to remove it

#### Scenario: The app is started again before the new device joined

- **GIVEN** 집 맥북 was approved and did not join
- **WHEN** the app of the approving device is started again and the person opens the list of computers
- **THEN** the app shows 집 맥북 as approved and not joined, says that a new code finishes the pairing, and offers to remove 집 맥북

#### Scenario: The device joins with a new code

- **GIVEN** 집 맥북 was approved and did not join
- **WHEN** 집 맥북 joins with a new code and tells it
- **THEN** the app of the approving device shows 집 맥북 no longer as not joined, also after it was started again

#### Scenario: The message that tells the joining is lost

- **GIVEN** 집 맥북 joined, and the message that tells it did not reach the approving device
- **WHEN** 집 맥북 opens a channel to the approving device, or the approving device opens one to 집 맥북
- **THEN** the app of the approving device shows 집 맥북 no longer as not joined, also after it was started again

### Requirement: A device founds a group

A device founds a personal group or an organization group by one statement, whose digest is the identity of the group, and is its first member. In an organization group it is an administrator.

#### Scenario: A personal group is founded

- **WHEN** a person founds a personal group on a device
- **THEN** the group has one member, that device, and the identity of the group is the digest of the founding statement

#### Scenario: An organization group is founded

- **WHEN** a person founds an organization group with the name 플랜드
- **THEN** the group has one member, that device, and it is an administrator
- **AND** the identity of the group is the digest of the founding statement

### Requirement: A device is in at most one group of a kind

A device is a member of at most one personal group and one organization group.

#### Scenario: The device joins a group of the other kind

- **WHEN** a member of a personal group joins an organization group
- **THEN** it is a member of both

#### Scenario: The device already has a group of that kind

- **WHEN** a member of a personal group founds or joins a second personal group, or a member of an organization group a second organization group
- **THEN** it is refused with `already in a group`, and the first group is as it was

### Requirement: The same statements give the same members

The members of a group follow from the set of its statements and the present time alone, and not from the order in which statements arrive or how often.

#### Scenario: Two devices receive the statements in opposite orders

- **WHEN** one device receives the statements of a group from first to last and another from last to first
- **THEN** both have the same members

#### Scenario: A statement arrives twice

- **WHEN** a device receives a statement that it holds
- **THEN** its record is as it was

#### Scenario: Something else than the statements differs

- **GIVEN** two devices that hold the same statements, of which one got them months after the other
- **WHEN** the relay names a further device as a member to one of the two
- **THEN** both have the same members at the same moment, and the further device is none of them

### Requirement: A statement that does not verify changes nothing

A device takes a statement into a record only when it names that group, is signed by the approval key of a device that was approved in that group and may sign it, and is at most 4 KiB long. Every other statement leaves the record, the open channels and the screen as they were. It is dropped, unless the requirement on a statement whose signer is not approved yet lets it wait.

#### Scenario: The statement fails a check

- **WHEN** a device receives a statement of which one byte was changed, a statement that is valid in another group, an approval that a device outside the group signed, an approval signed by the device key of a member in the place of its approval key, an approval by a member of an organization group that is no administrator, or a statement of more than 4 KiB
- **THEN** its record, its open channels and its screen are as they were

#### Scenario: A statement that fails its check is dropped

- **WHEN** a device receives a statement of a member of which one byte of the signature was changed, a statement of another group, a statement that the device key of a member signed, and a statement of more than 4 KiB
- **THEN** none of them waits outside the record, and the device gives none of them to the relay or to another device

### Requirement: A statement whose signer is not approved yet waits

A statement whose signer the record does not know as approved counts for nothing and is not dropped for good. It waits outside the record, and is judged again when the record grows. In an organization group a statement of an approved device that may not sign it waits in the same way. The record and what waits take no more statements together than a record may have. When they are full, the statement that waits longest gives way to one that is taken into the record, and to a new one that has to wait.

#### Scenario: An approval arrives before the approval of its signer

- **WHEN** a device receives the approval that a member signed, and after it the statement that approved that member
- **THEN** the device of the first approval is no member until the second statement is there, and is a member from then on

#### Scenario: An approval arrives before its signer is an administrator

- **GIVEN** an organization group in which 회사 맥 is a member and no administrator
- **WHEN** a device receives the approval of 집 맥북 that 회사 맥 signed, and after it the statement that makes 회사 맥 an administrator
- **THEN** 집 맥북 is no member until the second statement is there, and is a member from then on

#### Scenario: What waits gives way to a removal

- **GIVEN** a record of 100 statements and 924 statements that wait, of which 지수의 맥 signed the one that waits longest and 회사 맥 the next one
- **WHEN** a removal is taken into the record, and then the approvals of 지수의 맥 and of 회사 맥 arrive together
- **THEN** the statement that 회사 맥 signed is taken into the record, and the one that 지수의 맥 signed is not

#### Scenario: What waits gives way to a new statement that has to wait

- **GIVEN** a record of 100 statements and 924 statements that wait, and 회사 맥, which nobody approved yet
- **WHEN** the approval of 집 맥북 that 회사 맥 signed arrives, and after it the approval of 회사 맥 by a member
- **THEN** 집 맥북 is a member

#### Scenario: The relay sends statements of unknown signers without end

- **GIVEN** a record of 100 statements
- **WHEN** the relay sends 10,000 statements of signers that nobody approved, and then a removal that a member signed
- **THEN** at most 924 of them wait, the members are as they were until the removal, and the removal is taken into the record

### Requirement: A statement of an unknown kind asks for a newer version

A device takes no statement of a kind that it does not know into a record, also when its signature holds, and says that a newer version of hanji is needed. It says so only when the signature holds and the signer was approved in the group. Every statement, of each kind and from the first version on, holds under its signature a mark that says whether a device which does not know its kind may go on without it. After a statement whose mark says that it may not, a device that does not know the kind opens and takes no channel of that group until it runs a version that knows the kind.

#### Scenario: The relay makes up a statement of an unknown kind

- **WHEN** a device receives a statement of an unknown kind whose signature does not hold, and whose mark says that a device may not go on without it
- **THEN** its record and its screen are as they were, and its channels of that group stay open

#### Scenario: The statement is of a kind that the device does not know

- **WHEN** a device receives a statement of an unknown kind whose signature holds, and whose mark says that a device may go on without it
- **THEN** its record is as it was, it says that a newer version of hanji is needed, and it opens and takes channels of that group as before

#### Scenario: A later kind of statement narrows trust

- **GIVEN** a computer with an open channel of a group, whose version does not know a kind of statement that a later version brought
- **WHEN** it receives a statement of that kind whose signature holds and whose mark says that a device may not go on without it
- **THEN** the channel is closed, the computer takes no channel of that group, and it says that a newer version of hanji is needed

### Requirement: Who may approve a device

In a personal group every member may approve a device. In an organization group an administrator alone may. A personal group has no administrators and no renewals, and takes no statement of either.

#### Scenario: A member of a personal group approves

- **WHEN** a member of a personal group that did not found it approves a device
- **THEN** the device is a member

#### Scenario: An administrator of an organization group approves

- **WHEN** an administrator of an organization group approves a device
- **THEN** the device is a member

#### Scenario: A member of an organization group who is no administrator approves

- **WHEN** a member of an organization group that is no administrator signs an approval
- **THEN** no other device takes the approval into its record
- **AND** its own app offers no 기기 추가 for that group

#### Scenario: A member of a personal group signs what only an organization has

- **WHEN** the founder of a personal group signs a statement that makes another member an administrator, and a renewal of that member
- **THEN** no device takes either into its record

### Requirement: An administrator makes another administrator

An administrator of an organization group may make a member an administrator, at its approval or later. Only a statement that an administrator signed does so.

#### Scenario: A member makes itself an administrator

- **WHEN** a member of an organization group that is no administrator signs a statement that makes itself or another member an administrator
- **THEN** no device takes the statement into its record, and approvals of that member count no more than before

#### Scenario: A member becomes an administrator

- **WHEN** an administrator makes a member an administrator, at its approval or later
- **THEN** approvals that the member signs count in every device that has the statement

### Requirement: The only administrator is told so

An organization group with one administrator says so to that administrator, and once more before that administrator removes itself.

#### Scenario: The only administrator removes itself

- **WHEN** the person at the only administrator starts to remove that device from the organization group
- **THEN** before the question of the system the app says that nobody can add or renew a device after it and that every place ends within 90 days, and offers to name another administrator

#### Scenario: One administrator is left

- **WHEN** an organization group has one administrator
- **THEN** the app of that device says that nobody can add a device to the group when this device is lost, and offers to name another administrator

### Requirement: Who may remove a device

In a personal group every member may remove every device. In an organization group an administrator may remove every device, and each member may remove itself.

#### Scenario: A lost device is removed

- **WHEN** a member of a personal group removes the device that founded the group
- **THEN** that device is no member, and the devices that the screen of the removal showed as staying are members

#### Scenario: An administrator removes a device

- **WHEN** an administrator of an organization group removes another device
- **THEN** that device is no member

#### Scenario: A member of an organization removes another one

- **WHEN** a member of an organization group that is no administrator signs the removal of another device
- **THEN** no device takes the removal into its record

#### Scenario: A member leaves an organization

- **WHEN** a member of an organization group removes itself
- **THEN** it is no member

### Requirement: A removed device does not come back by its old keys

A device that was removed from a group is never a member of that group again by the same keys, whatever statements arrive before or after the removal.

#### Scenario: The device is approved again

- **WHEN** a member approves the keys of a removed device
- **THEN** the approval is refused with `device was removed`

#### Scenario: The device joins with new keys

- **WHEN** a removed device sets up remote access anew and a member approves it
- **THEN** it is a member as a new device

#### Scenario: The removal arrives before the approval

- **WHEN** a device receives the removal of a device first and its approval afterwards
- **THEN** the removed device is no member

#### Scenario: The removed device is renewed or made an administrator

- **WHEN** a renewal of a removed device and a statement that makes it an administrator arrive, before the removal or after it
- **THEN** the removed device is no member

### Requirement: A removed device is told so

With `not a member` the relay gives a removed device the statement that removed it. The app of a device whose record holds its own removal says from which group it was removed, lists the computers of that group no longer, and offers to set up remote access anew. Its holder lets no device in through that group.

#### Scenario: A removed device connects

- **WHEN** 집 맥북 was removed from the personal group and connects to the relay
- **THEN** it has the removal, and its app says "이 컴퓨터는 내 기기에서 제거됐어요. 다시 연결하려면 연결 설정을 새로 해 주세요"
- **AND** the list of computers holds no computer of that group

#### Scenario: A member opens a removed computer

- **GIVEN** a computer that is open to other devices and has its own removal, and a member that does not have it yet
- **WHEN** the member asks for a channel to that computer
- **THEN** no channel opens

### Requirement: An approval by a removed device counts only when the removal keeps it

A removal names the approvals, renewals and administrators of the removed device that stay valid, and every other one that it signed counts no longer. A removal names at most 122 statements that stay valid, as many as its 4 KiB hold. When several removals name one device, only what all of them keep stays. A device is a member only while a chain of approvals that count leads to it from the founding, so an approval that no longer counts takes with it every approval, renewal and administrator that rests on it.

#### Scenario: A device that the thief let in let in another one

- **GIVEN** a thief approved a device at the lost device, and that device approved a second one
- **WHEN** the lost device is removed and the removal keeps nothing
- **THEN** neither of the two devices is a member

#### Scenario: The removal keeps a renewal and an administrator

- **GIVEN** an administrator renewed the place of 회사 맥 and made 집 맥북 an administrator, and another administrator had approved both
- **WHEN** the first administrator is removed and the removal keeps the two statements
- **THEN** the place of 회사 맥 holds for 90 days from the renewal, and 집 맥북 is an administrator

#### Scenario: The person keeps a device

- **GIVEN** a lost device had approved 회사 맥
- **WHEN** the person removes the lost device with 회사 맥 marked to stay
- **THEN** 회사 맥 is a member

#### Scenario: The lost device let in a device that nobody knows

- **GIVEN** a thief approved a device of their own at the lost device, and that approval reached no other member
- **WHEN** the lost device is removed and the approval arrives afterwards
- **THEN** the device of the thief is no member

#### Scenario: Two members remove one device and keep different devices

- **WHEN** one removal keeps 회사 맥 and 집 맥북 and another one keeps 회사 맥 alone
- **THEN** 회사 맥 is a member and 집 맥북 is not

#### Scenario: The removal keeps nothing of an administrator

- **GIVEN** an administrator approved 지수의 맥, renewed the place of 회사 맥 and made 집 맥북 an administrator, and another administrator had approved 회사 맥 and 집 맥북
- **WHEN** the first administrator is removed and the removal keeps none of the three
- **THEN** 지수의 맥 is no member, the place of 회사 맥 ends when it would have ended without the renewal, and 집 맥북 is a member and no administrator

#### Scenario: The removal takes a further administrator with it

- **GIVEN** an administrator approved 회사 맥 as an administrator, 회사 맥 renewed the place of 지수의 맥 and made 집 맥북 an administrator, and another administrator had approved 지수의 맥 and 집 맥북
- **WHEN** the first administrator is removed and the removal keeps nothing
- **THEN** 회사 맥 is no member, the place of 지수의 맥 ends when it would have ended without the renewal, and 집 맥북 is a member and no administrator

#### Scenario: A removal keeps as many statements as it can hold

- **WHEN** a member signs a removal that names 122 statements that stay valid, and another one that names 123
- **THEN** the first is taken into the record, and the second is not, because it is longer than 4 KiB

### Requirement: The screen of a removal lists what the removed device let in

The screen of the removal lists the devices that the removed device let in, each marked to stay or to go. It lists the places that it renewed and the administrators that it made in the same way, and each entry with the time of its statement. Every entry is marked to go until the person marks it to stay. Under a device that was let in stand those that go with it.

#### Scenario: The screen opens

- **GIVEN** the removed device let in 회사 맥 yesterday, and 회사 맥 let in 집 맥북
- **WHEN** the screen of the removal opens and the person goes on without a mark
- **THEN** the screen showed 회사 맥 with the time of its approval, marked to go, and 집 맥북 under it
- **AND** neither is a member after the removal

#### Scenario: The removed device was an administrator

- **WHEN** a person starts the removal of an administrator that renewed the place of 회사 맥 and made 집 맥북 an administrator
- **THEN** the screen lists the renewal and the administrator, each marked to go, and the person can mark each to stay

#### Scenario: The removed device let in two devices

- **WHEN** a person starts the removal of a device that approved 회사 맥 and 집 맥북
- **THEN** the screen lists 회사 맥 and 집 맥북, each marked to stay or to go

### Requirement: Removals that cross both hold

A removal counts also when its signer was removed, and when the approval of its signer no longer counts.

#### Scenario: Two members remove each other

- **WHEN** two members each sign the removal of the other before either knows of it
- **THEN** neither is a member on any device that has both removals

#### Scenario: A device that the thief let in removed a member

- **GIVEN** a thief approved a device at the lost laptop, and that device signed the removal of 회사 맥
- **WHEN** a member removes the lost laptop and the removal keeps nothing, and the two removals arrive in either order
- **THEN** neither the device of the thief nor 회사 맥 is a member

### Requirement: A place in an organization group ends after ninety days

The approval of a member that is no administrator holds for 90 days from its signing, and an administrator renews it for 90 days from the renewal. A place in a personal group and the place of an administrator do not end by time. A computer whose own place ended takes no channel of that group until the place is renewed. The days are counted by the clock of the computer that judges, which counts as no earlier than the newest statement of an administrator that counts in the record.

#### Scenario: The clock was set back

- **GIVEN** the clock of a computer is 100 days behind, and an administrator signed a renewal of another member today
- **WHEN** a member whose approval is 95 days old asks that computer for a channel
- **THEN** it gets `not a member`

#### Scenario: Only statements of an administrator that count move the clock

- **GIVEN** the clock of a computer is 100 days behind, an administrator was removed 96 days ago with nothing kept, and the newest statement of an administrator that counts is the approval of 지수의 맥 95 days ago
- **WHEN** the computer gets two statements of today, a renewal that the removed administrator signed and the removal of itself that a member that is no administrator signed, and 지수의 맥, which is on its list, asks for a channel
- **THEN** the channel opens

#### Scenario: The relay names another time

- **GIVEN** a computer with 지수의 맥 on its list, whose approval is 10 days old by the clock of the computer
- **WHEN** the relay answers the computer with a time that is 100 days ahead, and 지수의 맥 asks for a channel
- **THEN** the channel opens

#### Scenario: A member renews its own place

- **WHEN** a member of an organization group that is no administrator signs a renewal of its own place
- **THEN** no device takes the renewal into its record, and the place ends when it would have ended without it

#### Scenario: Ninety days pass

- **WHEN** 90 days passed since the approval of a member and no renewal arrived
- **THEN** the device is no member, and its app says that an administrator can renew it

#### Scenario: An administrator renews

- **GIVEN** the places of three members end within 30 days
- **WHEN** an administrator presses 연장 and confirms the question of the system once
- **THEN** the three places hold for 90 days from then

#### Scenario: Four hundred days pass for a personal group and for an administrator

- **WHEN** 400 days passed since the last statement of a personal group, and since the approval of an administrator of an organization group
- **THEN** the members of the personal group are the same, and the administrator is a member

#### Scenario: The place of the computer itself ended

- **GIVEN** a computer that is open to other devices, with 지수의 맥 on its list, whose own place in the organization group ended while that of 지수의 맥 holds
- **WHEN** 지수의 맥 asks it for a channel, and asks again after the computer got a renewal of its place
- **THEN** no channel opens the first time, and one opens the second time

### Requirement: A record is bounded

A group has at most 64 members, and a record takes approvals, renewals and the making of administrators up to 768 statements and removals up to 1,024 statements.

#### Scenario: The sixty-fifth device

- **WHEN** a person approves a device in a group of 64 members
- **THEN** it is refused with `group is full`, and the 64 members are as they were

#### Scenario: A device is removed from a long record

- **GIVEN** a record of 768 statements
- **WHEN** a person removes a device
- **THEN** the removal is taken into the record

#### Scenario: A device is removed from a full record

- **GIVEN** a record of 1,024 statements
- **WHEN** a person removes a device
- **THEN** it is refused with `record is full`, and the record is as it was

#### Scenario: A device is approved into a long record

- **GIVEN** a record of 768 statements
- **WHEN** a person approves a device, renews places or makes an administrator
- **THEN** it is refused with `record is full`, and the app says that a new group has to be founded

### Requirement: Every device keeps the same part of too many statements

When more statements arrive than a record takes, each device keeps the same ones, in whatever order they came: the founding and the removals before all others, and of the others those that were signed first. When the approvals of more than 64 devices count, the 64 that were approved first are members.

#### Scenario: A removal arrives at a full record

- **GIVEN** a record of 1,024 statements with 768 approvals, renewals and administrators
- **WHEN** a removal that another member signed arrives
- **THEN** it is taken into the record, and the one of the 768 that was signed last is no longer in it

#### Scenario: Two records together pass the bounds

- **GIVEN** two devices of one group whose records keep the bounds, and hold together 70 devices and 800 approvals
- **WHEN** each gives the other its statements
- **THEN** both hold the same statements and have the same 64 members

### Requirement: Statements travel by the relay and by every channel

A device gives the statements that it holds to the relay when it connects, and to the other end of each channel when the channel opens and when a new statement arrives. It receives the statements that it lacks in the same way.

#### Scenario: A computer was off during a removal

- **GIVEN** a device was removed while a computer was off
- **WHEN** the computer connects to the relay
- **THEN** it has the removal before it opens a channel to any device

#### Scenario: The relay holds a removal back

- **GIVEN** the relay does not pass a removal on to a computer
- **WHEN** a member that has the removal opens a channel to that computer
- **THEN** the computer has the removal

#### Scenario: A statement arrives while a channel is open

- **WHEN** a new statement arrives at a device that has an open channel
- **THEN** the other end of the channel gets it over that channel

#### Scenario: A device brings what another one signed

- **GIVEN** a device got a statement of another member over a channel, and the relay does not have it
- **WHEN** the device connects to the relay
- **THEN** the relay has the statement

### Requirement: A removal is handed to the relay at once

When a person removed a device, the holder hands the removal to the relay at once, also where 다른 기기에서 열기 is off. It then connects for statements alone, takes no channel over that connection, and ends it when the relay has the removal. While the removal could not be handed over, the holder tries again as after a cut, and the app says that the other computers do not know of it yet.

#### Scenario: The removal is made where 다른 기기에서 열기 is off

- **GIVEN** a computer on which 다른 기기에서 열기 is off
- **WHEN** its person removes a lost device
- **THEN** the relay has the removal, and the connection of the holder is ended after that
- **AND** a request for a channel that came over that connection opened none

#### Scenario: The relay cannot be reached during a removal

- **WHEN** a person removes a device while the relay does not answer
- **THEN** the app says "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요"
- **AND** the relay has the removal within 60 seconds after it answers again, without an act of the person

### Requirement: A removal is shown as open until every computer has it

The app shows, for each removal, which members have not yet told that they have it. A member tells it by giving the removal over a channel, and a member that gets it over a channel gives it back. The relay does not say who has it. A computer on which 다른 기기에서 열기 is off gets the removal when it next connects, before it takes a channel. A member that is removed itself is named no longer.

#### Scenario: A computer never comes back

- **GIVEN** the app names 회사 맥 as a computer that did not tell that it has a removal, and 회사 맥 is broken
- **WHEN** the person removes 회사 맥 too
- **THEN** the app names it no longer

#### Scenario: The computer was not open to other devices

- **GIVEN** 다른 기기에서 열기 is off on a computer that does not have the removal of a device
- **WHEN** its person turns it on, and the removed device asks for a channel
- **THEN** the computer has the removal, and no channel opens

#### Scenario: One computer has not answered

- **WHEN** a device was removed and one of three members did not tell that it has the removal
- **THEN** the app names that computer and says that the removed device may still open it, and that it can be turned off for other devices at the computer itself

#### Scenario: A computer got the removal from the relay

- **GIVEN** the relay took a removal and passed it on to 회사 맥, which has no channel to the computer that signed it
- **WHEN** the person opens the list of computers at the computer that signed it, and later 회사 맥 gives the removal over a channel
- **THEN** the app names 회사 맥 as a computer that did not tell that it has the removal until the channel brought it, and no longer after that

#### Scenario: A computer gets the removal over a channel

- **WHEN** a member gives a removal over a channel to 회사 맥, which does not have it
- **THEN** 회사 맥 gives the removal back over that channel, and the app of the member names 회사 맥 no longer

#### Scenario: Every computer has it

- **WHEN** the last member tells that it has the removal
- **THEN** the app says that the device is removed on every computer

### Requirement: A computer is open to other devices only after its person turned that on

Being a member lets a device open others and does not open it. The holder of a computer takes channels only after a person at that computer confirmed the question of the system for turning on 다른 기기에서 열기, or for the act of the requirement "One act joins a personal group and opens the computer". Until then the holder keeps no connection to the relay but the one that hands over a removal.

#### Scenario: A computer that is not open opens another one

- **GIVEN** 다른 기기에서 열기 is off at 집 맥북 and on at 회사 맥, both in one personal group
- **WHEN** the person at 집 맥북 chooses 회사 맥
- **THEN** a channel to 회사 맥 opens

#### Scenario: A device joined and nothing was turned on

- **WHEN** a device of the same personal group opens a computer on which 다른 기기에서 열기 is off
- **THEN** no channel opens, and the app says the text for a computer that is not connected
- **AND** the holder of that computer has no connection to the relay

#### Scenario: The person turns it on

- **WHEN** the person turns on 다른 기기에서 열기 and confirms
- **THEN** a member of the personal group can open the computer

#### Scenario: The person confirms the act that joins and opens

- **WHEN** a computer joins a personal group with `hanji device join`, and its person confirms
- **THEN** a member of the group can open it, and could not before the person confirmed

#### Scenario: A removal is handed over

- **GIVEN** 다른 기기에서 열기 is off, and the holder has a removal that is not at the relay
- **WHEN** the holder hands the removal over
- **THEN** it connects to the relay for that, and has no connection after it

### Requirement: Joining a personal group turns 다른 기기에서 열기 off

When a computer joins a personal group while 다른 기기에서 열기 is on, its holder turns that off, and the app says so, unless the computer joins by the act of the requirement "One act joins a personal group and opens the computer". Joining an organization group changes nothing of it, since that lets no device in by itself.

#### Scenario: A computer that is open joins a personal group

- **GIVEN** a computer in an organization group on which 다른 기기에서 열기 is on
- **WHEN** it joins a personal group
- **THEN** 다른 기기에서 열기 is off, and the app says "내 기기에 참여해서 다른 기기에서 열기를 껐어요. 이 컴퓨터를 열 수 있게 하려면 다시 켜 주세요"
- **AND** no member of the personal group can open the computer before its person turned it on again

#### Scenario: A computer that is open joins an organization group

- **GIVEN** a computer in a personal group on which 다른 기기에서 열기 is on
- **WHEN** it joins an organization group
- **THEN** 다른 기기에서 열기 is on

#### Scenario: A computer that is open joins by the act that opens it

- **GIVEN** a computer in an organization group on which 다른 기기에서 열기 is on
- **WHEN** it joins a personal group with `hanji device join`
- **THEN** 다른 기기에서 열기 is on, and the app does not say that it was turned off

### Requirement: Turning 다른 기기에서 열기 off ends the open channels

When a person turns 다른 기기에서 열기 off, the holder acts on no further frame of another device and ends each channel to that computer within 1 second. The terminals go on.

#### Scenario: The person turns it off

- **GIVEN** a viewer on another device is attached and writes input
- **WHEN** the person turns 다른 기기에서 열기 off
- **THEN** its channel ends within 1 second, and the terminals go on
- **AND** no input that arrives after the turning off reaches a terminal

### Requirement: The holder alone decides which device opens a shell

The holder lets a device in by the records and the list that it keeps itself, whose signatures it checked. No word of the relay or of the sign-in adds a device. An entry that was taken off the list counts again only after a new act of the person.

#### Scenario: Another program writes an entry back

- **GIVEN** the person took a device off the list
- **WHEN** a program writes the entry of that device back into the file of the list, with the signature that it had
- **THEN** the holder does not count the entry, also after it is started again

#### Scenario: A member of the personal group opens the computer

- **WHEN** a member of the personal group of the computer proves itself
- **THEN** the holder opens the channel, without an act of a person at the computer

#### Scenario: The device is in no group of the computer

- **WHEN** a device that is a member of no group of the computer asks for a channel
- **THEN** the holder answers nothing, and no terminal is touched

#### Scenario: The relay announces a device as a member

- **WHEN** the relay passes on a request of a device and names it a member, or the sign-in does, and the record of the holder does not admit it
- **THEN** the holder answers nothing

#### Scenario: Another program wrote a device into the files

- **WHEN** a program adds a device to the file of the list without a signature of the approval key of the computer, or an approval to the file of a record without a signature of a member that holds
- **THEN** the holder does not count that device, and the other entries of the list and the other statements of the record count as before

### Requirement: A device of the organization opens a computer only when its person let that device in

A person lets a device of the organization group in by name at the computer and confirms the question of the system. Being in the organization group, being an administrator of it, or being let in at another computer opens nothing. An entry of the list ends when its device is no longer a member of the organization group, and a later renewal does not bring it back.

#### Scenario: The place of a device on the list ends and is renewed

- **GIVEN** a device on the list whose place in the organization group ended after 90 days
- **WHEN** an administrator renews it, and the device asks for a channel
- **THEN** it gets `not let in` until the person of the computer lets it in again

#### Scenario: The device was not let in

- **WHEN** a member of the organization group that is not on the list of the computer proves itself, also one that is an administrator, that was let in at another computer, or that joined after the person let another device in
- **THEN** it gets `not let in`, and the app says that the person of that computer can let it in

#### Scenario: The person lets a device in

- **WHEN** the person of the computer chooses the device 지수의 맥 of the organization
- **THEN** the screen says "지수의 맥에서 이 컴퓨터의 모든 탭을 보고 명령을 실행할 수 있어요" before the person confirms
- **AND** after that 지수의 맥 can open the computer, and no other device of the organization can

### Requirement: A device removed from the personal group opens nothing by another way

A holder that has the removal of a device from its personal group refuses that device also when it is on the list of the computer. A removal from the organization group takes away the way through the organization alone. When the device that a person removes from the personal group is in the organization group too, the app says that it can still open the computers there that let it in, and that an administrator has to remove it from the organization. At an administrator it offers that removal.

#### Scenario: The lost device is on the list of a colleague

- **GIVEN** a lost laptop is in the personal group and in the organization group 플랜드
- **WHEN** the person removes it from the personal group
- **THEN** the app says that it is still a member of 플랜드 and that an administrator has to remove it there
- **AND** when this device is an administrator of 플랜드, the app offers the removal from 플랜드 too

#### Scenario: A lost device was in both groups

- **GIVEN** a device is a member of both groups of a computer and on its list
- **WHEN** it is removed from the personal group
- **THEN** the computer refuses it

#### Scenario: A person leaves the organization

- **GIVEN** the laptop and the home computer of a person are in one personal group and in the organization group
- **WHEN** an administrator removes the laptop from the organization group
- **THEN** the laptop still opens the home computer through the personal group

### Requirement: A device that is no longer let in loses its open channels

When a removal, the end of a place or a change of the list takes away the last way of a device to a computer, the holder acts on no further frame of that device, ends its channels within 1 second and refuses a new one. The terminals and the other viewers go on.

#### Scenario: The last way of an attached device ends

- **GIVEN** a device is attached and writes input, and another viewer is attached
- **WHEN** the holder receives its removal, the ninety days of its place in the organization pass, or the person of the computer takes it off the list
- **THEN** no input that arrives after that reaches a terminal, and the channel has ended within 1 second
- **AND** the programs of the terminals run on, and the other viewer goes on getting their output
- **AND** when the device asks for a new channel it gets `not let in` after it was taken off the list, and `not a member` in the other two cases

#### Scenario: Another way is left

- **GIVEN** an attached device is a member of the personal group of the computer and on its list
- **WHEN** the person of the computer takes it off the list
- **THEN** its channel goes on

### Requirement: A computer shows who is attached from another device

While a viewer on another device is attached, the app on the computer shows the name of that device. The name is gone within 1 second after its channel ended.

#### Scenario: A device attaches

- **WHEN** 집 맥북 opens a channel to the computer
- **THEN** the app on the computer shows "집 맥북에서 보고 있어요" within 1 second

#### Scenario: A device is attached for an hour and leaves

- **GIVEN** 집 맥북 has been attached for an hour, and the app still shows "집 맥북에서 보고 있어요"
- **WHEN** its channel ends
- **THEN** the text is gone within 1 second

### Requirement: A person at the computer can end the channel of a device

Beside the name of an attached device the app on the computer offers to end its channel. The holder then acts on no further frame of that device and ends its channel within 1 second, and the other viewers go on. A device whose channel was ended so does not reconnect by itself.

#### Scenario: One of two devices is cut off while it types

- **GIVEN** 집 맥북 and 지수의 맥 are attached, and 집 맥북 writes input
- **WHEN** the person presses 연결 끊기 beside 집 맥북
- **THEN** no input of 집 맥북 that arrives after that reaches a terminal, and its channel has ended within 1 second
- **AND** the channel of 지수의 맥 goes on

#### Scenario: The person ends the channel

- **WHEN** the person at the computer presses 연결 끊기 beside 집 맥북
- **THEN** the channel ends, and 집 맥북 does not reconnect by itself

### Requirement: Both ends prove themselves before the viewer protocol begins

A channel opens after each end proved to the other, for this one channel, that it holds the private parts of the two keys under which the record names it: its device key and its channel key, a key that hanji makes for channels alone. The holder acts on nothing of the viewer, and the viewer sends nothing of the viewer protocol, before the proof of the other end held. When the proof of the computer does not hold, the app says so, and not that the computer is not connected.

#### Scenario: The answering end lacks one of the two keys

- **WHEN** the end that answers holds the channel key of the chosen computer and not its device key, or its device key and not its channel key
- **THEN** the viewer ends the attempt with `other end not proven` and sent nothing of the viewer protocol

#### Scenario: An answer is replayed

- **WHEN** the relay answers a viewer with the messages that the holder sent in an earlier opening
- **THEN** the viewer ends the attempt with `other end not proven` and sent nothing of the viewer protocol

#### Scenario: The person learns that another end answered

- **WHEN** an attempt to open 회사 맥 ended with `other end not proven`
- **THEN** the app says "응답한 컴퓨터가 회사 맥인지 확인할 수 없어서 연결하지 않았어요"

#### Scenario: Both ends are who the record names

- **WHEN** a member asks for a channel to a computer that lets it in
- **THEN** both proofs hold, and then the first message of the viewer protocol passes

#### Scenario: The other end lacks one of the two keys

- **WHEN** a device names itself as a member and does not hold the channel key of that member, or holds a copy of that channel key and not the device key
- **THEN** no channel opens, also when the relay helps it, and the holder did not start, touch or name a terminal

#### Scenario: Another computer answers

- **WHEN** the relay leads a request for one computer to another member of the group
- **THEN** the viewer ends the attempt with `other end not proven` and sent nothing of the viewer protocol

#### Scenario: A request is replayed

- **WHEN** the relay sends the messages of an earlier opening to the holder again
- **THEN** no channel opens, and the open channels go on

### Requirement: A channel is bound to what it was opened for

The proofs of a channel hold for one version of the channel, one group, one asking device and one answering device. When the two ends differ in any of them no channel opens, and neither end tries an older version. A refusal that comes before the proof of the holder can be of the relay, so it changes nothing at the asking device but the text that the app shows. A `version not supported` that names the version of the asking device counts as no answer.

#### Scenario: The relay changes the version in the request

- **GIVEN** two devices that both have an older version of the channel too
- **WHEN** the relay replaces the version that a request names by the older one
- **THEN** no channel opens

#### Scenario: The relay makes up a refusal for the version

- **WHEN** the relay answers a request with `version not supported` and the version that the asking device has
- **THEN** the app does not say that hanji has to be updated, and says the text for a computer that is not connected

#### Scenario: The relay changes the group or a device in the request

- **WHEN** the relay replaces the group that a request names by the other group that both devices share, or the asking or the answering device by another member
- **THEN** no channel opens

#### Scenario: The versions differ

- **WHEN** a device asks with a version of the channel that the holder does not have
- **THEN** it gets `version not supported` with the version of the holder, no channel opens, and the app says on which of the two computers hanji has to be updated

### Requirement: An opening that does not finish is given up

A holder gives up an opening that is not proven within 10 seconds. So does the viewer that asked, and the app then says the text for a computer that is not connected.

#### Scenario: The other end goes on without a proof

- **WHEN** a device sends a message of an opening each second and no proof for 10 seconds
- **THEN** the holder keeps nothing of the opening, and answers nothing that comes later for it

#### Scenario: The holder stops answering

- **WHEN** a holder answers the first message of an opening and nothing more for 10 seconds
- **THEN** the viewer gives up, and the app says the text for a computer that is not connected

#### Scenario: The other end stops answering

- **WHEN** a device sends the first message of an opening and nothing more for 10 seconds
- **THEN** the holder keeps nothing of the opening

### Requirement: A holder keeps at most eight unproven openings

A holder keeps at most 8 unproven openings at a time, and refuses a further one with `too many openings`. It keeps one of each device: a new request of a device takes the place of the unproven one before it.

#### Scenario: One device asks again and again

- **WHEN** one device sends 100 requests without a proof, and another device of the person asks after them
- **THEN** the holder keeps one unproven opening of the first, and the channel of the other device opens

#### Scenario: A ninth opening

- **GIVEN** 8 unproven openings
- **WHEN** a ninth request arrives
- **THEN** it gets `too many openings`, and the open channels go on

### Requirement: A frame that does not authenticate ends the channel and changes nothing else

Each end takes the frames of a channel only whole, unchanged, once and in the order in which they were sent. At the first frame that fails this, the end acts on nothing of it and ends the channel, and the viewer opens a new one. For the wait before the new one, for what the app shows and for the input that may be lost, such an end is a cut.

#### Scenario: A frame of output is changed or cut short

- **WHEN** the relay changes one bit of a frame of output, or delivers it without its last byte
- **THEN** the viewer shows nothing of it, the channel ends, and the viewer opens a new one

#### Scenario: A frame of every channel is changed

- **WHEN** the relay changes the first frame of input or output in each new channel
- **THEN** the waits between the attempts grow up to 60 seconds, and the app shows the notice of a cut

#### Scenario: The changed frame held a command

- **WHEN** the relay changes the frame that holds a command with the return key
- **THEN** the viewer does not send the command again, and says that the last input may be lost, as after a cut

#### Scenario: A frame was changed

- **WHEN** the relay changes one bit of a frame of input
- **THEN** no byte of it reaches a terminal, the channel ends, and the viewer opens a new one

#### Scenario: A frame is repeated

- **WHEN** the relay delivers a frame of input twice
- **THEN** its input reaches the terminal once, the channel ends at the second, and the viewer opens a new one

#### Scenario: Two frames are exchanged or one is left out

- **WHEN** the relay delivers the second of two frames first, or drops the first
- **THEN** nothing of the second is acted on, the channel ends, and the viewer opens a new one

### Requirement: A frame for a channel that is not open is dropped

A holder drops a frame for a channel that it does not have, and ends no open channel for it. When a member sent the frame, the holder answers that device with `not connected`, at most once a second, and a viewer that gets this for its channel treats the channel as cut.

#### Scenario: The holder was started again

- **GIVEN** a viewer is attached, and the holder ended without a word and was started again
- **WHEN** the viewer sends input into the old channel
- **THEN** it gets `not connected`, treats the channel as cut and opens a new one, without waiting for 45 seconds of silence

#### Scenario: A frame names a channel that is not open

- **WHEN** a holder receives a frame for a channel that it does not have
- **THEN** it drops the frame, and the open channels go on

### Requirement: The keys of a channel are replaced while it is open

Each direction of a channel replaces its key after every 1,000 frames by one from which the earlier key cannot be derived.

#### Scenario: The thousand and first frame

- **WHEN** one end has sent 1,000 frames in a channel
- **THEN** the next frame is under a new key and the other end reads it
- **AND** the keys that both ends hold from then on decrypt none of the 1,000 frames before it

#### Scenario: Ten thousand frames pass

- **WHEN** one end sends 10,000 frames in a channel
- **THEN** each thousand is under a key of its own, and the other end reads all of them

### Requirement: A channel ends after a day

A channel ends 24 hours after it opened, and the viewer opens a new one with new keys and a new check of the holder. The viewer opens it shortly before the old one ends and goes over to it between two messages, so that no input is lost. When no new one opens in time, the end is a cut.

#### Scenario: The new channel is checked anew

- **WHEN** the new channel of a day old one opens
- **THEN** both ends proved themselves for it, the holder looked at the record and the list again, and no key of the old channel decrypts a frame of the new one

#### Scenario: The day ends while the person types

- **WHEN** a person types a command without a pause while the 24 hours end
- **THEN** the program reads each key once and in order, and no notice of a cut is shown

#### Scenario: A channel is a day old

- **WHEN** a channel has been open for 24 hours
- **THEN** it ends, a new one opens by itself, and the viewer shows the present screen

### Requirement: The end of a channel is told, and a cut is no end

An end that closes a channel says so with a reason inside the channel. A viewer that loses the connection without such a message treats it as a cut and reconnects. After an end for the age of the channel, for a handover or for a frame that failed its check, the viewer opens a new channel by itself. After every other reason it shows the reason and does not. What was written before the end is still sent when the window left the computer, when the holder hands over and when the viewer went over to a new channel. At every other end it is dropped.

#### Scenario: The viewer ends the channel

- **WHEN** the person chose another computer and the window changed to it
- **THEN** the holder of the computer before gets the end with its reason inside the channel, and does not wait for 45 seconds of silence

#### Scenario: The device was taken off the list or removed

- **WHEN** the holder ends a channel because the device was taken off the list or was removed
- **THEN** the viewer shows that reason and makes no further attempt by itself

#### Scenario: The holder ends the channel

- **WHEN** the holder ends a channel because the person turned 다른 기기에서 열기 off
- **THEN** the viewer shows that reason and does not reconnect by itself

#### Scenario: The channel ends for its age, for a handover or for a faulty frame

- **GIVEN** a viewer shows the holder of 회사 맥
- **WHEN** the channel ends because it is 24 hours old, because the holder hands over, or because a frame failed its check
- **THEN** the viewer opens a new channel each time, without an act of a person

#### Scenario: Bytes wait when the window leaves, the holder hands over or a new channel takes over

- **GIVEN** an end wrote bytes into a channel that were not sent yet
- **WHEN** the channel ends because the window left the computer, because the holder hands over, or because the viewer went over to a new channel
- **THEN** the other end gets these bytes, and after them the end with its reason

#### Scenario: Output waits when the device is taken off the list

- **GIVEN** the holder wrote output for a viewer that was not sent yet
- **WHEN** the person takes the device of the viewer off the list
- **THEN** the viewer gets the end with its reason, and nothing of that output

#### Scenario: The relay closes the connection and claims that the holder ended it

- **WHEN** the connection ends without a message of the end inside the channel
- **THEN** the viewer treats it as a cut, whatever the relay says

### Requirement: A frame has a largest size

A frame is at most 65,535 bytes long after encryption. A longer message of the viewer protocol passes in several frames, and a frame that is longer ends the channel with `frame too large`.

#### Scenario: A message of the viewer protocol is longer than a frame

- **WHEN** a viewer sends one input message with 300,000 bytes
- **THEN** it passes in several frames, and the holder handles it as one message with the same bytes

#### Scenario: A longer frame arrives

- **WHEN** an end receives a frame of 65,536 bytes
- **THEN** it ends the channel with `frame too large` and acts on nothing of the frame

### Requirement: A slow viewer does not fill the memory of the relay or of the holder

An end has at most 256 KiB in a channel that the other end has not acknowledged, statements and empty frames included, and sends none of these beyond that until an acknowledgement arrives. An acknowledgement and the end of the channel do not count, and are sent also then. What a viewer that fell behind gets then is in the spec `holder`. What is already on the way is shown before anything newer: up to 26 seconds of old output on a line that takes 10 KiB a second.

#### Scenario: A person interrupts a program on a slow line

- **GIVEN** a viewer that acknowledges 10 KiB a second, and a program that prints without a pause
- **WHEN** the person presses Control-C
- **THEN** the program gets it without waiting for the output that is on the way
- **AND** the viewer shows the output that was on the way first, and the present screen after it, within 30 seconds

#### Scenario: A viewer sends a long paste

- **WHEN** a viewer sends a paste of 1,000,000 bytes, and the holder acknowledges 10 KiB a second
- **THEN** no more than 256 KiB of it are on the way at any time, and the program reads the 1,000,000 bytes once and in order

#### Scenario: The viewer is on a slow line

- **GIVEN** a terminal that prints 50 MiB
- **WHEN** the viewer acknowledges 10 KiB a second
- **THEN** no more than 256 KiB of the channel are on the way at any time, and the terminal and the other viewers go on at their speed
- **AND** the viewer shows the present screen after the output ended

#### Scenario: The viewer acknowledges nothing

- **GIVEN** a viewer that acknowledges nothing
- **WHEN** the holder has 1,000,000 bytes of output and a new statement for it, and 30 seconds pass
- **THEN** the output, the statements and the empty frames that the holder sent are together at most 256 KiB, and it sends none of the three beyond that
- **AND** it still acknowledges a key that the viewer sends, and still sends the end of the channel when the channel is closed
- **AND** it goes on sending when an acknowledgement arrives

### Requirement: Output is joined

The holder sends the output for one viewer in at most 20 sendings a second, and sends the first output after 50 milliseconds without any at once. A sending is one frame, so one viewer gets at most about 1.3 MB of output a second. Output waits for more no longer than 50 milliseconds, unless the bound on what is on the way or the bound of the connection holds it back.

#### Scenario: A program prints for a minute on a fast line

- **WHEN** a program prints a number every 10 milliseconds for a minute, and the viewer acknowledges at once
- **THEN** no number waits longer than 50 milliseconds in the holder

#### Scenario: A program prints without a pause

- **WHEN** a program prints for 10 seconds
- **THEN** the relay receives output for the viewer at most 200 times

#### Scenario: A program prints more than the frames hold

- **WHEN** a program prints 10 MB a second for 10 seconds, and the viewer acknowledges at once
- **THEN** the relay receives for the viewer at most 20 frames of output a second, each of at most 65,535 bytes, and so at most 1,310,700 bytes of output a second

#### Scenario: A program echoes a key after a pause

- **GIVEN** a terminal without output for 1 second
- **WHEN** its program echoes a key
- **THEN** the holder does not wait for more bytes before it sends

### Requirement: Input is not held

A viewer sends input at once. Input that comes faster than the bound of the connection allows goes in fewer frames, complete and in order.

#### Scenario: The mouse is dragged in a program that takes its movements

- **WHEN** the mouse gives 1,000 movements within a second to such a program
- **THEN** the program gets all of them in order, and the connection to the relay goes on

#### Scenario: One key is pressed

- **WHEN** a person presses a key
- **THEN** the viewer does not wait for more bytes before it sends

### Requirement: A connection that went silent is noticed

An end that sent nothing in an open channel for 15 seconds sends an empty frame. An end that received no authenticated frame for 45 seconds treats the channel as cut. So does an end of which a frame, an empty one too, was not acknowledged for 45 seconds.

#### Scenario: A holder hears nothing from a viewer

- **WHEN** a holder receives no authenticated frame in a channel for 45 seconds
- **THEN** it treats the channel as cut, and the device counts as attached no longer

#### Scenario: The relay delivers every frame late

- **WHEN** the relay delivers each frame of both directions 40 seconds late
- **THEN** the viewer shows that the connection was cut 45 seconds after the first frame that was late, although frames still arrive

#### Scenario: Nothing happens in the terminal

- **WHEN** a terminal is still for 10 minutes
- **THEN** the channel is open

#### Scenario: The relay holds the frames back and keeps the connection open

- **WHEN** a viewer receives no authenticated frame for 45 seconds
- **THEN** it shows that the connection was cut, and does not go on showing the old screen as the present one

### Requirement: The app lists the computers it can open

A person opens the list of computers with the item 컴퓨터 선택, which the spec `window` puts into the menu of the app. The list holds 이 컴퓨터 first, and then the other members of the groups of this device in two parts, 내 기기 and the name of the organization. A computer that is in both groups stands under 내 기기 alone and is opened as a member of the personal group. The list does not say which computers can be opened now: the app learns that when the person chooses one. Under the list stand the settings of 이 컴퓨터 for other devices, also when it is in no group. While the list is open it takes the keys and the clicks, and a key of an item of the menu still runs that item.

#### Scenario: A computer is in both groups

- **GIVEN** 회사 맥 is in the personal group and in the organization group of this device, and did not let this device in as one of the organization
- **WHEN** the person opens the list and chooses 회사 맥
- **THEN** it stood once, under 내 기기, and a channel to it opens

#### Scenario: A computer is not open to other devices

- **GIVEN** a member on which 다른 기기에서 열기 is off
- **WHEN** the person opens the list
- **THEN** the member stands in it like the others, and choosing it gives the text for a computer that is not connected

#### Scenario: A person looks for a computer

- **GIVEN** a device in a personal group with 회사 맥 and in the organization group 플랜드 with 지수의 맥
- **WHEN** the person chooses 컴퓨터 선택 in the menu
- **THEN** the list is open, 이 컴퓨터 is first, 회사 맥 is under 내 기기 and 지수의 맥 under 플랜드
- **AND** the settings of 이 컴퓨터 for other devices stand under them

#### Scenario: The person types and clicks while the list is open

- **GIVEN** the list is open over a terminal whose program takes keys and clicks
- **WHEN** the person types a letter, clicks on a row of the terminal, and presses Command-Q, the key of an item of the menu
- **THEN** the program gets neither the letter nor the click, and the item of the menu runs

#### Scenario: The device is in no group

- **WHEN** a person whose device is in no group chooses 컴퓨터 선택 in the menu
- **THEN** the list holds 이 컴퓨터 alone, and the settings of 이 컴퓨터 for other devices stand under it

### Requirement: Choosing a computer attaches the app to its holder

Choosing another member in the list of computers opens a channel and attaches the app to the holder of that computer. When that computer has no connection to the relay, the app says so and what the person can check. When the tabs and the screens of that computer are not there after 20 seconds, the app gives the choice up and says the text for a computer that is not connected. A second choice before the first one opened gives the first one up. A choice that was given up or that did not open a channel is over: the app does not open that computer later by itself.

#### Scenario: The computer connects an hour after it was chosen

- **GIVEN** the person chose 회사 맥 while it was not connected, and goes on working at 이 컴퓨터
- **WHEN** 회사 맥 connects to the relay an hour later
- **THEN** the window goes on showing 이 컴퓨터, and no channel opens

#### Scenario: The computer is connected

- **WHEN** the person chooses 회사 맥, which lets this device in and is connected to the relay
- **THEN** a channel opens, and the window shows the tabs of 회사 맥

#### Scenario: The computer is not connected

- **WHEN** the person chooses 회사 맥, which has no connection to the relay
- **THEN** the app says "회사 맥에 연결할 수 없어요. 컴퓨터가 켜져 있고 로그인되어 있는지, 잠자기 상태가 아닌지, 다른 기기에서 열기가 켜져 있는지 확인해 주세요"

#### Scenario: The tabs of the computer do not come

- **GIVEN** the window shows 이 컴퓨터
- **WHEN** the person chooses 회사 맥, a channel opens, and the holder of 회사 맥 gives no tabs and no screens for 20 seconds
- **THEN** the app says the text for a computer that is not connected, and the window goes on showing 이 컴퓨터
- **AND** the window does not change when the tabs come after that

#### Scenario: The person chooses another computer before the first one opened

- **GIVEN** the person chose 회사 맥, and its tabs are not there yet
- **WHEN** the person chooses 집 맥북, and the tabs of both computers come after that
- **THEN** the window shows the tabs of 집 맥북 and does not change to 회사 맥 later, and no channel to 회사 맥 is open

### Requirement: A computer that the window left has no channel

The window shows one holder at a time, as the spec `window` says. When it changed from another device to a computer that the person chose, the channel to that device ends, and the app does not open it again by itself. The channel also ends when the person closes the window, and the app opens it anew when the person opens the window again.

#### Scenario: The person changes from one device to another

- **GIVEN** the window shows the holder of 회사 맥
- **WHEN** the person chooses 집 맥북 and the window has changed to it
- **THEN** the channel to 회사 맥 has ended, and the one to 집 맥북 is open

#### Scenario: The person closes the window

- **GIVEN** the window shows the holder of 회사 맥
- **WHEN** the person closes the window, and opens it again an hour later
- **THEN** no channel to 회사 맥 was open in between, and the window shows the tabs of 회사 맥 again

#### Scenario: The person goes back to this computer

- **GIVEN** the window shows the holder of 회사 맥
- **WHEN** the person chooses 이 컴퓨터 and the window has changed
- **THEN** the channel to 회사 맥 has ended and is not opened again by itself, and the terminals of 회사 맥 go on

#### Scenario: The chosen computer does not open

- **GIVEN** the window shows the holder of 회사 맥
- **WHEN** the person chooses 집 맥북 and no channel to it opens
- **THEN** the channel to 회사 맥 goes on, and the app says why 집 맥북 did not open

### Requirement: A computer that sleeps is not reached

A computer that sleeps opens no channel, and hanji does not wake it. When the holder keeps its computer from sleeping is in the spec `holder`.

#### Scenario: A person chooses a computer that sleeps

- **WHEN** the person chooses 회사 맥 while it sleeps
- **THEN** 회사 맥 sleeps on, and within 10 seconds the app says the text for a computer that is not connected

### Requirement: A laptop with a closed lid sleeps also while a device is attached

An attached viewer does not keep a laptop awake whose lid is closed.

#### Scenario: Nothing but an attached device could keep the laptop awake

- **GIVEN** a laptop without an external screen, on its power adapter or on its battery, with a viewer on another device attached
- **WHEN** its lid is closed
- **THEN** it sleeps as it does without hanji

#### Scenario: The lid is closed while a device is attached

- **GIVEN** a viewer on another device is attached to a laptop
- **WHEN** the lid of the laptop is closed and the laptop sleeps
- **THEN** the viewer treats the channel as cut
- **AND** after the lid is opened the channel opens again without an act of a person

### Requirement: A viewer on another device does what the app on the computer does

The channel carries the viewer protocol of the spec `holder` unchanged. Of the purposes that a first message can name, a viewer on another device has `attach` alone, as that spec says, and each request that it makes after that has the result that it has over the socket of the computer.

#### Scenario: A tab is opened and used from another device

- **WHEN** a viewer on another device opens a tab, opens its drawer and types a command there
- **THEN** the command runs on the computer of the holder, and both the viewer and the app on the computer show the tab and the output

#### Scenario: The holder refuses a request

- **WHEN** a viewer on another device sends a request that the rules of the holder refuse
- **THEN** it gets the error that a viewer on the computer gets

### Requirement: Trust is changed at the computer alone

No message of a channel is an act on trust, also when it carries a signature that holds.

#### Scenario: A viewer sends an act on trust

- **WHEN** a viewer sends over a channel the bytes of a signed act that lets a device in
- **THEN** it gets `closing` with `message-malformed`, as for each message of a kind that the viewer protocol does not have, and the list of the computer is as it was

### Requirement: The relay takes the groups that its operator listed

Until the sign-in names them, the relay takes connections only for the groups whose identity its operator wrote into its list. It refuses every other one with `group not admitted`, before it stores anything for that group. When a group leaves the list, the relay deletes what it stored for that group and ends its connections, within 10 minutes. A device that connects is refused from the moment the group is off the list.

#### Scenario: The group is on the list

- **WHEN** a member of a listed group connects and proves itself
- **THEN** the relay takes the connection

#### Scenario: The group is not on the list

- **WHEN** a device of a group that is not on the list connects
- **THEN** it gets `group not admitted`, and the relay stores nothing
- **AND** the app shows the identity of the group with a button that copies it, and says that the operator of the relay has to add it

#### Scenario: The operator takes a group off the list

- **WHEN** a listed group is taken off the list
- **THEN** a device of the group that connects right after that is refused with `group not admitted`, also while the relay still holds the record of the group
- **AND** within 10 minutes the connections of the group end and the storage of the relay holds nothing of it, and the records on its devices are as they were

### Requirement: A connecting device proves its key to the relay

The relay takes a connection only after the device signed, with its device key, a challenge that the relay drew for this connection, and the record that the relay holds admits the device. Until then it passes no frame of that connection on. When the signature holds and the record does not know the device or holds that its place ended, the relay first takes the statements that the device brings, each checked as a device checks it and within the bounds of a record in the place of those before a proof, and then decides. The device has 60 seconds to bring them. From a device that the record holds a removal of, the relay takes in the same way the removals that this device signed itself and nothing else, gives it these and its own removal, and closes the connection with `not a member`. The identity of a group is the digest of its founding statement, so the first record of a listed group comes from its first device in this way.

#### Scenario: The first device of a listed group connects

- **GIVEN** a group that the operator just listed, of which the relay holds nothing
- **WHEN** a member connects, answers the challenge rightly and brings its record
- **THEN** the relay holds the record and takes the connection

#### Scenario: A stranger brings a record of its own

- **WHEN** a device that is no member answers the challenge rightly, and brings a record that founds another group and an approval of itself that no member signed
- **THEN** the relay stores neither and closes the connection with `not a member`

#### Scenario: The statements that admit a device come late

- **GIVEN** two devices that the record at the relay does not know, and that answered the challenge rightly
- **WHEN** one brings the statements that admit it 59 seconds later, and the other brings none for 60 seconds
- **THEN** the relay takes the connection of the first, and closes that of the second with `not proven`

#### Scenario: The device brings a renewal that the relay does not have

- **GIVEN** a member of an organization group whose place ended in the record of the relay, and that has a renewal of its place that an administrator signed
- **WHEN** it answers the challenge rightly and brings the renewal
- **THEN** the relay has the renewal and takes the connection

#### Scenario: The statements that a device brings are many

- **GIVEN** two devices that the record at the relay does not know, and that answered the challenge rightly
- **WHEN** one brings 100 KiB of statements that admit it, and the other brings more bytes than 1,024 statements of 4 KiB take
- **THEN** the relay takes the connection of the first, and closes that of the second with `not proven`

#### Scenario: Another key signed the challenge

- **WHEN** a device names itself as a member and signs the challenge of this connection with a key that is not the device key of that member
- **THEN** the relay closes the connection with `not proven`

#### Scenario: The answer is of another connection

- **WHEN** a device answers the challenge with a signature that was made for an earlier one
- **THEN** the relay closes the connection with `not proven`

#### Scenario: The device was removed

- **WHEN** a removed device answers the challenge rightly, and brings no statement, or says nothing for 60 seconds
- **THEN** the relay gives it its removal and closes the connection with `not a member`

#### Scenario: A removed device brings a removal that it signed

- **GIVEN** a removed device that signed a removal of another member, which the relay does not have
- **WHEN** it answers the challenge rightly, and brings that removal, an approval that it signed and a removal that another member signed
- **THEN** the relay takes the removal that the device signed and neither of the other two, and gives it to the members that are connected
- **AND** it gives the device that removal and the one that removed the device, and closes the connection with `not a member`

#### Scenario: A frame comes before the proof

- **WHEN** a connection that has not proven itself sends a frame for a member
- **THEN** the member does not get the frame

### Requirement: The relay ends the connections of a removed device

When the relay receives the removal of a connected device, it closes the connections of that device within 1 second. It does the same when the device stops being a member in another way.

#### Scenario: The place of a connected device ends

- **WHEN** the 90 days of a connected device pass, or the removal of the device that approved it arrives and does not keep it
- **THEN** the relay closes its connections with `not a member` within 1 second

#### Scenario: A connected device is removed

- **WHEN** the relay receives the removal of a connected device
- **THEN** it closes the connections of that device within 1 second

### Requirement: The relay closes a connection that does not prove itself in time

The relay closes a connection that has not proven itself for 15 seconds. This bound, and the one of 8 KiB before a proof, hold for a connection to the place of a group. A connection to a pairing room has the bounds of the room, and the largest size of a frame and the largest count of frames a second that hold for each connection.

#### Scenario: A new device waits in a pairing room

- **WHEN** a new device, which is no member, waits in a room for 4 minutes for the person to approve it, and then receives a record of 100 KiB
- **THEN** its connection was not closed, and the pairing ends well

#### Scenario: Nothing is answered

- **WHEN** a connection has not proven itself for 15 seconds
- **THEN** the relay closes it

#### Scenario: More than 8 KiB come without a proof

- **WHEN** a connection to the place of a group that has not proven itself sends 8,193 bytes, and a new device in a pairing room sends as many
- **THEN** the relay closes the first with `not proven`, and the second goes on

#### Scenario: A pairing room reaches its bounds

- **WHEN** a new device is in a room for 5 minutes, or more than 8 MiB came from it and the approving device together
- **THEN** the relay closes its connection

#### Scenario: A device in a pairing room sends too much

- **WHEN** a device in a pairing room sends a frame of 65,600 bytes, or 201 frames within a second
- **THEN** its connection is closed with `frame too large` or with `too many frames`, and the other device in the room gets `other end left`

### Requirement: A second connection takes the place of the first only after its proof

A device has at most one connection as a holder and one as a viewer in a group. A new one of the same kind replaces the old one when it has proven itself, and not before. The relay tells the old one that it was replaced. A device that is told so does not connect again by itself, but a press of 지금 다시 연결 connects it.

#### Scenario: Two copies of the app run on one device

- **GIVEN** a copy of the app shows the holder of 회사 맥
- **WHEN** a second copy on the same device connects as a viewer and proves itself
- **THEN** the connection of the first is closed and that of the second goes on
- **AND** the first copy makes no attempt by itself, and says that hanji was opened once more on this computer

#### Scenario: The person goes back to the replaced copy

- **GIVEN** a copy of the app was told that it was replaced while it showed the holder of 회사 맥
- **WHEN** the person presses 지금 다시 연결 in it
- **THEN** it connects and shows the present screen of 회사 맥, and the relay closes the connection of the other copy

#### Scenario: The device comes back on another network

- **GIVEN** the old connection of a holder is dead and the relay has not noticed
- **WHEN** the holder connects again and proves itself
- **THEN** the relay closes the old connection and passes frames to the new one

#### Scenario: The device connects as the other kind

- **GIVEN** a device is connected as a holder
- **WHEN** it connects as a viewer and proves itself
- **THEN** both connections go on

#### Scenario: Somebody else connects in the name of the device

- **WHEN** a connection names a connected device and does not prove itself
- **THEN** the connection of the device goes on

### Requirement: The relay passes frames between two members of one group

The relay delivers a frame to the connected member that it names, marked with the device that the connection of the sender proved. What a viewer sends goes to the holder of the named device, and what a holder sends goes to its viewer. The relay keeps no frame: when the receiver is not connected the frame is dropped and the sender gets `not connected`.

#### Scenario: The receiver is not connected

- **WHEN** a member sends a frame to a member that is not connected
- **THEN** it gets `not connected`, and the frame is not delivered when the receiver connects later

#### Scenario: The receiver is connected as a holder and as a viewer

- **GIVEN** 회사 맥 is connected both as a holder and as a viewer
- **WHEN** the viewer of 집 맥북 sends a frame to 회사 맥, and then the holder of 집 맥북 does
- **THEN** the holder of 회사 맥 alone gets the first, and its viewer alone the second

#### Scenario: A member names another device as the sender

- **WHEN** a member sends a frame that names another member as its sender
- **THEN** the frame arrives with the device that sent it as its sender

#### Scenario: The receiver is in another group

- **WHEN** a member sends a frame to a device that is not in its group
- **THEN** it gets `not connected`

### Requirement: What the relay can learn is limited

The relay learns the network addresses of the devices, the records with the public keys and the names of the devices in them, which device has a channel to which, when, and the sizes and times of the frames. It learns no typed text, no output, no name or folder of a tab, no code of a pairing and no private key.

#### Scenario: A session passes through the relay

- **GIVEN** a relay that keeps a copy of everything it receives
- **WHEN** a person pairs a device, opens a tab, types a sentence and reads the output
- **THEN** neither the sentence, the output, the title and the folder of the tab nor the secret digits of the code nor a private key are in the copy
- **AND** what can be read in the copy tells no more of the session than the network addresses, the records, which device has a channel to which, and the times and the sizes of the frames

### Requirement: What the relay keeps names nobody beyond the records

The relay stores the records alone and writes into its log counts and reasons of refusal, without a device, a group or a network address. The address of a request to the relay holds no identity of a device or of a group. The configuration of the relay turns off each log of requests that the platform under it offers to the operator. What the platform keeps for itself is outside of what hanji can say.

#### Scenario: The logs of the platform are read after a session

- **WHEN** the operator looks for the requests of a session in the logs that the platform offers
- **THEN** none of them is there

#### Scenario: The log and the storage are read after a session

- **WHEN** the log and the storage of the relay are read after a session
- **THEN** the storage holds the records and nothing else, and the log holds no identity of a device or of a group and no network address
- **AND** the address of each request held no identity of a device or of a group

### Requirement: The relay closes a connection that sends too much

The relay closes a connection that sends a frame longer than 65,599 bytes with `frame too large`, one that sends more than 200 frames within a second with `too many frames`, and one that sends more than 8 KiB before it has proven itself with `not proven`.

#### Scenario: A member sends without a pause

- **WHEN** a member sends 201 frames within a second
- **THEN** its connection is closed with `too many frames`, and the connections of the other members go on

#### Scenario: A frame is too large

- **WHEN** a member sends a frame of 65,600 bytes
- **THEN** its connection is closed with `frame too large`, and the frame is not delivered

#### Scenario: A connection sends much before its proof

- **WHEN** a connection that has not proven itself sends 8,193 bytes
- **THEN** it is closed with `not proven`

### Requirement: A device stays below the bounds of the relay by itself

A device sends at most 100 frames a second over one connection to the relay, summed over its channels, and has at most 100 frames on the way that were not acknowledged. That is half of what the relay takes in a second, so that frames that a slow line held up and delivers at once stay below the bound too. What would go above it waits, and is joined into fewer frames where it can be. The channels of a connection take turns.

#### Scenario: Sixteen viewers are attached to one holder

- **GIVEN** 16 viewers on other devices that each show a terminal that prints without a pause
- **WHEN** 10 minutes pass
- **THEN** the relay did not close the connection of the holder, and each viewer went on getting the present screen

#### Scenario: A person pastes much over a fast line

- **WHEN** a person pastes texts of 1 MB one after the other over a line that acknowledges within 5 milliseconds
- **THEN** the relay did not close the connection of the viewer, and the program reads each text once and in order

#### Scenario: A line holds the frames up

- **GIVEN** a holder whose terminals print without a pause
- **WHEN** its line delivers nothing for 5 seconds and then everything at once
- **THEN** the relay does not close the connection of the holder

### Requirement: The relay bounds the attempts to get in

The relay keeps at most 8 unproven connections a group, and takes at most 60 new connections a minute for one group and at most 10 entries into pairing rooms a minute from one address. It refuses each further one with `too many attempts`. A connection that proved itself does not count among the 60, so that a full group comes back after a cut. One address takes at most half of the 8 and half of the 60.

#### Scenario: A full group comes back after a cut

- **GIVEN** a group of 64 devices that are each connected as a holder and as a viewer
- **WHEN** the relay cuts all its connections and takes new ones at once
- **THEN** all 128 are connected again within a minute

#### Scenario: One address opens connections without a proof

- **WHEN** a stranger keeps opening connections for a group from one address and proves nothing
- **THEN** its fifth unproven one at a time and its thirty-first within a minute are refused with `too many attempts`
- **AND** a member at another address connects and proves itself

#### Scenario: A group is connected to too often

- **GIVEN** 60 connections for one group that did not prove themselves were opened within a minute
- **WHEN** a sixty-first is opened in that minute
- **THEN** it is refused with `too many attempts`, and the proven connections go on

#### Scenario: A stranger opens connections

- **GIVEN** 8 unproven connections of a group
- **WHEN** a ninth one is opened
- **THEN** it is refused with `too many attempts`, and the proven connections go on

#### Scenario: Somebody tries the rooms one after the other

- **WHEN** one address enters an eleventh pairing room within a minute
- **THEN** it is refused with `too many attempts`

### Requirement: Only a proven member opens a pairing room

The relay opens a pairing room for a proven member alone, and refuses every other device with `not proven`. The relay draws the 4 digits that name the room, and gives no room the digits of one that is open. A member has one room at a time, and a new one ends the one before it. The room also ends with the connection over which the member asked for it.

#### Scenario: The digits of an open room are drawn again

- **GIVEN** the room of a member is open under the digits 0412
- **WHEN** another member asks for a room, and the relay draws 0412 first
- **THEN** the other member gets a room with other digits, and the room 0412 goes on

#### Scenario: A member asks for room after room

- **WHEN** one member asks for 100 rooms one after the other
- **THEN** the last one alone is there, and another member can open a room

#### Scenario: The connection that opened the room ends

- **GIVEN** a member asked for a room, and a device is in it
- **WHEN** the connection over which the member asked for the room ends
- **THEN** the room is gone, and the device in it gets `other end left`

#### Scenario: A stranger opens a room

- **WHEN** a device that proved no membership asks for a new room
- **THEN** it is refused with `not proven`

### Requirement: A pairing room is short and small

A room takes one approving and one new device, passes at most 8 MiB, and is gone 5 minutes after it was opened, when either of the two leaves or when more than 8 MiB came. Both devices are told when the room is gone, and end a pairing that is not finished.

#### Scenario: The devices send more than a room passes

- **WHEN** the two devices in a room send more than 8 MiB
- **THEN** the relay passes nothing beyond the 8 MiB, and the room is gone
- **AND** both devices end the pairing with `pairing broken` at once, and say that a new code is needed

#### Scenario: Five minutes pass

- **WHEN** 5 minutes passed since the room was opened, and both devices are still in it
- **THEN** the room is gone

#### Scenario: A device leaves the room

- **WHEN** one of the two devices leaves
- **THEN** the other gets `other end left`, and the room is gone

### Requirement: A device talks to the genuine relay alone

A device connects to the relay over TLS with a certificate that the system trusts for the name of the relay, and follows no redirect. When the check fails it does not connect, and offers no way to go on without it.

#### Scenario: The certificate is not trusted

- **WHEN** the server that answers has a certificate that the system does not trust for the name of the relay
- **THEN** no byte about the group or the device is sent, and the app says that the relay could not be verified
- **AND** nothing in the app, in its configuration and in the commands of hanji connects all the same

#### Scenario: The server redirects

- **WHEN** the server answers with a redirect
- **THEN** the device does not follow it and reports that the relay did not answer as expected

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
- **WHEN** a member of an organization group removes itself, and the relay answers again 10 minutes later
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

### Requirement: A change that can bring the connection back starts an attempt at once

A device that is not connected starts an attempt at once, and sets the wait back to the first, when the computer wakes, when its network changes, and when the person presses 지금 다시 연결. A change of the network within 10 seconds after the last attempt starts none, and the waits go on. A wake that the system reports within 10 seconds after the report before it starts none either.

#### Scenario: The attempt at once fails

- **GIVEN** the waits of a device had grown to 60 seconds
- **WHEN** the computer wakes, its network changes or the person presses 지금 다시 연결, and the attempt that this starts fails
- **THEN** the device waits at most 1 second before the next one

#### Scenario: The network changes right after an attempt

- **GIVEN** a device whose last attempt failed 5 seconds ago, and that makes the next one 60 seconds after that failure
- **WHEN** the network of the computer changes
- **THEN** no attempt starts, and the next one starts when the 60 seconds have passed

#### Scenario: The network changes again and again

- **WHEN** the network of a computer changes every second for a minute, and no attempt succeeds
- **THEN** the changes of the network start at most 6 attempts

#### Scenario: The computer wakes

- **GIVEN** a channel was open when the viewing computer went to sleep
- **WHEN** it wakes after an hour
- **THEN** it starts an attempt within 1 second after the network is there, and treats the old channel as cut

#### Scenario: The system reports a wake twice

- **GIVEN** a device that is not connected, and a relay that does not answer
- **WHEN** the system reports a wake, and 3 seconds later another one
- **THEN** the first report starts an attempt at once, and the second starts none

#### Scenario: The network changes or the person presses the button while the device waits

- **GIVEN** a device that waits 60 seconds for its next attempt
- **WHEN** the computer joins another network, or the person presses 지금 다시 연결
- **THEN** the attempt starts at once

### Requirement: After a cut the viewer shows the present screen

A cut ends no terminal and loses no output in the holder. After the reconnection the viewer attaches anew and gets what the spec `holder` gives a viewer that comes back. It shows the tab that it showed before the cut, with the keyboard in the same terminal. When that tab was closed in the meantime, it shows the one that the spec `tabs` names for a closed tab.

#### Scenario: The viewer showed another tab than the computer

- **GIVEN** the viewer shows the third tab with the keyboard in its drawer, and the app on the computer shows the first
- **WHEN** the connection is cut and the channel is open again
- **THEN** the viewer shows the third tab with the keyboard in its drawer

#### Scenario: A program printed during the cut

- **GIVEN** a program prints 10,000 numbered lines while the connection is cut
- **WHEN** the channel is open again
- **THEN** the viewer shows the screen that the app on the computer shows, and the lines that the history of the holder keeps can be read from it

### Requirement: A new version of the holder takes the devices along

When a new version of the holder takes over as the spec `holder` says, each viewer on another device gets `closing` with `handed-over` as every viewer does, and its channel ends. It opens a new channel and attaches to the new version by itself, without a new pairing and without an act of a person.

#### Scenario: The holder is updated while a device is attached

- **GIVEN** a viewer on another device is attached and types
- **WHEN** a new version of the holder takes over
- **THEN** the viewer gets `closing` with `handed-over`, and its channel ends with that reason
- **AND** it is attached to the new version within 5 seconds, and the program read each key once and in order

### Requirement: Input is sent once or not at all

Input that a viewer sent before a cut is not sent again after it, and keys pressed while there is no channel are not kept for later. When a person typed or pasted into a terminal during the cut, the app asks the person after the reconnection to look at the present screen first. This is a question that takes every key, as the spec `window` says, so that the rest of a half typed command does not run. A handover is no cut: what the viewer sends again after it is in the spec `holder`.

#### Scenario: The connection is cut after the return key

- **GIVEN** a viewer sent a command with the return key, and the cut came before the acknowledgement
- **WHEN** the channel is open again
- **THEN** the viewer does not send the command again, and says "마지막에 입력한 내용이 전달되지 않았을 수 있어요"

#### Scenario: A key is pressed during the cut

- **WHEN** a person types while there is no channel
- **THEN** nothing of it reaches a terminal, also after the reconnection

#### Scenario: The channel opens in the middle of a command

- **GIVEN** a person began to type a command while there was no channel
- **WHEN** the channel opens and the person types the rest of the command and the return key
- **THEN** none of these keys reaches a terminal, and the app asks "연결이 끊긴 동안 입력한 내용은 전달되지 않았어요. 화면을 확인하고 다시 입력해 주세요", with the button 계속 입력
- **AND** what the person types after 계속 입력 reaches the terminal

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

### Requirement: A person gets back in at the computer that holds the shells

A person who lost every other device sits at a computer that is a member, removes the lost devices and approves a new one there. No other way back exists: hanji gives out no recovery code, and neither the relay, its operator nor the sign-in can let a device in. A computer that was itself removed from its group keeps its terminals, and its person sets up remote access anew there and founds a new group.

#### Scenario: Whoever has the lost laptop removed the computer at work

- **GIVEN** the computer at work was removed from the personal group at the lost laptop
- **WHEN** the person sits at the computer at work, sets up remote access anew, founds a new group and approves a new laptop
- **THEN** the terminals of the computer at work went on, the new laptop opens it, and the lost one is refused

#### Scenario: The laptop is lost and the computer at work is left

- **WHEN** the person sits at the computer at work, removes the laptop and approves a new laptop
- **THEN** the new laptop opens the computer at work, and the lost one is refused

#### Scenario: The account of the person is taken over

- **GIVEN** an attacker has the sign-in of the person and controls the relay, and has no member and no Mac of the person
- **WHEN** the attacker asks for a channel to a computer of the person
- **THEN** no channel opens

#### Scenario: No member is left

- **WHEN** every device of a group is lost
- **THEN** a new device can found a new group, and gets nothing of the old one

#### Scenario: The only administrator of an organization is lost

- **WHEN** the only administrator device of an organization group is lost
- **THEN** the members keep their places until these end, no device can be added, and the organization founds a new group

### Requirement: The sign-in narrows and never widens

hanji asks the sign-in two things: which person and which organization a device key belongs to, and which groups the relay takes. The answers change what the relay takes and the names that the app shows. They add no device to a record and none to the list of a computer. When the sign-in stops naming a group, the relay treats it as a group that left the list of the operator. While the sign-in does not answer, the relay goes on with the groups that it named last, which are those whose record the relay holds, and the app with the names that the devices gave.

#### Scenario: What hanji asks is read

- **GIVEN** a sign-in service that writes down what hanji asks and tells it
- **WHEN** a device is paired, opens a computer, works there and is removed
- **THEN** each request asks for the person and the organization of a device key, or for the groups that the relay takes, and holds nothing more than that question needs

#### Scenario: The sign-in names the person of a device

- **WHEN** the sign-in says that the device 집 맥북 of the organization belongs to 지수
- **THEN** the app shows 지수 beside 집 맥북, and the record is as it was

#### Scenario: The sign-in says that a device was let in

- **WHEN** an answer of the sign-in names a device of the organization as let in at a computer
- **THEN** the list of the computer is as it was, and the device gets `not let in`

#### Scenario: The sign-in service is down

- **GIVEN** the sign-in named a personal group before it stopped answering
- **WHEN** the devices of that group connect to the relay
- **THEN** the relay takes them, and a group that the sign-in never named gets `group not admitted`
- **AND** the app shows each device under the name that the device gave

#### Scenario: There is no sign-in service

- **WHEN** no sign-in service is configured
- **THEN** two devices of a listed personal group pair, open each other and remove each other as this spec says

#### Scenario: The sign-in says that a device belongs to the person

- **WHEN** the sign-in names a device that the personal group did not approve as a device of the person
- **THEN** the holder refuses that device

#### Scenario: The sign-in no longer names a group

- **WHEN** the sign-in stops naming a group that the relay takes
- **THEN** the relay refuses its devices with `group not admitted`, and the records on the devices are as they were
- **AND** within 10 minutes the connections of the group end and the storage of the relay holds nothing of it

### Requirement: What happens to trust and to channels is logged on the computer

The holder of each computer writes into a log of access that its user alone can read, apart from the log of the spec `holder`, so that neither pushes the lines of the other out. It writes the start and the result of each pairing, which the app tells it over the second socket, each statement that it took in, each change of its list and of 다른 기기에서 열기, the opening and the end of each channel, and each refusal. A line holds the time, the name and the identity of the device, and the reason. The name is the one that the record holds, and the line of a device that no record holds says so and gives no name.

#### Scenario: A stranger calls itself by the name of a member

- **WHEN** a device that is in no record asks for a channel and gives the name 집 맥북 or one with a line break
- **THEN** the log has one line for it, with the identity that it gave, without a name, and with the word that no record holds it

#### Scenario: Another user opens the log of access

- **WHEN** a process of another user than root opens each file of the log of access
- **THEN** the system refuses it

#### Scenario: The log of the holder is filled

- **GIVEN** a line of the log of access about 집 맥북
- **WHEN** the holder writes 3 MiB into its own log
- **THEN** the line about 집 맥북 is still in the log of access

#### Scenario: A device is paired, let in, attached and refused

- **WHEN** a group is founded, a pairing with 집 맥북 starts and ends, which the app tells the holder over the second socket, its approval, its renewal, a statement that makes it an administrator and its removal are taken in, the list and 다른 기기에서 열기 are changed, 집 맥북 opens a channel and ends it after 10 minutes, and a later request of it is refused
- **THEN** the log holds a line for each of these, with the time, the name and the identity of the device, and the reason

### Requirement: Refusals that repeat become one line

Refusals that repeat within a minute for one device and one reason become one line of the log of access with their count. The refusals of devices that no record holds become one line an hour for each reason, whatever identities they give.

#### Scenario: Two devices are refused, and one for two reasons

- **WHEN** within a minute one device is refused 10 times with `not let in` and 10 times with `too many openings`, and another device 10 times with `not let in`
- **THEN** the log grows by three lines, each with the count 10

#### Scenario: Strangers are refused without end

- **WHEN** requests that each name another made-up device are refused 10,000 times a minute for an hour
- **THEN** the log grows by at most two lines for each reason, which hold the count together

#### Scenario: A device is refused a hundred times

- **WHEN** a removed device asks for a channel 100 times within a minute
- **THEN** the log grows by one line for it, with the count 100

### Requirement: The log of access holds nothing of what passes

The log of access holds no input, no output, no title and no folder of a terminal, no code of a pairing, no private key, no key of a channel, no signature and no challenge, in an error too.

#### Scenario: The log is read after failures

- **GIVEN** a pairing with a wrong code, a channel that a changed frame ended, and a session in which a person typed a password and a program printed a marked word and set it as its title in a folder of that name
- **WHEN** the log is searched for the code, for the password, for the marked word, for the bytes of the frame, for the keys of the channel, for the private parts of the keys of the device, and for the signatures and the challenges
- **THEN** none of them is found

### Requirement: The log of access is bounded

The log of access is a file of at most 1 MiB and one older file, which the full one replaces.

#### Scenario: The log is full

- **GIVEN** a log file of 1 MiB and an older one
- **WHEN** the next line is written
- **THEN** the older file holds what the full one held, the new line is there, and both together hold at most 2 MiB

### Requirement: A line of the log of access that cannot be written is counted

A line that cannot be written into the log of access is dropped and counted, and the count is in the next line that is written. While lines are dropped, the holder tells the app, which says that the openings of this computer are not logged. A holder that ends before it could write again loses the count.

#### Scenario: The log cannot be written for days

- **GIVEN** the file of the log lost the right to be written
- **WHEN** 집 맥북 opens a channel
- **THEN** the channel opens, and the app on the computer says "다른 기기의 접속 기록을 저장하지 못하고 있어요. 디스크 공간과 폴더 권한을 확인해 주세요" until a line can be written again

#### Scenario: The log cannot be written

- **WHEN** the disk is full
- **THEN** the channels and the terminals go on, and the first line after that says how many were dropped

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

An act that this computer does by itself, also one with a signature of its own, needs no relay. An act that another computer has to answer needs one, and so does 켜기 of 다른 기기에서 열기, which is there for other computers alone. So while no relay is named, a person can make 내 기기 and an organization, set the computer up anew, make a member an administrator, renew a place, let a device of the organization in, turn 다른 기기에서 열기 off, take a device off the list, remove a device, this computer too, and choose 이 컴퓨터 while the window shows another one. The holder makes and keeps the keys and the records as it does with a relay. Of a new administrator and of a renewed place the app says while no relay is named, as it does of a removal, that the others do not know of it: "다른 컴퓨터는 아직 이 변경을 몰라요. 연결되면 바로 알릴게요".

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

#### Scenario: This computer leaves an organization

- **GIVEN** a computer that is a member of an organization group and no administrator of it, and no relay is named
- **WHEN** the person removes this computer from the organization and confirms the question of the system
- **THEN** the computer is no member of it, and the app says "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요"

#### Scenario: The person signs for a member of the organization

- **GIVEN** a computer that is an administrator of an organization group with 회사 맥 and with 지수의 맥, whose place ends within 30 days, and no relay is named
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

### Requirement: The app says when the keys of the computer are gone

When the program of the keys answers an act that a key of the computer is not restored, the act is not done, and the app says `이 컴퓨터에서 만든 키를 더 쓸 수 없어서 적용하지 못했어요. 연결 설정을 새로 해 주세요`. The groups, the list of the devices and 다른 기기에서 열기 stay as they are until the person has the computer set up anew.

#### Scenario: An act with a key that is gone

- **WHEN** the person presses 켜기, and the program of the keys ends with the status of a key that is not restored
- **THEN** the app says that text, hands no act to the holder, and shows 다른 기기에서 열기 as off
- **AND** the settings of this computer have the button `연결 설정 새로 하기`

### Requirement: Rows of the panel of the computers that follow each other stand on one surface

In the panel of the computers, rows that follow each other stand on one surface with round corners, with a line between two of them. The words of a row begin at the same distance from the left edge of the panel as the title over the surface and the texts outside it.

#### Scenario: Two computers of a person, and one of the organization

- **GIVEN** a device in a personal group with 회사 맥 and 집 맥북 and in the organization group 플랜드 with 지수의 맥
- **WHEN** the person opens the list of computers
- **THEN** 회사 맥 and 집 맥북 stand on one surface with round corners and one line between them, and 지수의 맥 on another without a line
- **AND** the words `회사 맥`, `지수의 맥`, `내 기기`, `플랜드`, `컴퓨터 선택` and the line that names the relay begin at one distance from the left edge of the panel

### Requirement: A row of the panel of the computers shows a name, what supports it and what can be done

A row shows its name, and under it the notes and the sentences that belong to it, smaller and quiet. Its buttons stand at its right, in the middle of its height. Words that are wider than the room beside the buttons go on in the next line, and the row grows with them. Where the buttons would leave less than 160 points for the words, they stand under the words, inside the row. The row of the computer that the window shows is filled inside its surface.

#### Scenario: The computer that the window shows

- **WHEN** the person opens the list of computers while the window shows 이 컴퓨터, and in another case while it shows 회사 맥
- **THEN** the row of 이 컴퓨터 is filled inside its surface in the first case and that of 회사 맥 is not, and in the second the other way round
- **AND** the digits of 이 컴퓨터 stand under its name, smaller and quiet

#### Scenario: A note that is wider than the room beside a button

- **GIVEN** 집 맥북 was added and has not joined yet
- **WHEN** the person opens the list of computers
- **THEN** the note of 집 맥북 stands under its name, smaller and quiet, in more than one line, and `관리` at the right of each line
- **AND** every line of the note stands inside the row, and `관리` in the middle of its height

#### Scenario: A name that is wider than the room beside a button

- **GIVEN** a computer whose name has 60 letters in several words
- **WHEN** the person opens the list of computers
- **THEN** the name stands in more than one line, and `관리` at the right of each

#### Scenario: The buttons of a row leave no room for its words

- **GIVEN** a window 420 points wide, and a device that is an administrator of an organization group
- **WHEN** the person opens the list of computers
- **THEN** the buttons of the row of the organization stand under its words and inside the row, and no button stands over a word or over another button

### Requirement: The list of computers is closed beside its title

In the list of computers, `닫기` stands at the right of the title `컴퓨터 선택`, and is read aloud right after it. The two are scrolled with the list, and Escape closes the list wherever it is scrolled to.

#### Scenario: A list that is longer than the window

- **GIVEN** so many computers in the groups of the device that the list is longer than the window
- **WHEN** the person opens the list of computers
- **THEN** `닫기` stands at the right of `컴퓨터 선택`, comes right after it for a screen reader, and can be pressed without scrolling

#### Scenario: The list is scrolled to its end

- **GIVEN** a list that is longer than the window
- **WHEN** the person scrolls to its end and presses Escape
- **THEN** the title had left the window, and the list is closed

### Requirement: A button that acts on a group stands in the row of the group

In the settings of 이 컴퓨터 for other devices, each group of the device has a row with its name, and `기기 추가`, `연장` and `조직에서 나가기` stand in it where the device may press them. What the panel says of the places that end soon and of the only administrator stands under the name. Where the relay does not admit a group, the next row says so, with the identity of the group under the sentence and `복사` at its right.

#### Scenario: The buttons of the groups

- **GIVEN** a device that is in a personal group, and is the only administrator of the organization group 플랜드, in which a place ends within 30 days
- **WHEN** the person opens the list of computers
- **THEN** `기기 추가` stands in the row 내 기기, and `기기 추가`, `연장` and `조직에서 나가기` in the row 플랜드
- **AND** the row 플랜드 says under its name how many places end, and that this computer is the only administrator

#### Scenario: A member that is no administrator

- **GIVEN** a device that is in the organization group 플랜드 and is no administrator of it
- **WHEN** the person opens the list of computers
- **THEN** the row 플랜드 holds `조직에서 나가기`, and neither `기기 추가` nor `연장`

#### Scenario: The relay admits neither group

- **GIVEN** a device in a personal group and in the organization group 플랜드
- **WHEN** the person opens the list of computers while the relay refuses both groups
- **THEN** the row after 내 기기 holds the identity of the personal group under the sentence that the relay does not admit the group, with `복사`, and the row after 플랜드 that of the organization group, with `복사`

### Requirement: The buttons that begin a connection stand beside each other

In the list of computers, `내 기기 만들기`, while the device has no personal group, `조직 만들기`, while it has no organization group, and `코드 입력` stand beside each other under the rows. A button that does not fit beside the one before it begins the next line. `내 기기 만들기` is the first choice while the device is in no group, and none of the three is once it is in one. `연결 설정 새로 하기` stands under them, further away than they are from the row above them, and is no first choice while the device has keys.

#### Scenario: The device is in no group

- **GIVEN** a device with keys that is in no group
- **WHEN** the person opens the list of computers
- **THEN** `내 기기 만들기`, `조직 만들기` and `코드 입력` stand beside each other, and only the first is filled
- **AND** `연결 설정 새로 하기` stands under them, further away than they are from the row above them, and is not filled

#### Scenario: The device is in one of the two groups

- **WHEN** the person opens the list of computers on a device that is in a personal group alone, and in another case on one that is in an organization group alone
- **THEN** `조직 만들기` stands beside `코드 입력` in the first case without `내 기기 만들기`, and `내 기기 만들기` beside it in the second without `조직 만들기`
- **AND** none of them is filled, and `연결 설정 새로 하기` is not

#### Scenario: The device is in both groups

- **WHEN** the person opens the list of computers on a device that is in a personal group and in an organization group
- **THEN** `코드 입력` stands there and is not filled, without `내 기기 만들기` and without `조직 만들기`

#### Scenario: A narrow window

- **GIVEN** a window so narrow that `조직 만들기` fits beside `내 기기 만들기` and `코드 입력` does not
- **WHEN** a person whose device is in no group opens the list of computers
- **THEN** `코드 입력` stands under `내 기기 만들기`, and each of the three is inside the panel

### Requirement: One act joins a personal group and opens the computer

An act on trust can join a personal group and turn 다른 기기에서 열기 on at once. The holder makes the checks of a joining, and carries out both or neither. Its question names the group, the approving device and 다른 기기에서 열기. The app hands it over only to a holder that speaks the version 7 of the protocol, and only for `hanji device join`.

#### Scenario: The holder takes the act

- **GIVEN** 집 PC is in no group and is not open to other devices
- **WHEN** the holder gets the act with the record of the group of 회사 맥 and with a signature that holds
- **THEN** it answers `accepted`, 집 PC is in the group and is open to other devices, and 회사 맥 can open it

#### Scenario: The act cannot be saved

- **WHEN** the holder gets the act while its disk is full
- **THEN** it answers `act-refused` with `not saved`, and 집 PC is in no group and is not open to other devices

#### Scenario: The question names what it confirms

- **WHEN** `hanji device join` asks for the act
- **THEN** the question names 내 기기, 회사 맥 with its digits and 다른 기기에서 열기

#### Scenario: The window joins

- **WHEN** the person presses 참여 in the window for a personal group
- **THEN** the act joins the group alone, and 다른 기기에서 열기 is off after it

#### Scenario: The holder is of a version before

- **GIVEN** a holder that does not speak the version 7 of the protocol
- **WHEN** `hanji device join` runs
- **THEN** the holder gets no act

#### Scenario: The computer was open before

- **GIVEN** a computer in an organization group on which 다른 기기에서 열기 is on
- **WHEN** its holder takes the act
- **THEN** 다른 기기에서 열기 is on, and the app does not say that joining turned it off

#### Scenario: The holder starts again

- **GIVEN** a holder that took the act
- **WHEN** it ends and starts again
- **THEN** the computer is in the group and is open to other devices
- **AND** it is not open when its person turned 다른 기기에서 열기 off before the end, or when somebody changed what the disk holds of the act

#### Scenario: The record is refused

- **WHEN** the holder gets the act with a record that does not admit the computer, with the record of an organization group, or on a computer that is in a personal group
- **THEN** it answers `act-refused`, for the first two with `record not valid` and for the third with `already in a group`, and the groups and 다른 기기에서 열기 are as they were

#### Scenario: A joining alone is changed into the act

- **WHEN** a program changes a signed act that joins a personal group into the act that also opens the computer, and hands it over
- **THEN** it gets `act-refused` with `not signed`
