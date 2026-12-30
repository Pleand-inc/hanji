# Design: the app is built from nothing of the web

## Context

`web/packages.test.ts` read the names in `Cargo.lock` at the root and refused those of packages for the web. The unit of the holder on Windows brought five of them: `js-sys`, `wasm-bindgen`, `wasm-bindgen-macro`, `wasm-bindgen-macro-support` and `wasm-bindgen-shared`. They come by `keepawake`, `zbus` and `uuid`, each for a system on which hanji is not built.

The lock file named packages for other systems before that too, such as `android_system_properties`. So its names never were a list of what the app is built from.

## Decisions

### The promise is about what is built

The requirement says that the app and its tests are built from no package for the web, on macOS and on Windows. The test asks `cargo tree` for each of the three targets that the app is built for, an Apple processor, an Intel processor and Windows, with the packages of the tests and of the build scripts.

Reason: a person who builds the app downloads, compiles and trusts what this list holds. A name in the lock file that no build takes costs them nothing.

Rejected:

- Another library in the place of `keepawake`, to keep the names out. `nosleep-windows` 0.2.1 has no part for Linux, but it hands Windows the address of a text that it has freed already. A call of Windows of hanji's own needs `unsafe`, which hanji does not write.
- A list of the names that the lock file may hold. It would grow with each library that has a part for the web, and would say nothing about a build.

Cost: the test needs `cargo` and the packages of both systems, where it read one file before. The tests of the web build with `cargo` already.

### A target for the web is looked for in each file

The test searched the files that configure cargo and rustup. It now searches each file of the repository outside `web/` for `wasm32` and `wasm64`, so that a script which asks for the target on a command line is found too. It leaves out the workflows, one of which tests what is built for the web, the documents, and the lock files, which name packages.

## Limits

- A package for the web is known by the beginning of its name: `hanji-web`, `wasm`, `walrus`, `js-sys` or `web-sys`. One with another name would not be found. That was so before.
- A workflow that builds the app may ask for a target for the web and no test finds it.

## Which test shows what

| Scenario | Test |
| --- | --- |
| "The two lock files" | `packages.test.ts`: the test of the lock file of the web, and the test of the app on each of the three targets. `web/build.ts`, which the tests of the web run first, builds with `--locked` |
| "The app is built where the web never was" | The workflow `windows`, which never builds for the web, and the workflow `macos`, which tests the app before it builds for the web |
| "The target" | `packages.test.ts`: the test of the files outside the folder of the web |

The same reading of `cargo tree` for the workspace of `web/` found twelve packages for the web, `js-sys` and `wasm-bindgen` among them, so it finds one where one is taken.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is there one place for each rule? | The names of packages for the web stand in one constant of the test | A reading of the change |
| Architecture | Do the dependencies point in the intended direction? | `web/` takes the packages of the app, and the app none of the web | The test of the app on each target |

The other levels are not touched: no screen, no text and no program changes.

## Domains

Read: none. Written: none.

## Scenario review

1 requirement with 2 scenarios was searched. The run returned 3 clauses, 2 of them shown in part, and 1 behavior.

Ended: 2026-12-30T06:34:53Z

Cut:

- Reworded, the scenario "The two lock files": its second half read the lock file of the app, which names what a package takes on systems for which hanji is not built. It now reads what the app and its tests are built from.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The packages that the build for the web takes are locked: only two of them were named | | "The two lock files": the build may not change the lock file and ends with 0 |
| No file outside `web/` asks for a target: only the files that configure cargo and rustup were named | The same sentence, which now leaves out a workflow that tests what is built for the web | "The target": each file but the workflows, the documents and the lock files |
| The app takes in a file that the build for the web writes, and is not built until that build ran | "The build of the app SHALL read nothing that the build for the web writes" | "The app is built where the web never was" |

The run also remarked, outside its two parts, that the test asked for macOS on an Apple processor alone. The scenario now names both processors, and the test asks for both.

Asked:

- none

Dropped:

- none

Not searched: the scenario "The app is built where the web never was", and the sentences that the table names.
