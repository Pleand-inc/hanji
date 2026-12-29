# Design

## Context

`bundle/compiling.ts` builds the four programs of `Hanji.app`. The two Rust programs are built by the first `cargo` on the path, for the processor of the building Mac. The two Swift programs are built by `swiftc` with a target that takes its processor from `process.arch`. `bundle/bundling.ts` then puts the four files into the bundle, signs them with the certificate of the keychain, checks the signatures and the versions, and puts the bundle in place.

`web/toolchain.ts` already takes the tools of another build from rustup: it asks `rustup which cargo` in the folder `web/`, where `web/rust-toolchain.toml` names a version and a target, and starts that `cargo` with `RUSTC` set to the compiler beside it.

The build goes this way after the change:

1. The build asks rustup for its `cargo`, in the folder `bundle/`.
2. For each of the two processors it builds the two Rust programs with that `cargo` and the two Swift programs with `swiftc`.
3. For each program it joins the two files into one with `lipo`.
4. It puts the four joined files into the bundle, signs, checks the signatures, the processors and the versions, and puts the bundle in place.

## Decisions

### One bundle holds both processors

Each program is one file with the code of `arm64` and of `x86_64`.

Reason: one bundle is built once and signed with one certificate, and it is the same on each Mac. A person copies one thing and does not choose.

Rejected: a build on each Mac with an Intel processor. Each of them would need a certificate of its own in its keychain, and the spec `window` has the programs of every build name the same certificate. Two bundles from one Mac, one for each processor: a person then has to know the processor of a Mac, and nothing is gained but the size.

Cost: the four programs are about twice as large, and a build compiles twice.

### The two files of a program are joined by `lipo`

`/usr/bin/lipo -create -output <joined> <the file for arm64> <the file for x86_64>`.

Reason: it is the tool of macOS for this, and the Mac that builds has it with the tools that already give `swiftc` and `codesign`. A joined file is signed as any program is.

Rejected: `cargo` with two `--target` in one call and a crate that joins. The Swift programs need the joining too, so one way serves all four.

### The Rust tools come from rustup, by a file of `bundle/`

`bundle/rust-toolchain.toml` names the version of Rust and the two targets. The build asks `rustup which cargo` in `bundle/` and starts that `cargo` with `RUSTC`.

Reason: a `cargo` that was installed without rustup has the library of its own processor alone. rustup brings the libraries that the file names when it is asked. The build for the web does the same with a file of its own, so the repository has one way to take tools.

Rejected: the first `cargo` on the path, with an error when a library is missing. On a Mac whose `cargo` comes from Homebrew no build would be possible. A `rust-toolchain.toml` at the root: it would also bind the tests and the proofs, which this unit does not change, to the two targets.

Cost: the build of the app needs rustup, and two files name the version of Rust. A test holds the two versions together.

### The finished bundle is checked for its processors

`lipo -archs` of each program, after the signatures and before the bundle is put in place.

Reason: the check of the versions starts each program, which shows the processor of the building Mac alone. A program that lacks the other processor would be found on the other Mac first.

### No way to build for one processor

The build has no option that leaves a processor out.

Reason: a bundle without a processor is refused by the check above, and a second kind of bundle would have to be told apart by each thing that takes one.

Cost: a build while developing takes twice the time. The tests do not build a bundle.

## Details that the review of the scenarios settled

- Every `cargo` that the build starts is that of rustup, also the `cargo metadata` of `bundle/build-facts.ts`, which reads the version and the target folder. A Mac with rustup and no `cargo` on its path builds the bundle.
- A Mac whose rustup has the version of Rust without the libraries of a target builds the bundle too. rustup brings them when it is asked for its `cargo` in `bundle/`.
- A Mac with an Intel processor does more than open the window: the holder runs there and a tab shows its shell.
- The check of the processors reads each of the four programs, and refuses one that lacks `arm64` as it refuses one that lacks `x86_64`.

## Details that the build settled

- The processors are read before the versions are asked. Asking a version starts the program, and a program without the processor of the building Mac does not start, so the error would not name the processors.
- The files of one processor are `<target>/<triple>/release/<program>` for Rust and `<target>/swift/<processor>/<program>` for Swift, and the joined file is `<target>/joined/<program>`.

## The questions of the design levels

This unit touches the levels code and architecture. It has no screen, so the levels screen, web, layout, content and catalog have no question here.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `compiling.ts` gives the commands that compile and join. `checks.ts` reads the processors. A new file holds the asking of rustup | `window`: "The tools of a build", "A program for one processor" |
| Code | Are external values kept apart? | The answer of rustup and the output of `lipo -archs` are read once, each in one function | `window`: "A rustup that fails", "A program for a third processor" |
| Code | Does success also hold on the combined path? | One build on a Mac gives a bundle whose programs are read with `lipo -archs` and started on a Mac of each processor | `window`: "The programs of a build", "A Mac with an Intel processor" |
| Architecture | Who owns the data and the rules? | `bundle/rust-toolchain.toml` owns the targets, and `programs.ts` the two processors | `window`: "The file of the tools" |
| Architecture | Do the dependencies point in the intended direction? | No program knows that it is joined. The build alone knows the processors | `window`: "The programs of a build" |
| Architecture | What is compatible? | A bundle with both processors replaces one with one processor. The certificate, the identifiers and the files of the bundle stay as they are | The requirement "Permissions outlive a build" of the spec `window`, which does not change |
| Architecture | How far does a failure reach? | A build that fails leaves the bundle from before in place | `window`: "A Mac without rustup", "A program for one processor" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. A bundle that lacks a processor is refused by the build and not mended | `window`: "A program for one processor" |

## Risks

- The program `hanji-enclave` asks the Secure Enclave. Macs with an Intel processor have one only with the security chip T2. On a Mac without it, setting up remote access ends as the spec `remote` says for a computer without a Secure Enclave.
- The limit of 8 ms for a frame is measured on a Mac with an Apple M4. A Mac with an Intel processor may take longer, and nothing here measures it.

## Not verified

Before the proposal, on a Mac with an Apple M4 and macOS 27.2: `cargo build --release --target x86_64-apple-darwin` of `hanji-app` and `hanji-holder` with the tools of rustup, and `swiftc` with the target `x86_64-apple-macos14.0` on the sources of the window program, each ended with 0. On a Mac with an Intel processor and macOS 26.7 the two Rust programs printed their version, and `hanji-app lines` printed 76 lines. In a folder with a toolchain file that names the two targets, `rustup which cargo` (rustup 1.29.4) brought the library that was missing.

| What is not known | What shows it |
| --- | --- |
| What the window draws on a Mac with an Intel processor, and whether a tab with a shell shows its prompt and takes keys | A look at the screen of such a Mac. No picture of that screen could be taken from another computer |
| Whether `hanji-enclave` makes its keys in the Secure Enclave of a T2 chip | Setting up remote access on such a Mac |
| Whether the bundle runs on macOS 14 on a Mac with an Intel processor | The bundle on such a Mac. The Macs at hand have macOS 15.7 and 26.7 |

What the build of this unit showed, on the same two Macs:

- A build from an empty target folder, with the libraries of `x86_64-apple-darwin` taken out of rustup before, ended with 0 after 5 minutes 13 seconds. rustup brought the libraries when it was asked for its `cargo`.
- `lipo -archs` names `x86_64 arm64` for each of the four programs of the bundle, and `codesign --verify --strict` passes on both Macs.
- The bundle has 37 MB. The bundle of the same version for one processor has 17 MB.
- On the Mac with an Intel processor each of the four programs printed its version. After the bundle was opened there, the program of the window, `hanji-app` and the holder ran, the window server listed a window of 1200 by 832 points of the program of the window as on screen, and the program of the first tab ran under the holder.

## Domains read

None. The unit brings no language, tool or field that the repository does not use yet.

## Scenario review

One run searched the 4 requirements and 6 scenarios of the delta `window`. It returned 13 clauses, 3 of them shown in part, and 3 behaviors. The delta holds 4 requirements and 8 scenarios now.

Ended: 2026-12-27T06:30:07Z

Cut:

- Split: the requirement "The build takes its Rust tools from rustup" stated two behaviors, where the build takes its tools from and what the file `bundle/rust-toolchain.toml` names. The second is now the requirement "The file of the Rust tools of the bundle names both targets", with the scenario "The file of the tools" under it.
- Taken together: the scenarios "A Mac without rustup" and "A rustup that fails" showed two conditions that one clause treats alike. They are the one scenario "rustup gives no `cargo`", which names both. The clause now lists the two conditions.
- Taken together: the scenarios "A program for one processor" and "A program for a third processor" showed two conditions that one clause treats alike. They are the one scenario "A program with other processors", which names both. The clause now lists the two conditions.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The window opens on a Mac with an Intel processor while the holder ends at its start | The proposal: "One bundle, built once and signed with one certificate, runs on both kinds of Mac." | The sentence "On a Mac of either processor the bundle opens its window, starts its holder and runs the program of a tab", and the scenario "A Mac with an Intel processor", which now asks for the holder and the prompt of a shell |
| "compiles the Rust programs with that `cargo`": no scenario named the two programs | | The scenario "The tools of a build" names `hanji-app` and `hanji-holder` |
| The build does not have the missing libraries of a target brought, and ends with the error of `cargo` | The proposal: "reads the new file `bundle/rust-toolchain.toml` and brings the libraries of both processors" | The sentence "Libraries of a target that rustup lacked before it was asked do not end the build", and the scenario "A library is missing" |
| The build reads the workspace with the first `cargo` on the path | The proposal: "The build takes its Rust tools from rustup" | The sentence "It starts no other `cargo`, also for what it reads of the workspace", and the scenario "A path without `cargo`" |
| "it reads the processors of each of the four programs": the scenario named `hanji-holder` alone | | The scenario "A program with other processors" takes each of the four in turn |
| "because it lacks one of them": no scenario had a program that lacks `arm64` | | The same scenario names `x86_64` alone |

Asked:

- none

Dropped:

- none

Not searched: the two sentences and the two scenarios that the rows above added, and the scenarios that they changed.
