# hanji-engine-reference

Gives the same bytes to the engine of hanji and to libghostty-vt 1.1.0, and compares the screens, the speed and the memory. It runs on macOS alone, since the reference is published for no other system. It is a crate for tests and is not shipped.

## The library

This command, run at the root of the repository, fetches the release of the reference into `target/libghostty-vt/1.1.0` and checks its SHA-256. `.cargo/config.toml` tells the build that place.

```sh
node crates/hanji-engine-reference/fetch-the-reference.ts
```

Without the feature `reference`, which is on by default, the crate builds without the library and holds the generator, the reading of the recordings and the conditions alone.

## The checks

| Check | Command |
| --- | --- |
| The comparison, the conditions and the speed on plain text | `cargo test --release -p hanji-engine-reference -- --nocapture` |
| The speed | `cargo run --release -p hanji-engine-reference --bin speed` |
| The memory | `cargo run --release -p hanji-engine-reference --bin memory` |
| The written state of the engine: its bytes, and the time to write and to read it | `cargo run --release -p hanji-engine-reference --bin state` |

A measurement ends with 0 when each measured input holds, and with 2 when it could not measure. It ends with 1 when an input does not hold, and `speed` and `state` also when a recording is missing. For the state, what holds is its ceiling in bytes; its times have no limit.

The recordings are described in [recordings/README.md](recordings/README.md).

## A difference

`src/allowed.rs` has one function for each row of the table of allowed differences in the spec `engine`. It looks at the sequence and at the engine before and after it, and gives the reference the bytes that bring it to what the spec asks of the engine. The engine gets the bytes of the program unchanged. What differs after that is a fault, and the report names the place. The number that the report gives for a row is the count of places where the row applied.

## The forms of keys, the mouse, the focus and a paste

`tests/forms` gives the same key, event of the mouse and paste to `hanji-app` and to the encoders of the reference, and compares the bytes. Each known difference has a name and a function that tells which inputs it covers. A difference that none covers is a fault, and so is a known difference that no input shows. For the focus it compares the reference with the bytes that `crates/hanji-app/tests/joining/reports.rs` expects of the app.
