# hanji

A terminal for coding agents on macOS: one window with tabs, each tab an agent with a shell beside it, and a list of the agents at the left.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Checks

```sh
pnpm install
pnpm run specs:check
pnpm run comments:check
```

## Documents that the design cites

The design and the specs of a unit cite files such as `pty/limits.md` and `terminal-emulation/parser.md`. They are notes of the team that are kept outside this repository.

## Licence

Apache-2.0, in `LICENSE`. The seeds in `crates/hanji-engine/fuzz/seeds` come from Ghostty and keep its MIT licence beside them.
