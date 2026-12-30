## MODIFIED Requirements

### Requirement: Who builds the app needs nothing of the build for the web

The packages that the build for the web takes SHALL be locked in the lock file of `web/`. The app and its tests SHALL be built from none of the packages that are needed for the web alone, neither on macOS nor on Windows. The build of the app SHALL read nothing that the build for the web writes. No file outside `web/` SHALL ask the toolchain for a target for the web, but for a workflow that tests what is built for the web.

Cargo locks what a package takes on every system, also on those for which hanji is not built. The lock file of the app may therefore name a package for the web that no build of the app takes.

#### Scenario: The two lock files

- **WHEN** Cargo builds for the web by the lock file of `web/` and may not change it, and Cargo lists, by the lock file of the app, what the app and its tests are built from on macOS with each of the two processors and on Windows
- **THEN** the build for the web ends with 0, its lock file holds `wasm-bindgen` and `wasm-bindgen-cli-support`, and none of the lists holds a package for the web

#### Scenario: The app is built where the web never was

- **WHEN** the app and its tests are built from a checkout in which the build for the web never ran
- **THEN** the build ends with 0

#### Scenario: The target

- **WHEN** each file of the repository outside `web/` is read, but for the workflows, the documents and the lock files
- **THEN** none names a target for the web, and the workspace at the root holds no package of `web/`
