## MODIFIED Requirements

### Requirement: Permissions outlive a build

The four programs of the bundle are signed with a certificate of our own, which no authority issued, so that macOS does not ask again for a permission that the user gave. The certificate is the same for each build on one computer. The releases have one of their own, which is the same for each release. So a person who built hanji on their Mac and moves to a release is asked for each permission once more, and after that not again from release to release.

#### Scenario: The signatures of two builds

- **WHEN** the signatures of the four programs are read in two builds of one computer
- **THEN** the eight name the same certificate, whose issuer is its subject

#### Scenario: The second build

- **WHEN** the user allowed access to the Documents folder and to the microphone with one build, and the next build is installed and started
- **THEN** macOS asks for neither again

#### Scenario: The signatures of two releases

- **WHEN** the signatures of the four programs are read in the packages of two releases
- **THEN** the eight name the same certificate, whose issuer is its subject

#### Scenario: From a build of the person to the releases

- **GIVEN** a Mac on which the user allowed access to the Documents folder and to the microphone with a build that they made there
- **WHEN** the package of a release is installed and hanji uses both, and the package of the next release is installed and hanji uses both again
- **THEN** macOS asks for each of the two once after the first package, and for neither after the second

## ADDED Requirements

### Requirement: The bundle holds the licenses of the libraries that its programs link

The bundle holds the file `Contents/Resources/THIRD-PARTY-NOTICES.txt`. It names each library that `hanji-app` or `hanji-holder` links for one of the two processors, once for each version, and the standard library of Rust, each with the texts of its license. A library that only the tests, the build or a macro uses is not in it. `hanji` and `hanji-enclave` link no library but those of macOS, which the file does not name. When neither the package of a library nor the repository holds the text of its license, the build ends with an error that names the library and its version, and leaves the bundle from before in place.

#### Scenario: What the file names

- **WHEN** the bundle was built, and the libraries that `hanji-app` and `hanji-holder` link for `aarch64-apple-darwin` and for `x86_64-apple-darwin` are listed with `cargo tree`
- **THEN** the file names each library of the lists once with its version, the standard library of Rust, and nothing else, and under each name stands each text of a license that the package of that library holds

#### Scenario: The programs that link no library

- **WHEN** the libraries that `hanji` and `hanji-enclave` of the built bundle link are listed with `otool -L` for each of the two processors
- **THEN** each of them is a library of macOS, under `/usr/lib` or `/System/Library`

#### Scenario: A library whose package holds no text

- **WHEN** the package of a linked library holds no text of its license, and the repository keeps one for that version
- **THEN** the file holds the kept text under the name of the library

#### Scenario: Nobody has the text

- **WHEN** the package of a linked library holds no text of its license, and the repository keeps none for it or one for another version alone, each in turn, in a build into a folder that holds a bundle
- **THEN** the build ends with an error that names the library and its version, and the bundle from before is in place

#### Scenario: The file is covered by the signature

- **WHEN** a byte of the file in a finished bundle is changed
- **THEN** `codesign --verify --strict` refuses the bundle
