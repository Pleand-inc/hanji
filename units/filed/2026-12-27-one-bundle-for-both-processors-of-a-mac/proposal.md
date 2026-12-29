# One bundle for both processors of a Mac

## Why

A person who works on several Macs has some with an Apple processor and some with an Intel processor, and wants the same hanji on each of them.

- The build compiles the four programs for the processor of the computer that it runs on. A bundle that was built on a Mac with an Apple processor does not start on a Mac with an Intel processor.
- A bundle is signed with a certificate that the keychain of the building Mac holds. Building on each Mac would need a certificate on each of them, and would give bundles that differ.

## What Changes

- Each of the four programs of `Hanji.app` holds the code for both processors, `arm64` and `x86_64`. One bundle, built once and signed with one certificate, runs on both kinds of Mac.
- The build compiles each program once for each processor and joins the two files with `lipo` of macOS.
- The build takes its Rust tools from rustup, which reads the new file `bundle/rust-toolchain.toml` and brings the libraries of both processors. Without rustup the build ends with an error that says so.
- The build looks at the finished bundle before it puts it in place: a program that lacks a processor ends the build with an error.

## What it costs

- The four programs are about twice as large. The bundle of the version 0.3.0 has 17 MB.
- A build compiles everything twice, which about doubles its time.
- The build needs rustup. Until now the first `cargo` on the path was enough, such as that of Homebrew.

## What stays out

- hanji on Windows and on Linux.
- A way to hand the bundle out. It is still copied to the other Mac.
- A limit for the time of a frame on a Mac with an Intel processor. The limit of the spec `window` names a Mac with an Apple M4 and stays as it is.
- A build for one processor alone.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `window`: the processors that the programs of the bundle are made for, where the build takes its Rust tools from, and the check of the finished bundle.

## Impact

- `bundle/`: the commands that compile, the joining of the two files, the check of the processors, the file `rust-toolchain.toml`, and their tests.
- `README.md`: the build of the app needs rustup.
- A bundle that is installed over an older one brings a holder that holds both processors. The handover to it is the one that the spec `holder` describes.
- The programs of a Mac with an Intel processor are the same code as on a Mac with an Apple processor. No source file of a program changes.
