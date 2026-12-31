# Design

## Context

`hanji device` has the acts `list`, `add`, `join` and `reset` on devices, and `access on` and `access off`, where a second word names what of the device is meant. `create-group` alone puts the act first and joins it to its thing with a hyphen. The release v0.5.0 is from before the commands, so no released hanji knows `create-group`.

## Decisions

### The group is a word of its own under `device`

`hanji device group add` has the form of `hanji device access on`: the thing, what of it, and the act.

Rejected:

- `hanji group add`. The commands that found, fill and leave a group would stand under two first words, and the list that the program prints for a wrong call would have to hold both.
- `hanji device add --group`. `hanji device add` lets a device into a group that is there. An option that turns this into the founding of a group gives one command two acts.

### The old words are not known

`hanji device create-group` ends as each word that the command does not know: with the list of the commands and with 2. A second name would stand for a command that was never released.

### The message to the app keeps its form

The command sends the open app the same message as before. Its name in the code stays `CreateGroup`, because nobody who types a command meets it.

## Scenario review

The delta changes the words of the command in six requirements and nothing else of them. The delta was compared with the main spec, in which the old words were exchanged for the new ones: the requirements differ in nothing else. No run searched the scenarios, because no clause and no behavior is new.

Ended: 2026-12-31T21:48:46Z

Cut: none

Added: none

Asked: none

Dropped: none
