# Proposal

## Why

The commands of the tools of the team name a thing first and then what is done with it, and use one word for one act: `add`, `list`, `show` and `remove`. `hanji device create-group` puts the act before the thing and says `create` for what the neighbouring command calls `add`. No release holds the command yet, so nobody types it today, and after the next release a change of its name would break what a person or a program types.

## What Changes

- The command that founds 내 기기 is `hanji device group add`. `hanji device create-group` is not known.
- The lines that `hanji device add`, `join` and `access on` print on a computer without a group name the new words, and so do the list of the commands and `README.md`.

Not in this change:

- What the command does, asks and prints, and how it ends.
- The names of the other commands.

## Capabilities

### Modified Capabilities

- `device-commands`: the name of the command that founds the personal group.

## Impact

- `crates/hanji-app`: the words that the command is read from, and three texts.
- What the command sends to the open app is as before.
