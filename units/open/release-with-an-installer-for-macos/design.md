# Design: releases of hanji with an installer for macOS

In these documents "installer" is the file for Windows and "package" the file `.pkg` for macOS.

## Context

- A release holds the installer for Windows under two names and `SHA256SUMS`. `v0.4.0` is the one release so far, and `Cargo.toml` names `0.5.0`.
- `.github/workflows/release.yml` has three jobs: the look at the version, the build on Windows and the publishing. The build on Windows took 4 min 15 s in the release of `v0.4.0`.
- `pnpm run bundle` builds `Hanji.app` for both processors, 37 MB, in about 5 minutes from an empty folder on an M4. It signs with the one certificate `Hanji Build` that it finds in the keychains of the computer, refuses none and refuses two (`bundle/signing.ts`), and compares the version and the commit that the four programs print before it puts the bundle in place. `--make-certificate` makes the certificate in the keychain of a person.
- macOS keeps a permission with what the signature of an app requires, the identifier and, for a certificate that nobody issued, that certificate ([TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)). So another certificate is another app to it.
- On macOS the app copies `hanji-holder` and `hanji-enclave` out of the bundle into `~/Library/Application Support/hanji` and has the system run the holder from there. A newer app brings its newer holder by a handover, in which the programs of the tabs run on (spec `holder`, "The app brings the newer holder").
- Read in the manual pages of `pkgbuild` and `productbuild` of macOS 27: a list of properties for the bundles of a package goes with `--root` alone. `BundleIsRelocatable` has an installation look for a copy that was moved and update that one, and it is off by itself only from the `pkgbuild` of macOS 27 on. `BundleIsVersionChecked` leaves out a bundle that is not newer. `BundleOverwriteAction` with `upgrade` "atomically replaces any version on disk", with the effect of deleting old paths, and `update` installs nothing where no version is on the disk. Without `arm64` in `hostArchitectures` the file `Distribution` is evaluated under Rosetta 2.
- Read in the documentation of GitHub: a job that names an environment gets its secrets, and no other job does. A run that names an environment which does not exist makes it, without protection and without secrets. The rule on the branches of an environment is compared with the ref of the run. A computer of GitHub is a machine that is made for a job and thrown away after it. ([environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments), [signing on a Mac of GitHub](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications))
- By `cargo tree`, `hanji-app` and `hanji-holder` link 100 packages of others for the two processors of a Mac. Two of them hold no text of their license: `objc2-core-foundation` 0.3.2 and `objc2-core-services` 0.3.2.

## Decisions

### The package is `hanji-setup-<version>.pkg`, and `hanji-setup.pkg` beside it

Reason: the names are those of the installer for Windows, and the ending tells the system. The second name makes the address of the newest package stay the same.

Rejected: a name with the system or the processor. No other file of a release ends with `.pkg`, and the package is for both processors.

Cost: each release holds the same bytes twice. The two addresses differ by their ending alone, so the readme gives each under the heading of its system.

### A package with one component and no script puts the app into `/Applications`

`pkgbuild --root` packs a folder that holds only `Hanji.app`, with the place `/Applications` and these properties of the bundle: not relocatable, not checked for its version, `upgrade` as the way to replace. `productbuild --distribution` wraps it, with both processors in `hostArchitectures`, the whole Mac as the one place to install to and no choices.

Reason: `/Applications` is where a person and the Finder look for an app, and the path stays over updates. Each of the three properties answers a way in which an installation could go wrong without an error: a build in the clone of a person would be replaced in the place of the installed app, a lower version would be left out, and files of the version before would stay in the bundle.

Rejected:

- `pkgbuild --component`. It takes no list of properties, and the packing on macOS 26 would make the bundle relocatable.
- An archive or a disk image. The person moves the app by hand, over a running one the Finder refuses, and macOS gives an app that came out of a downloaded archive the mark of the download.
- A script of the package that moves the app into place. It would run with the rights of root for what `upgrade` does by itself.
- A package for one user, into `~/Applications`. It needs no administrator, and the readme and the package would then speak of a folder that most Macs do not have.

Cost: an installation asks for the password of an administrator. The app belongs to root, so a person who wants to put a build of theirs into `/Applications` has to remove the installed one first.

### The identifier of the package is `kr.co.salesmaker.hanji.package`

Reason: macOS keeps the record of an installation under it, so it stays the same for each version. It begins with the identifier of the app and is not the same, because the app, the holder and the enclave each have one of their own.

### The package puts its version in place, also over a higher one

Reason: the person opened that package. When a release has a fault, the one before is the way back. The installer for Windows does the same.

Rejected: refusing a lower version. The person would have to remove the app by hand first.

Cost: the holder of the higher version goes on. An app that is older than the holder replaces nothing, and it shows `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` when the two have no version of the protocol in common.

### An update asks nobody to close hanji

The package names no app that has to be closed, and runs nothing at its end.

Reason: the programs of the tabs are agents at work. The installation writes into no file of the app from before: it takes those files away and puts a new folder with new files there, so the running programs keep the files that they have open, as after a new build, whose folder from before is removed too. The next start is the new app, which takes the holder over while the programs of the tabs run on. A person who updates loses nothing and has nothing to do but to open hanji again.

Rejected: closing hanji from the package, and starting it at the end. The window that a person has open would go away in the middle of their work.

Cost: a running app of the version before finds the new files at the paths of the bundle. By a reading of the code it starts `hanji-enclave` from there for a request of remote access, and takes `hanji-holder` from there when it has to start a holder. A person who built hanji and puts a new build in place of a running one meets the same today. It ends with the next start of the app.

### The package stays without a script, though the app is missing for a moment

The manual page of `pkgbuild` says that `upgrade` replaces the bundle atomically. A run on a Mac of GitHub with macOS 26 showed otherwise: the installation removed the app from before file by file in its place and then moved the new one in. In 11,939 readings of `/Applications/Hanji.app` the app lacked files for about 74 ms, and the folder was not there for about 32 ms of that. No reading found files of both versions, the new folder and its programs were new files, and the two programs that ran went on. The app of that run was a stand-in of four small programs and about 200 files.

The package keeps `upgrade` and gets no script that moves the app from before aside.

Reason: a person who opens hanji in that moment of an installation that they started gets an error once and opens it again. The build from the source has such a moment too, between its two renames. A script of the package would run as root on each Mac that installs hanji, and would have to keep and remove the folder from before by a rule of its own.

Rejected: a script that renames the app from before aside and the new one in. Rejected: a swap of the two folders in one call of the system, which was not tried.

Cost: how long the moment is depends on the Mac. The trial of the package of the real app on a Mac of GitHub measured 30 ms, for 27 ms of which the folder held no file. Each trial prints its own measure.

### The package refuses a macOS before 14 with a text of our own

The file `Distribution` holds a script of the check, which compares the version of macOS and gives `hanji를 설치하지 못했어요. macOS 14 이상에서 설치해 주세요`.

Reason: the app runs on macOS 14 and later. Without the check the installation would pass and the app would not open. The text has the form of the one of the installer for Windows.

Rejected: `allowed-os-versions`, the ready element for this. In a trial on macOS 27.2.1 the program `installer` told only that the volume is disabled, and the text of a check of our own was shown.

The function of the check takes the version as a value, so that it is run for 13.7 on a newer macOS.

### The licenses of the libraries are in the bundle, for each build

The build writes `Contents/Resources/THIRD-PARTY-NOTICES.txt` before it signs, from what `cargo tree` names for the two targets, without the libraries of tests, of builds and of macros. The part of `make-the-installer.ts` that writes the notices becomes a file of its own in `crates/hanji-window/installer/`, which the installer for Windows and `bundle/` use, with the one folder of the kept texts beside it. The folder `crates/hanji-window/installer/` is the package `hanji-installer` of the workspace (`pnpm-workspace.yaml`), because `bundle/` imports the file by the name `hanji-installer/notices`. The texts of `objc2-core-foundation` 0.3.2 and `objc2-core-services` 0.3.2 are added there.

Reason: the licenses ask that their notices go with a copy in binary form, and the package is such a copy. In the bundle they stay with the app wherever it goes. One bundle for everyone means that what a person builds and what a release holds differ only by the certificate.

Rejected:

- A release without them. It breaks what the licenses ask.
- A file beside the app in `/Applications`, which belongs to no app there, and a sixth file of the release, which does not go with the installed app.
- A choice of the build that adds them for a release alone. Two forms of the bundle would exist, and a missing text would show in the release first.
- A second copy of the code that writes them, in `bundle/`.

Cost: a person who builds from the source meets the error of a library without a text too. A pull request that brings such a library is stopped by the workflow of the package, because `Cargo.lock` starts it.

### The releases have a certificate of their own

It has the form that `bundle/certificate.ts` gives today: `CN=Hanji Build`, RSA with 2048 bits, SHA-256, issued by itself, for signing code alone, valid for 3,650 days.

Reason: the build finds the certificate by its name and asks for no other thing. The key of a computer that builds from the source stays on that computer, and a leak of one of the two keys does not reach who trusts the other.

Rejected: the certificate of a computer that builds. Its key would leave the keychain that it was made in, and each build there would pass for a release. Rejected: a new certificate for each release. macOS would ask for every permission after each update.

Cost:

- A person who moves from a build of theirs to a release is asked for each permission once more. One who opens both in turn is asked again when they change from one to the other, because both have one identifier.
- Who gets the key can sign a program that macOS gives the permissions of hanji. The certificate cannot be called back, because nobody issued it. A new one is the only remedy, and with it macOS asks each person again.

### A command of `bundle/` makes that certificate as the two files that GitHub takes

`pnpm run bundle --make-certificate-of-the-releases <folder>` writes `HANJI_BUILD_CERTIFICATE` and `HANJI_BUILD_CERTIFICATE_PASSWORD`, named as the secrets and holding their values.

| File | What it holds |
| --- | --- |
| `HANJI_BUILD_CERTIFICATE` | The certificate with its key as PKCS #12, exported by `/usr/bin/openssl` of macOS, in base64 on one line, without a line end |
| `HANJI_BUILD_CERTIFICATE_PASSWORD` | 24 random bytes as 48 hexadecimal digits, without a line end |

They are set with these commands, which read the values from the files and print neither:

```sh
gh secret set HANJI_BUILD_CERTIFICATE --env release --repo Pleand-inc/hanji < <folder>/HANJI_BUILD_CERTIFICATE
gh secret set HANJI_BUILD_CERTIFICATE_PASSWORD --env release --repo Pleand-inc/hanji < <folder>/HANJI_BUILD_CERTIFICATE_PASSWORD
```

Reason: a certificate that is made by hand could differ in the name, the use or the form of the file, and the first release would find it out. The checks of a pull request take the same command, so the form that a release needs is tried before a release needs it. The `openssl` of macOS writes a form of PKCS #12 that `security import` of macOS reads, as the build relies on today.

Rejected: a choice of `--make-certificate` that also exports. That command puts the certificate into the keychain of the person, where a second `Hanji Build` stops the builds from the source.

The two values are kept in a second place too, because GitHub gives a secret back to nobody, and without them the next certificate is another one. They are kept there as two texts. The certificate is not imported into a keychain of a Mac that builds from the source, because `bundle/signing.ts` refuses two certificates with the name `Hanji Build`. The folder with the files is deleted after that.

### A script takes the certificate in before the build, and another takes the keychain away before the trial

The first makes a keychain with a random password in `RUNNER_TEMP`, imports the certificate with its key marked as one that cannot be exported, lets `codesign` use the key without a question (`security set-key-partition-list`), puts the keychain before the others in the list and deletes the file of the import. It ends when it did not find exactly one certificate `Hanji Build` then. Both run only where `GITHUB_ACTIONS` is `true`.

The import names no format. A run on a Mac of GitHub with macOS 26 showed that `security import` with `-f pkcs12` leaves the key one that can be exported in spite of `-x`, and that without `-f` the export ends with 1. The step after the build reads the mark of the key with `security dump-keychain`. An export of a key that can be exported asks in a window, and on a Mac of GitHub nobody answers it.

The same step looks for a file with the certificate that was left in the folder of the run or in the folder for temporary files. It goes by the names that the scripts give, `*.p12` for a file and `hanji-certificate-*` for a folder, and reads no contents, so it does not find a copy with another name.

Reason: `bundle/signing.ts` looks through the list of the keychains and stays as it is. A missing or broken secret fails in the first minutes and not after the build. With the keychain gone the app is tried on a Mac that does not know the certificate, which is the Mac of a person.

Rejected:

- The login keychain of the runner. Its password is that of the image, and another certificate could be in it.
- An action of a third party that imports certificates. It would get the key.
- Taking the keychain away in a step that runs after a failure too. The spec `releases` asks that no step holds a condition, and the computer is thrown away with the keychain after the job.
- A job of its own that signs and gets nothing but the finished programs. The scripts of the libraries that run in a build would then never be on the computer that holds the key. It needs a second Mac, for which a run waits again, and the signing, which is now one part of the build, would be split from it.

Cost: the code that a build of the locked libraries runs is on the computer that holds the key, for the time of the build. The versions are those of `Cargo.lock` and `pnpm-lock.yaml` on `main`. A process of the same user there can read the files of the run and list the arguments of each program that runs. The password of the certificate is an argument of `security import -P`, because `security import` takes it in no other way without a window, and the password of the keychain of the run is an argument of `security` too. Both are there while the script takes the certificate in, before the build starts, so a process that an earlier step left running could list them.

### One step of one job gets the two values, from an environment

The job for macOS of `release.yml` names the environment `release`. The step of the first script has the two values among its variables, and no other step has.

Reason: a secret of the environment reaches only a run for a branch that the environment admits. A secret of the repository reaches each workflow of each branch, so a changed workflow on a work branch could print it.

Rejected: `deployment: false` beside the name, with which GitHub makes no record of a deployment for each release. That the rule on the branches holds with it was not found in the documentation.

Cost: GitHub lists each release as a deployment to `release`.

### The job for macOS stands beside the job for Windows, and the publishing waits for both

The job runs on `macos-26` and needs the look at the version. The publishing needs both jobs, takes both files, copies each under its second name, writes `SHA256SUMS` and makes the release in one command, as today.

Reason: a release of one system alone would leave the address of the newest file of the other one without an answer, because GitHub takes it from the latest release.

Rejected: publishing for Windows when the job for macOS failed, for that reason, and adding the package to the release afterwards. For a time the latest release would then give no package.

Cost: a release waits for the slower of the two. Jobs on `macos-26` of a public repository waited between some seconds and 36 minutes for a computer in the runs that were read. While the certificate is not set, no release is made at all.

### The workflow compares the certificate with that of the release before

After the build a script lists the releases of the repository, takes the one of the highest version among those that hold `hanji-setup.pkg`, downloads that package, unpacks it with `pkgutil --expand-full`, and compares the certificate of its app with the one that signed the new app. A list in which no release holds a package means that no release has a package yet. Every other failure ends the run.

Reason: a secret that was set again with another certificate would otherwise go out in silence, and each person would find it out by the questions of macOS. The list is read and not the address of the newest package, because that address answers 404 too when the newest release lost its package or was made by hand, and the comparison would then pass a release with another certificate.

Rejected: the fingerprint of the certificate in a file of the repository. The certificate would have to be made before this unit is merged, and its fingerprint kept in two places. Rejected: no comparison.

Cost: when the certificate has to change on purpose, this step has to be changed in the same release.

### The job that publishes looks at the version once more

The job that publishes runs the look at the version again as its first step, and publishes nothing when the version is not new by then.

Reason: the failed jobs of a run can be started again after a higher version was released. The job that looked at the version passed in that run and does not run again, so the run would publish the lower version as the newest release.

### A pull request tries the package in a workflow of its own

`installer-for-macos.yml` has one job on `macos-26`. It makes a certificate with the command for the releases, writes the two values into the variables of its run, and then goes the way of the release. It runs for a pull request that changes one of the files that the package is made of and tried by. A newer commit of the pull request cancels the older run.

Reason: the job of `macos.yml` takes 28 to 35 minutes, and the build and the trial, which take about 6, would add to it for each pull request. Beside it the workflow runs at the same time, and only where it can find something. A pull request into `main` has to raise the version in `Cargo.toml`, so the way of the release is always gone once before a release.

Rejected: a step in `macos.yml`, for that time. Rejected: a run for each pull request without a list of files. Rejected: a start by hand, which would be forgotten.

Cost: a change of a crate alone that breaks the build for `x86_64`, or the bundle, shows in the next pull request that starts this workflow, at the latest in the one into `main`. A pull request that changes only `code-checks`, `pnpm-lock.yaml` or the `package.json` of the repository, from which the package is made and tried too, does not start it either. The job `macos` of the release makes and tries the package before anything is published. A run may wait for a Mac.

### The programs keep the version 0.5.0

Reason: `0.5.0` is higher than `0.4.0`, the one released version, so the look at the version lets it through. No version of the protocol comes with this unit.

Rejected: `0.5.1`. `0.5.0` would never be released.

## What has to stand on GitHub before the first release with the package

This unit changes none of it.

| What | Its form | What shows it |
| --- | --- | --- |
| The environment `release` of the repository | It admits runs for selected branches, and `main` is the one that is selected | A run of a throwaway branch with a job that names the environment, before a real value is in it: GitHub refuses the job |
| The secret `HANJI_BUILD_CERTIFICATE` of that environment | The file of that name that the command writes | The step that takes the certificate in |
| The secret `HANJI_BUILD_CERTIFICATE_PASSWORD` of that environment | The file of that name that the command writes | The same step |
| The two values in a second place | As two texts, not as a certificate in a keychain of a Mac that builds from the source | Reading them back once |

The environment and its rule stand before the values are put in. A run that names the environment before that has GitHub make it without a rule, and then each branch may use it. When it is there already, the rule has to be looked at and not taken for granted.

While this does not stand, a push to `main` with a new version ends like this: the job for Windows builds and hands on its file, the job for macOS fails at the step that takes the certificate in and names the two secrets, the publishing does not start, and there is no release and no tag. So merging `develop` into `main` before it stands brings no release, for Windows neither. After the values are set, the failed jobs of that run are started again, and the version is released without a new commit. The merge of this unit into `develop` needs nothing of this.

## Details

- The new files are TypeScript in `bundle/`, beside the code that they use, and run with the packages that `pnpm install` brings: the package, the certificate of the releases, the keychain of the run, the comparison and the trial.
- The package is made in a folder of its own that holds nothing but a copy of the app, made with `ditto`. The script reads the version from the property list of the app, checks the signature with the checks of `bundle/checks.ts`, and writes the package without a signature. Those checks call `codesign --verify` with `--verbose`, because without it the answer names the app and not the file that was changed.
- The lower version of the trial is a copy of the built app whose property list names 0.0.1 and which holds one more file. It is signed anew with the same certificate while the keychain is there, and packed by the same script. Its programs print the version of the release, so the handover of the holder is not a part of the trial. A second copy names 1000.0.0. It is signed in the same way and not packed, and stands in another folder while the package is installed.
- The trial writes a `hanjirc` of its own into `~/.config/hanji`, with which the shell of a new tab prints the number of its process, because the trial finds the shell of the tab by that number in the window.
- The trial registers each copy of the app that it puts into a folder by itself with macOS, by `lsregister`. No reason for it was recorded.
- The build of the bundle names to cargo the one program that it takes from each package. The package of the holder holds programs of its tests too, and one of them does not build with the libraries of the holder alone.
- `actions/upload-artifact` hands on `hanji-setup-*.pkg` under a name of its own, from a folder in which the package of the lower version is not.
- The job for macOS has a `timeout-minutes`, and so has each step that waits for a program or a window.
- The checkout takes no tags: the comparison of the commit reads the 12 digits that `git describe --always` gives and compares them with the start of `GITHUB_SHA`.
- The tests that start `security`, `installer` or the app run in the two workflows alone. The rest of the scripts is tested with stand-ins for the programs, as `bundle/` does today.
- The readme takes the names of the buttons from the pages of Apple in English and in Korean: [Safely open apps on your Mac](https://support.apple.com/en-us/102445), [the same in Korean](https://support.apple.com/ko-kr/102445), and [Open a Mac app from an unknown developer](https://support.apple.com/guide/mac-help/mh40616/mac), which says that the button is there for about an hour. It quotes no words of the warning itself, because these pages do not give those that macOS shows for a package.
- The command of the readme for the checksum is `shasum -a 256 hanji-setup.pkg`.
- The tests of `crates/hanji-app/tests/releases/` count the jobs, the files and the uses of the token, and read the sentence of the readme on macOS that goes.

## What a pull request tries, and what only a release shows

| What | In a pull request | In a release |
| --- | --- | --- |
| The form of the two values, the keychain of the run and the signing | With a certificate of the run | With the certificate of the releases |
| The build for both processors, the notices and the package | Yes | Yes |
| A first installation of a package with the mark of a download, by `installer` | Yes | Yes |
| A build in another folder, a lower version, an app of a person | Yes | Yes |
| An update while hanji runs with a tab, and the next start | Yes | Yes |
| That both versions of the trial are one app to macOS, by what their signatures require | Yes | Yes |
| The commit that the programs print | No | Yes |
| The comparison with the release before | Its tests, with stand-ins for the answers | Yes, and from the second package on with a real one |
| That the environment gives the values, and to `main` alone | No | The first half. The second is shown by hand, as the section above says |
| The addresses of the newest files | No | After the publishing, by a download |
| What macOS shows for a package that a browser downloaded, and the way through the settings | No | By hand, with the first package |
| That macOS asks for a permission once after the move from a build, and not after the next release | No | By hand, with the first and the second package |

## Design levels

This unit touches the levels code, architecture and content. The pages of the installation are those of macOS.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The build makes and signs the app. One script packs it, one takes the certificate in, one compares, one tries. None does the work of another | `installer-for-macos`: "The package of an app", "The order of the steps" |
| Code | Are external values kept apart? | The two values are opened and compared with the name of the certificate before the build. The downloaded package is read as a file and never installed | `installer-for-macos`: "A value that cannot be used"; `releases`: "The address does not answer" |
| Code | Does success also hold on the combined path? | A pull request goes the way of the release with the same commands, and the release installs the file that it publishes | `installer-for-macos`: "The same way as a release", "The trial of a release" |
| Architecture | Who owns the data and the rules? | The environment on GitHub owns the certificate of the releases, and a keychain of a person that of their builds. The package owns `/Applications/Hanji.app`, and the app and the holder own what is in the folder of the user | `releases`: "Who reads the secrets"; `installer-for-macos`: "What stands beside the app" |
| Architecture | Do the dependencies point in the intended direction? | The package takes a finished app, and the build knows of no package. No program of hanji knows of either | `installer-for-macos`: "What the workflows run" |
| Architecture | What is compatible? | The app of before runs on over an update, and the tabs go over to the new holder. The way to build from the source keeps its commands | `installer-for-macos`: "hanji runs while it is updated", "The start after an update"; `releases`: "What the section on the build keeps" |
| Architecture | How far does a failure reach? | A step that fails leaves no release for either system, and the same run can be started again. A refused installation leaves the Mac as it was | `releases`: "One of the two systems fails", "The secrets are set afterwards"; `installer-for-macos`: "The version of macOS" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. An app that is not whole is not packed, and a certificate that differs ends the run | `installer-for-macos`: "An app that is not whole"; `releases`: "Another certificate" |
| Content | Do the texts say what happened and what the person can do? | The text of the refused macOS does. The readme gives the way through the settings in the order in which a person meets it, and says before the move from a build that macOS asks again | `installer-for-macos`: "The version of macOS"; `releases`: "What the section says of the first opening", "From a build to the package" |

## Scenario review

One run searched 33 requirements with 89 scenarios. It returned 147 clauses, 25 of them not shown (9 by no scenario of their requirement, 16 in part), and 4 behaviors.

A second run searched the two requirements that a trial of the build changed, "The package replaces the installed app whole" and "An installation ends no program of hanji", with 8 scenarios. It returned 11 clauses, 4 of them not shown (2 by no scenario, 2 in part), and 3 behaviors.

Ended: 2026-12-29T18:43:41Z

Ended: 2026-12-29T19:02:45Z

Cut:

- `installer-for-macos`: nothing was cut. The delta makes the new spec, with one behavior for each of its 14 requirements as their sentences were read.
- `releases`, `window`, `installer-for-windows`: nothing was cut. The modified requirements stand whole; a script of the run that wrote the unit compared their scenarios with the main specs and found no name lost, and `spec-units check` reports no delta that does not fit.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Behavior: the failed jobs of the run of a version are started again after a higher version was released, and the lower one is published as the newest release | "one address gives the newest package", of the proposal | The sentence on the second look in "Only a new version is released", and "A run that is started again after a higher version" |
| Behavior: the newest release holds no package, the address answers 404, and a release with another certificate is published | "The release compares it with the certificate of the release before and publishes nothing when they differ", of the proposal | "Every release is signed with the certificate of the releases" compares with the release of the highest version that holds a package: "The first release with a package", "The newest release holds no package", "GitHub does not answer" |
| Behavior: an installation over an installed hanji leaves, while it goes on, a `Hanji.app` that is missing or holds part of the files | The proposal forbade it when the run searched, with "in one step". A run of the build then showed that the installation of macOS does it, and the proposal and the requirement now allow that moment and forbid files of both versions side by side | "The app during an installation" |
| Behavior: the readme says that a newer package opens like any file | "A person opens each downloaded package through the settings of macOS", of the proposal | The sentence on the way of the first one in "The readme says what a newer package does on a Mac", and "The opening of a newer package" |
| "one of the two secrets is missing or cannot be used": no scenario named one secret alone or one that cannot be used | | "The secrets are not set" names both cases |
| "The four programs of the released app are signed with the certificate that `HANJI_BUILD_CERTIFICATE` holds" | | "The certificate of the released programs" |
| "with the same tabs" | | "A newer package" names it |
| "What the running programs use stays whole": the scenario asked only for another folder | | "hanji runs while it is updated" names the four programs as new files. The sentence now says what the run of the build showed: the package writes into no file of the app from before |
| "the package asks for none of them to be closed": a restart or a logout passed | | "Nobody is asked to close a program" names both |
| "The script leaves no other file with the certificate", and "prints neither value" for a run that succeeds | | "The certificate is taken in" names the folder for temporary files and the output, and "A value that cannot be used" names the file |
| "which only a run for the branch `main` may use": the same values as secrets of the repository passed | | The sentence on the repository and the organization in "One step of the release alone reads the certificate", and "Where the secrets are kept" |
| "makes a new certificate", "which is new each time" and "a key of RSA with 2048 bits" | | "Two runs of the command", and "The two files" names the key |
| The four installations of the trial, what the trial fails for, and "The lower version is made in the run from the same app" | | "The installations of the trial", and "A package that fails its trial" names the owner, the mode, a file left, the mark of the download and the tab |
| "a user who is no administrator can open it", and "the package makes and changes nothing" beside the app | | "A first installation" names the folders and the programs, and "Nothing outside the app" |
| "offers to start none" | | "The scripts of the package" names it |
| "such as one that a person built or moved" | | "A build in another folder" names `~/Applications` |
| "reads no secret": a fork gets empty secrets, so a workflow that names one passed | | "The workflow names no secret" |
| "`hanji` and `hanji-enclave` link no library but those of macOS", and "each with the texts of its license" | | "The programs that link no library", and "What the file names" asks for each text |
| "The section "Installing" gives the package for a Mac", and the link "as the way of who builds hanji from the source" | | "What the readme says of macOS" names both |
| "with `pnpm run bundle`" | | "The build of the released app" |
| "was not checked by Apple" | | "What the section says of the first opening" names it |

| Second run. "then puts the app of the package there as a whole": the scenario let an app of the package that lacks files pass. "at no moment a file of the one beside a file of the other": the readings covered the property list and the four programs alone | | "The app during an installation" lists each file of the app, and asks that each listing after the first file of the package holds the files of the package, all of them and no other |
| Second run. "The package writes into no file of the app from before", and "each file of the installed app is a new one" for the four programs alone | | "A file that a program has open", and "hanji runs while it is updated" names each file |
| Second run. Behavior: an installation breaks off after the app from before was taken away, and `/Applications` keeps no whole app | None. The decision "The package stays without a script, though the app is missing for a moment" has the installation of macOS do the replacing, so the sentence allows it and says what brings the app back | The sentence on an installation that breaks off, "An app that lacks files", and in the spec `releases` "An installation that broke off" |
| Second run. Behavior: the `hanji` from before runs on and starts the `hanji-enclave` of the other version | None. The cost of the decision "An update asks nobody to close hanji" names it, and a new build from the source does the same | The sentence on a program that starts another program of the app. "hanji runs while it is updated" shows that the files at the paths are those of the package |

Asked:

- none

Dropped:

- Second run. Behavior: after the update the new app attaches to the holder of the version before, and the new holder never takes the tabs over. The scenarios of the requirement `The app brings the newer holder` of the main spec `holder` reject it for each way in which an app comes to its folder, and the requirement of the package now names that requirement.

Not searched: the scenarios "An app that lacks files", "A file that a program has open" and "An installation that broke off", the sentences that they show, and the scenarios "A run that is started again after a higher version", "The certificate of the released programs", "The newest release holds no package", "Where the secrets are kept", "The build of the released app", "The opening of a newer package", "The programs that link no library", "Nothing outside the app", "The app during an installation", "Two runs of the command", "The installations of the trial" and "The workflow names no secret", and the sentences that they show.

## Domains read

The notes of the team that are kept outside this repository: on windows, signing and updates of apps for macOS, on the keychain of macOS and its command `security`, on changing a secret, and the levels code, architecture and content of design. They hold no part on packages of macOS and none on environments of GitHub. For these the manual pages and the documentation that "Context" names were read.

## Risks

- For a moment of an installation over an installed hanji, `/Applications/Hanji.app` is missing or lacks files. How long that is on a slower Mac, or on one with an Intel processor, was not measured.
- The key is on GitHub. Who can merge into `main`, or change the environment, can get at it.
- The certificate ends after ten years. The build looks for it without asking whether it is still valid, and what macOS does with the permissions then is not known.
- A person who has both an installed hanji and a build of theirs has two apps with one identifier, and macOS decides which one it opens by the name.
- The package leaves no way to remove hanji. A person who puts the app into the trash keeps the holder, which the system starts at each login. That is so for a build from the source today, and the readme says nothing of it.

## Not verified

| What is not known | What shows it |
| --- | --- |
| The premise of the first risk | The trial in the first pull request that starts the workflow |
| The words that macOS shows for this package, whether the way through the settings is the one of the pages of Apple for a package too, and that it asks for the password of an administrator | A download of the first package with a browser, on a Mac with macOS in English or in Korean |
| That macOS asks for each permission once after the move from a build to a package, and not from one package to the next | The first and the second package on a Mac on which a build has permissions |
| How the package and the app behave on a Mac with an Intel processor and on macOS 14 and 15 | A person with such a Mac. No workflow has one |
| That `installer` prints the text of the refused macOS, and the pages of the installation show it | The function of the check is run for 13.7. The whole package was run on no such macOS |
| That a missing secret reaches the step as an empty value | The first release before the secrets are set, if there is one, or the documentation of GitHub |
| That GitHub refuses the job of another branch | The run of the throwaway branch that "What has to stand on GitHub" names |
| How long the job for macOS takes | The first run of the workflow |
