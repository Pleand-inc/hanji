# Releases of hanji with an installer for macOS

## Why

A release of hanji holds an installer for Windows and nothing for macOS. On a Mac a person needs Git, Node, pnpm, rustup and a compiler for Swift, makes a certificate in their keychain and builds `Hanji.app`. An update is the same work again.

A release could not hold the app so far, because each build is signed with a certificate that is in the keychain of the computer that builds, and a computer of GitHub has none. macOS ties the permissions that a person gave to that certificate, so one that is made anew for each release would have macOS ask for every permission after each update.

## What Changes

- **A release holds a package for macOS.** `hanji-setup-<version>.pkg` puts `Hanji.app`, for Macs with an Apple processor and with an Intel processor, into `/Applications`. `hanji-setup.pkg` is the same file under a name that stays, so one address gives the newest package. `SHA256SUMS` holds both beside the two of the installer for Windows.
- **Every release is signed with one certificate**, which is made for the releases alone. One job of the release reads it from the environment `release` of the repository on GitHub and takes it into a keychain of its run. The release compares it with the certificate of the release before and publishes nothing when they differ.
- **One command makes that certificate** as the two files that the environment takes, so that it can be made again in the same form.
- **An update ends no tab.** The package replaces the whole app while hanji goes on: it takes the files of the app from before away and puts new ones there, so the programs that run keep the files that they have open. For a moment of the installation the folder holds no whole app. The next start is the new version, which takes the tabs over.
- **The licenses of the libraries come with the app.** Each build puts `THIRD-PARTY-NOTICES.txt` into `Hanji.app`.
- **A pull request that changes the package makes it and tries it** on a Mac of GitHub, with a certificate that is made in the run and no secret.
- **A release holds the files for both systems or is not made.** When the build or the trial for one of them fails, nothing is published.
- **The readme says how hanji is installed on a Mac**: the address, how a package without a signature of Apple is opened, what a newer package does, and when macOS asks for the permissions again. The way to build hanji on a Mac stays as it is.
- The programs get the version 0.4.1.

## What it costs

- Until the environment and its two secrets are set on GitHub, no release can be made, for Windows neither. The design says what has to be there.
- A person opens each downloaded package through the settings of macOS, because it carries no signature of Apple.
- An installation that breaks off after it took the app from before away leaves no whole app in `/Applications`. The tabs that run go on, and the package installed again puts the app there.
- A hanji of the version before that runs on after an update starts the `hanji-enclave` of the new version for a request of remote access, as it does after a new build from the source.
- A person who built hanji from the source and moves to the package is asked for each permission once more.
- The private key of the certificate is on GitHub. Who gets it can sign a program that macOS takes for hanji, with the permissions that a person gave to hanji.
- A release waits for a Mac of GitHub too, and so does each pull request that changes the package.
- A build from the source fails when it links a library whose license text is missing, as the installer for Windows does.

## What stays out

- A signature with a Developer ID of Apple, and notarization.
- A new version that looks for itself and installs itself.
- A program or a text of the readme that takes hanji away from a Mac.
- A trial on a Mac with an Intel processor and on macOS 14.
- A second run of the tests of the programs in the release.

## Capabilities

### New Capabilities

- `installer-for-macos`: what the package puts on a Mac, what an update does, how the package and the certificate of the releases are made, and how the package is tried.

### Modified Capabilities

- `releases`: the files of a release, the certificate of the releases, and what the readme says of a Mac.
- `window`: the bundle holds the licenses of its libraries, and the releases have a certificate of their own.
- `installer-for-windows`: one scenario names the job for Windows, since a release has two jobs that build.
- `holder`: the scenario that names the version of the programs.

## Impact

- `.github/workflows/release.yml`: a job for macOS beside the one for Windows, and four files to publish in place of two, beside the checksums.
- `.github/workflows/installer-for-macos.yml`: new.
- `bundle/`: the package, the certificate of the releases, the keychain of a run, the comparison of two certificates and the trial are new. The build puts the notices into the bundle.
- `crates/hanji-window/installer/`: the part of the script that writes the notices becomes a file of its own that both systems use, and the license text of `objc2-core-foundation` 0.3.2 and of `objc2-core-services` 0.3.2 is kept.
- `crates/hanji-app/tests/releases/`: the tests that read the workflows and the readme.
- `README.md`: the sections "Installing" and "Licence".
- `Cargo.toml` and each `Cargo.lock` that names a crate of the workspace: the version 0.4.1.
- No code of a program changes. The unit sets no secret and no setting of GitHub.
- After a merge into `main` the release and its tag are public, and a copy that someone took of it stays.
