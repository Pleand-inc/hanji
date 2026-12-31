## RENAMED Requirements

- FROM: `### Requirement: A question follows a press in the app`
- TO: `### Requirement: A question follows one press or one command`

## MODIFIED Requirements

### Requirement: A question follows one press or one command

The app raises the question of the system once for each press of a person in its window that leads to one, and once for each command that the spec `device-commands` has ask. No other command of hanji raises it, and that spec says when a command may not.

#### Scenario: One press and one command

- **WHEN** the person presses 켜기 and confirms, presses 끄기, and then `hanji device access on` runs and the person confirms
- **THEN** the system asked twice in all

#### Scenario: The person cancels and presses nothing more

- **WHEN** the person cancels the question of a command, and a program then runs each command of hanji within the next 5 minutes
- **THEN** hanji raises no further question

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

## ADDED Requirements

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
