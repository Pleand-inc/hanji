# The seeds

`stream/` holds the 3,271 inputs of the folder `test/fuzz-libghostty/corpus/stream-cmin` of [Ghostty](https://github.com/ghostty-org/ghostty) at the commit `8f8705b5dd28b6bf67d080ee8d48705e2a3e285f`, unchanged. Their names begin with `id_`, and their licence is `LICENSE`.

The first byte of each of these inputs chooses a path of the fuzzer of Ghostty and is no output of a program. The comparison with the reference reads the files whose names begin with `id_` and leaves that byte out. The target `stream` reads its first two bytes as the size, and `resume` its first two as the place of the cut and the next two as the size.

`state/` holds written states of small terminals, for the target `state`. This command, run in `crates/hanji-engine/fuzz`, writes them. When the form of the state rises, the old ones are kept under other names, since an engine reads each earlier form.

```sh
cargo run --example write_the_seeds_of_state
```

The recordings of `../../../hanji-engine-reference/recordings` are seeds in `stream/` too, in parts of 4,096 bytes. One recording is added with this command, run in `crates/hanji-engine/fuzz`, with the name of the recording in place of `zsh-main-80x24`:

```sh
split -b 4096 ../../hanji-engine-reference/recordings/zsh-main-80x24.output seeds/stream/zsh-main-80x24-
```
