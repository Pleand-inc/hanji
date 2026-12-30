# The holder on Windows serves other devices

## Why

On macOS another device of the person opens a terminal of the computer through a relay. On Windows nothing of that is there: the holder is built without it. The work of the holder is the larger part of what is missing, and it needs neither a screen nor a key of the person.

## What Changes

- **The holder on Windows does its part of the spec `remote`.** It keeps whom the computer trusts, takes the acts on trust, connects to a relay over TLS, opens channels for approved devices and serves them as it serves the window of the computer.
- **It takes the acts on trust over a pipe of their own**, beside the pipe of the viewers, for the user and the system alone.
- **It asks Windows to stay awake** while another device is attached, and while the computer is open to other devices and runs on its power adapter.

## What stays as it is

- **hanji on Windows connects to no relay.** `hanji-holder.exe` gets no keys and no relay. It opens the pipe for acts, answers there that it can make no keys, and does nothing else of this for a person yet. The program that holds the keys and the screens for the devices come after it, and each is a change of its own.
- **macOS.** The holder there does what it did.

## What stays out

- **A holder that hands its programs to a newer one.** The holder on Windows has no handover. After an update the older one runs on with its tabs and its channels until the person signs out of Windows.
- **The answer of the person.** Which way Windows asks for the person before an act is decided with the program of the keys.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-system`: a connection over TCP that a loop of Windows can wait for, and the time without the sleep of the computer.
- `crates/hanji-holder`: the modules `carrier`, `enclave`, `trusting` and those of `serving` for other devices are built for Windows too. `keepawake` is a new dependency for Windows.
- `hanji-holder.exe` becomes larger by the library for TLS.
- The tests of the crate for the relay, the keys and other devices run on both systems.
