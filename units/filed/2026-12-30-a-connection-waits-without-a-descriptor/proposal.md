# A connection waits while the holder has no descriptor left

## Why

The spec `holder` says that a connection waits when the holder has no descriptor left. On macOS it does not: about ten times a second the holder tries to take a waiting connection, and macOS cuts the connection that it cannot give a descriptor. The viewer of that connection finds it closed, with no message that says why.

A test of this spec failed now and then because of it. It looked at one of the viewers that wait, and failed when that one was cut.

## What Changes

- **The holder takes a connection only when a descriptor is free.** Each connection that waits stays open, and is taken when a descriptor is free again.
- **The spec says it of every connection**: one of a viewer, one to report and one for acts, however long it waits. The 10 seconds that a connection has for its first message begin when the holder takes it, as they do today.
- **The scenario looks at every viewer that waited**, and no longer at one. A new scenario frees one descriptor at a time.

## What it costs

Three more calls of the system for each connection that the holder takes.

## What stays out

- **The log.** An entry needs a descriptor, so the log gets none while none is left, as today. The next entry holds the count of those that were lost.
- **Windows.** hanji takes a connection there in another way. What becomes of a caller for whom Windows has no room was not looked at.
- **More connections than macOS keeps waiting for one listener.** macOS refuses those at once, as today.

## Capabilities

### Modified Capabilities

- `holder`

## Impact

- `crates/hanji-system/src/unix/listener.rs`: when a connection is taken.
- `crates/hanji-system/Cargo.toml`: the feature `poll` of `nix`, which the crate uses already.
- `crates/hanji-holder/tests/serving/starting.rs`: the tests of the two scenarios.
