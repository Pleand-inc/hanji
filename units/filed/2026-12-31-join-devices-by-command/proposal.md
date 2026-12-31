# Joining devices by command

## Why

Joining two computers takes a person who goes back and forth between two screens. At the one they press `기기 추가`, at the other they type the code, wait, press `참여` and then `켜기`, and the system asks them four times in all. A code holds for 5 minutes, and it ends while the person is on the way. Nothing of this can be done from a shell, so neither a person who sits at another computer nor an agent can do it for them.

What has to stay a person's is one thing: that a program cannot let a device in, or open a computer, without a person at that computer who confirms it.

## What Changes

- **`hanji device` does each step of the joining from a shell.** `create-group`, `add`, `join`, `access`, `list` and `reset` tell each step as it happens, in the words of the window, and end with a status. They work over a connection of SSH too, because the app that is open on the computer does the work and shows the question of the system there.
- **A new device is asked once.** `hanji device join <code>` joins the group and turns 다른 기기에서 열기 on with one question of the system. With `--closed` it joins alone. A computer without keys gets them first, for which Windows Hello asks besides.
- **A joining from the window is asked twice in the place of three times.** The question before the group is known goes. The device key alone shows that the device is the one that sent its keys.
- **The question of a command says that a command asked it.** After a person did not confirm one, commands ask no further one for 5 minutes, or until the person opens the list of computers.
- **The protocol of the holder gets the version 7**, with the act that joins and opens in one, and the programs get the version 0.7.0.

The buttons of the window stay as they are.

## What it costs

- A program that runs as the user can put a question of the system on the screen. Until now none could. It lets no device in and opens no computer without the confirmation, and one question that is not confirmed ends the asking for a while.
- A program that runs as the user can take the computer out of its groups with `hanji device reset --lose-groups` and no question. It could before, by deleting the files of hanji.
- A device of this version and one of an earlier version cannot add each other. Each has to be updated first, and the end with this version says so. Devices that are in a group already reach each other as before.
- The signature of the approval key is no longer shown during a pairing. The holder of the new device and each other device check it later, on the first act that the key signs.

## What stays out

- Commands for a group of an organization, but for joining one with a code: founding it, adding a device to it, letting a device in.
- Commands that remove a device.
- One question for founding a group and opening the computer, which stay two.
- A command that starts the app. One that finds no open app says so.
