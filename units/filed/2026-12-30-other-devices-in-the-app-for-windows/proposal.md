# Other devices in the app for Windows

## Why

The holder on Windows can serve other devices, but nobody can use that yet: no program holds the keys of the computer, the app shows no other computer, and the holder of a person is given no relay. On macOS a person makes a group of devices, opens a computer to them and works in its terminals from another one. The same person uses a computer with Windows.

## What Changes

- **A fourth program, `hanji-enclave.exe`, holds the keys on Windows.** The device key lies in the TPM. The approval key comes back from Windows Hello each time that the person confirms, and is stored nowhere.
- **The app on Windows shows the screens for other devices** that the app on macOS shows, and opens the terminals of another computer in its window.
- **The holder that a person starts reaches other devices** over the relay that the configuration names.
- **The window says what Windows Hello asks for**, because the question of Windows names neither the act nor the device, and gives that question the front when it opens behind the window.
- **A computer that is open to other devices starts its holder at the sign-in**, so that it can be reached after a restart.
- **After an update the app says that the older holder has to end**, which on Windows is a sign-out, because that holder has no keys.
- **The app says when the keys of the computer are gone**, on both systems, and names the way to new ones. A new PIN of Windows Hello can take them away.
- **The installer, the programs to download and the release hold the fourth program.**

## What stays as it is

- **What travels.** No message between two devices, to the relay or between the app and the holder changes. A Mac and a computer with Windows use the same ones.
- **macOS.** The keys stay in the Secure Enclave, and the screens and their texts are the same, but for the one text for keys that are gone.
- **A computer that nobody opens to other devices** connects to nothing and starts nothing at the sign-in.

## What stays out

- **A handover of the holder to a newer version on Windows.** After an update the older holder serves its tabs and its devices until the person signs out of Windows, as before.
- **A computer without a TPM or without Windows Hello.** It gets no key that can be copied, and so no other devices.

## Capabilities

### Modified Capabilities

- `windows`
- `installer-for-windows`
- `releases`
- `remote`

## Impact

- `crates/hanji-enclave` is a new crate for Windows, with `keygu`, `windows` and `p256` as dependencies.
- `crates/hanji-app`: the part `others` is built for Windows too, and its stand-in for Windows goes away.
- `crates/hanji-window`: two orders of the app about questions of Windows Hello.
- `crates/hanji-system` and `crates/hanji-holder`: the start at the sign-in.
- `.github/workflows/windows.yml` connects two sets of the programs over the relay of this repository.
- `README.md` says how two computers are connected on Windows.
