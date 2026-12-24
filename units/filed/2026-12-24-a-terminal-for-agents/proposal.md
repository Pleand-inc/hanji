# A terminal for agents

## Why

The team runs its coding agents in a terminal multiplexer inside a terminal emulator. Three things are missing there.

- A command for the shell is typed in another tab than the agent it belongs to.
- The agents are reached from one computer. Another computer of the same person reaches them through a VPN that is set up apart.
- The two programs used 202 MB with 11 tabs (`footprint`, 2026-12-22: 122 MB the emulator, 53 MB and 27 MB the multiplexer), and what they show and how they behave is changed in two configurations, of which neither changes the layout.

## What Changes

hanji is one app for macOS that takes the place of both programs.

- A window with tabs and a list of the agents at the left. No grouping above the tab.
- A tab is an agent with a shell drawer under it: one key opens the shell of that tab, in the folder of that tab.
- A new tab opens in a set folder and runs a set command. The tabs of the last time are there when the app starts.
- A holder process without a window owns the shells and the one copy of each screen. The app attaches to it, so the agents outlive the window, and a new version of the holder takes over without ending them.
- The terminal engine is written in this repository, in Rust, and compared in tests with libghostty-vt, which is not shipped.
- How hanji looks and behaves is written in a Lisp whose interpreter is part of the app: the tab bar, the agent list, the keys, the commands, the folder and the command of a new tab. The state and its rules stay in Rust.
- No code of hanji holds `unsafe`. What Rust reaches only through such a call, which is the window, the keys, Korean input, the drawing and the Secure Enclave, is written in Swift, in programs of their own that the Rust programs speak to through pipes.
- Another device of the same person, or of the same organisation, reaches a holder through a relay of hanji's own on Cloudflare. A device key and an approval open a shell. The relay reads nothing of what passes.
- The rules of the state and the parser are covered by Quint models and cargo-anneal proofs, and what reads bytes from outside is fuzzed.

## What stays out

- The sign-in service. It is not built yet; the unit fixes what hanji asks of it and works for the devices of one person without it.
- A page of hanji in the web of salesmaker, which is a unit of that repository.
- Creating the repository on GitHub and the resources on Cloudflare, each asked of a team member by name at its time. The scenarios of the relay run against a local run.
- Windows and Linux.
- Splits inside a tab beyond the drawer, a socket API for other programs, SSH, git worktrees, system notifications, images in the terminal, tmux control mode, drag and drop.

## Capabilities

### New Capabilities

- `engine`: the screen and the history that a stream of bytes gives.
- `holder`: the process that owns the terminals, and the protocol a viewer speaks to it.
- `tabs`: tabs, the drawer, the agent list, the folder and the command of a new tab, and restoring.
- `window`: the window on macOS, with drawing, keys, Korean input and memory.
- `lisp`: the language of the configuration and its border with the app.
- `remote`: reaching a holder from another device.

### Modified Capabilities

None. The repository holds no spec yet.

## Impact

- The repository gets its first code: Rust crates for the engine, the holder, the app, the Lisp and the remote parts, two programs in Swift for the window and for the Secure Enclave, Quint models, proofs, fuzz targets, and a Worker for the relay.
- Home gets a rule and a skill for the Lisp before the first Lisp code, and a file `repos/hanji.md` when the remote exists.
- The unit is one branch that holds six specs. It is built and checked spec by spec in the order `engine`, `holder`, `lisp`, `tabs`, `window`, `remote`, and filed once.
