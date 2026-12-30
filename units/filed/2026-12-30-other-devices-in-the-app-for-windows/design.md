# Design: other devices in the app for Windows

## Context

On macOS the program `hanji-enclave` holds the keys of a computer in the Secure Enclave, and asks for a person with Touch ID or the password. The app and the holder start it once for each request and speak with it over its standard input and output. The app shows the list of computers, the pairing and the settings from its part `others`.

For Windows the app was built with a stand-in for that part, and the holder of a person got no program of the keys. The unit `other-devices-on-the-holder-for-windows` built the holder's side.

Windows 11 has a TPM, a chip that makes keys and signs with them, and Windows Hello, which asks for a person with a PIN, a face or a finger. hanji holds no `unsafe` code, so a call of Windows comes from a crate with a safe interface.

## Decisions

### The program of the keys on Windows answers the requests of macOS

`hanji-enclave.exe` is a crate of its own, `crates/hanji-enclave`. It reads the same requests and gives the same answers and exit statuses as the Swift program. Its public keys and signatures have the same form, ECDSA over P-256.

Reason: the app, the holder and every message between devices stay as they are, and a Mac checks a signature of a computer with Windows as it checks one of a Mac.

### The device key is a key of the TPM

The crate `keygu` 0.1.2 makes a P-256 key in the TPM and signs with it. hanji keeps the name of the key.

Reason: the key signs without a person, so that a computer is reached while nobody sits at it, and nothing but that TPM can use it.

A device key that was replaced stays in the store of Windows. `keygu` gives no call that takes one away, and an old key opens nothing after its device left its groups.

### The approval key comes back from a signature of Windows Hello

Windows Hello holds one key for each program and signs with it only after the person confirmed. That key is RSA, and the statements of hanji are signed with P-256. So `hanji-enclave.exe` draws 32 random bytes when the approval key is made and keeps them. Windows Hello signs them, and SHA-256 over a fixed text, a number and that signature gives the private part of the approval key. The number is 0, and higher only if a digest is no key of P-256. The program signs one statement and ends. It keeps the public part beside the 32 bytes and compares it at each signature, so that another key of Windows Hello is noticed before anything is signed.

Reason: no key that signs approvals lies anywhere, and each statement needs the person again. Two programs that people use do the same: Bitwarden (`apps/desktop/desktop_native/biometric/src/windows.rs`) and KeePassXC (`src/quickunlock/WindowsHello.cpp`).

What is weaker than on macOS: the private part is in the memory of a program of the user while one statement is signed. A program of the same user that has Windows Hello sign the 32 bytes, with a person who confirms it, gets the approval key for good. On macOS the key stays in the chip.

Rejected:

- A PIN of hanji in front of a key of the TPM. It is one more secret to remember, and wrong tries count for the lock of the whole TPM.
- A yes or no of Windows Hello before a key that signs alone. Each program of the user can use such a key without the question.
- A statement signed by the RSA key itself. Each device, a Mac with an older hanji among them, would have to learn a second kind of signature.

### The key of Windows Hello has one name and is made once

The key is called `hanji`. When it is there, it is used as it is.

Reason: Windows holds the key for the user and the program. A second folder of hanji uses it with other random bytes, and so has another approval key. Making the key anew would end the approval keys of both.

### Making an approval key may take as long as the person takes

On macOS a new key needs no person, and the app gives the program 10 seconds. On Windows the approval key needs one, so its making has no limit, as a signature with a question has none.

### The window of hanji says what Windows asks for

The question that asks for a signature takes no text. The app has the words of the question of macOS already, and shows them in a notice as long as it waits for the person.

Reason: the person confirms an act that a window names. A question for which hanji shows no notice is not one of hanji.

Rejected: the call `RequestSignAsync` with a text of the program. Windows 11 has it from version 24H2 on alone.

### The window program gives a question of Windows the front

Windows opens the question in a window of its own process, and can open it behind the window that has the keyboard, because the program of the keys has no window. The person then sees a hanji that waits for nothing. `hanji.exe` looks ten times a second for a window of the class `Credential Dialog Xaml Host` while the app asks, and gives each one the front once. It does so only while hanji is in front.

Reason: Windows lets only the program in front hand the front on, and that is `hanji.exe`. The app tells it when a question begins and ends, with two orders.

Rejected:

- The program of the keys brings the question forward. Windows refuses it to a program that is not in front.
- Each press in the window lets any program take the front. Another program could then take it.

### The holder writes the start at the sign-in

On macOS the app registers the holder as an item of the sign-in. On Windows the holder writes a value under the key `Run` of the user when the person opens the computer to other devices, and takes it away when they close it. The command is `hanji.exe --start-the-holder`, which starts the app without a console, and the app starts the holder as it does for a window.

Reason: only a computer that others may open needs the holder before its person opens hanji. The holder knows when that is so, also after a start in which it reads its saved trust.

Rejected:

- The installer writes it. It would start the holder for everybody, also for a person who opens nothing.
- A task of the task scheduler. It needs more settings and gives nothing more here.

A holder of another folder than the default one leaves the value alone, so that a test or a second hanji does not change the start of the person.

### Two real computers are shown by two sets of the programs

The app's tests of other devices on macOS use doubles that listen on sockets of files. On Windows one test takes their place: it starts two sets of `hanji-app.exe` and `hanji-holder.exe`, each with a folder and with keys of its own, and connects them by a code over the relay of this repository. The workflow makes a certificate for `localhost` and has its computer trust it.

Reason: the logic of the screens is one code for both systems, and the tests on macOS show it. What Windows adds is the connection of the parts, and the real programs show that.

The program of the keys is a double in that test, because a computer of GitHub has no TPM and no Windows Hello. The double runs the code of `hanji-enclave.exe` with keys in memory in the place of the TPM and of Windows Hello.

### An older holder is named with the way that ends it

The holder of 0.5.0 speaks the version 5 of the protocol, holds no keys on Windows and is not replaced by an update. The app takes the version 6 as the first one that reaches others on Windows, and tells the person to sign out of Windows beside an older one. Without that, 내 기기 만들기 would fail again and again with a text that asks to try once more.

Rejected: a handover to the new holder, as on macOS. It is a change of its own.

### A key that is gone is told apart from an act that was not confirmed

A reset of the PIN of Windows Hello deletes its keys, and a TPM that was cleared loses all of them. The program of the keys then ends with the status for a key that is not restored, both when Windows Hello holds no key of hanji and when it gives another one. The app names the button that makes new keys. The text for an act that was not confirmed asks to try again, which would never help.

The Swift program ends with the same status when the Secure Enclave does not take a key, so the text holds on macOS too.

## Limits

- No run used a real TPM or a real Windows Hello. That Windows Hello gives the same signature for the same bytes rests on the two programs named above. If it does not, nothing is signed, and the failure says so.
- Whether Windows asks again for two signatures one right after the other was not seen. The documents of Microsoft do not say it.
- That Windows opens the question behind the window, and that the class of its window is the one named above, comes from the source of KeePassXC and Bitwarden. The tests give a window of that class themselves.
- Two real computers over a real network were not connected. The test runs on one.
- The person can turn the start at the sign-in off in the settings of Windows. hanji does not notice it, and the computer is then not reached before its person opens hanji.
- Another program of the same person that asks Windows Hello while hanji asks gets the front as the question of hanji would, because Windows does not tell which program a question is for. The notice of hanji then stands beside a question that is not its own.
- Removing hanji leaves its keys in Windows and its place in the groups. The README says to remove the computer from the devices first.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Content | Does each text say what the person can do? | A computer without Windows Hello names the setting in which a PIN is made. A window without a relay names the file of Windows | `on_windows`: `others.rs` |
| Interaction | Does the person see what is going on? | While Windows asks, the window names the act and the device. The question comes in front | `on_windows`: `others.rs`. `hanji-window`: `questions_on_windows.rs` |
| Interaction | Can the person go back? | A question that was closed changes nothing. The start at the sign-in goes with the switch that made it | `hanji-enclave`: `approvals.rs`. `on_windows`: `others.rs` |
| Code | Is the responsibility of each function clear? | What calls Windows stands in `crates/hanji-enclave/src/windows`. What makes keys from it is written against a trait with two implementations, the computer and the double of the tests | A reading of the change |
| Architecture | Who owns each rule? | `remote` owns the rules of trust on both systems. `windows` holds what differs | A reading of the delta |
| Architecture | What is compatible? | No message changes. A holder of before that has no keys goes on without them | The tests of `joining` on macOS |
| Architecture | How far does a partial failure reach? | A question that nobody answers holds up the act alone, and the terminals go on. A start that cannot be written is logged | The tests of `trust` |

The level of the visual design is not touched: the notice, the list and the settings are the ones of macOS.

## Which test shows what

Each test runs on a computer of GitHub with Windows. Those of `hanji-enclave` named `approvals`, `device_keys` and `requests` run on macOS too.

| Scenario | Test |
| --- | --- |
| The programs of a build, The crates of the two programs | The step of the workflow that compares the commit of each program. `hanji-enclave`: `it_says_its_version` |
| The requests of the program of the keys | `hanji-enclave`: `each_request_is_read`, `it_refuses_other_words_and_what_is_no_request` |
| A start from the Explorer, A start with a key of the quick terminal, The first press | The tests that the main spec has for them |
| The program of the keys is started | A reading of `program_on_windows.rs` of the holder, which starts it without a console |
| The libraries of the three, The libraries of the console host | `on_windows`: `libraries.rs` |
| A push to develop | The steps of `.github/workflows/windows.yml` for a push |
| The icon in the programs of a build, Windows is asked for the icon of a file | `on_windows`: `icons.rs` |
| Two computers of a run | The step "Test the connection of two computers and the start at the sign-in" |
| The program of the keys in a run | `hanji-enclave`: `a_computer_without_windows_hello_says_so_and_makes_no_key`. `on_windows`: `a_computer_without_windows_hello_says_that_it_has_no_chip_for_the_keys` |
| A run whose tests fail | A reading of `.github/workflows/windows.yml`: the step that keeps the artifact runs only when each step before it passed |
| The first presses after an update | `on_windows`: `beside_a_holder_of_before_each_press_for_other_devices_says_to_sign_out` |
| Two computers of a person | `on_windows`: `a_code_connects_two_computers_and_a_terminal_of_the_one_is_used_at_the_other` |
| No relay is named | `on_windows`: `a_window_without_a_relay_names_the_file_for_it`. The settings show the same constant, and the tests of `joining` on macOS show its place there |
| Where a device key lies, The computer is set up anew | A reading of `tpm.rs` and of `keygu`. No run used a TPM |
| What the files hold | `hanji-enclave`: `each_approval_key_is_another_one`, and a reading of `wrapped.rs` |
| A device key signs | `hanji-enclave`: `a_device_key_signs_without_a_question`, with keys in memory |
| A key that the computer does not know | `hanji-enclave`: `a_key_that_this_computer_did_not_wrap_is_not_restored` |
| Two statements | `hanji-enclave`: `each_signature_of_an_approval_key_asks_the_person_again` |
| The person does not confirm | `hanji-enclave`: `nothing_is_signed_when_the_person_does_not_confirm` |
| The person closes the question | `hanji-enclave`: `no_approval_key_is_made_when_the_person_does_not_confirm`. The text is read in `others.rs` |
| The person takes longer than ten seconds | `hanji-holder`: `a_person_may_take_longer_than_that_until_an_approval_key_is_made`. The app sets no time for it, which is a reading |
| The count of the questions | A reading of `hello.rs`. No run used Windows Hello |
| An act with a key that is gone | `joining`: `an_act_with_keys_that_are_gone_says_to_set_the_computer_up_anew`, on macOS |
| Windows Hello gives another signature | `hanji-enclave`: `an_approval_key_does_not_sign_for_another_person`. That Windows Hello holds no key is a reading of `hello.rs` |
| Windows Hello is not set up | `on_windows`: `a_computer_without_windows_hello_says_that_it_has_no_chip_for_the_keys`. `hanji-enclave`: `a_computer_without_windows_hello_says_so_and_makes_no_key`. A computer with Windows Hello and without a TPM is a reading of `tpm.rs` |
| The person makes the first group | `on_windows`: each test of `others.rs` that makes the devices of the person |
| The person turns 다른 기기에서 열기 on, The person opens the computer and closes it again | `on_windows`: `a_computer_that_is_open_to_other_devices_starts_its_holder_at_the_sign_in` |
| A question opens behind the window, The person goes back to hanji, A question of another program | `hanji-window`: `questions_on_windows.rs`, with a window of the test in the place of Windows Hello |
| Windows starts the holder | `on_windows`: `the_start_at_the_sign_in_starts_the_holder_of_the_person_once_and_opens_no_window` |
| The person works in another program, Two questions one after the other | A reading of `questions.rs` of the window program |
| A value of another program | `hanji-system`: `a_start_of_another_program_is_not_taken_away` |
| The value is gone or names another folder | `hanji-system`: `a_start_that_is_wanted_is_written_with_its_program_and_its_words`, `a_start_of_another_program_is_replaced`. That the holder asks for it at its start is a reading of `setting_up.rs` |
| The computer is closed without a press, Windows refuses the change | A reading of `awake.rs` of the holder: one function takes each change of 다른 기기에서 열기 |
| The person turned the start off in the settings of Windows | A reading of `start_at_the_sign_in.rs`: it writes the one value |
| A holder of a named folder | `on_windows`: `a_holder_of_a_named_folder_leaves_the_start_at_the_sign_in_as_it_is` |
| The scenarios of `installer-for-windows` | `on_windows`: the tests of `installer`. That hanji is the same device after it was installed again is a reading: its folder and its keys stay |
| The scenarios of `releases` | A reading of `.github/workflows/release.yml`. The next release is its first run with four programs |

## Domains

Read: `rust`, `tpm`. Written: none.

## Scenario review

One run searched the 22 requirements of the delta and their 58 scenarios. It returned 99 clauses, 35 of them not shown (16 without a scenario and 19 in part), and 12 behaviors that every scenario let through.

Ended: 2026-12-30T05:34:38Z

Cut:

- Split, "A computer with Windows opens other devices and is opened by them": the file that a text names is a behavior of its own, "The app on Windows names the file of Windows for a relay".
- Split, "The approval key on Windows comes from Windows Hello each time": that the making asks the person is a behavior of its own, "Making an approval key on Windows asks the person".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `hanji-enclave.exe` answers the requests of macOS and is a program of its own | — | The requests of the program of the keys |
| The target of the build | — | The programs of a build |
| The program of the keys opens a console window | None of the four programs opens a console window | The program of the keys is started |
| The certificate and the relay of the run | — | Two computers of a run |
| A run passes although the real program of the keys can make no key | A program with keys in memory stands in the place of `hanji-enclave.exe` | The program of the keys in a run |
| Every step before the artifact | — | A run whose tests fail |
| The program of the keys of the own folder, the relay of the configuration | — | Two computers of a person |
| After an update the setting up fails without a way out | Beside such a holder each press says to sign out of Windows | The first presses after an update |
| The settings name the file of Windows too | — | No relay is named |
| The device key lies in the TPM, and a replaced one stays there | — | Where a device key lies, The computer is set up anew |
| No file holds the approval key, and the 32 bytes are drawn anew | — | What the files hold |
| The program signs once and ends | — | Two statements |
| After a new PIN of Windows Hello each act fails and nothing names a way back | The app says that the keys can be used no more, and to set the computer up anew | An act with a key that is gone, in `remote` |
| Another program has Windows Hello sign the 32 bytes | None. The requirement names it as what is weaker than on macOS | — |
| The person closes the question while the keys are made, and the app names a missing Windows Hello | — | The person closes the question |
| The person takes longer than ten seconds | The app and the holder wait as long as the person takes | The person takes longer than ten seconds |
| The person is asked twice for the first key | — | The count of the questions |
| A computer without a TPM | — | Windows Hello is not set up |
| The words while the keys are made | — | The person makes the first group |
| Another program is in front, a second question | — | The person works in another program, Two questions one after the other |
| A question of another program gets the front while the app asks | None. The requirement names it, because Windows does not tell whose question it is | — |
| The start is refused, is gone, or names another folder, and the computer is closed without a press | — | Windows refuses the change, The value is gone or names another folder, The computer is closed without a press, A holder of a named folder |
| The person turned the start off in the settings of Windows, and hanji does not say it | None. The requirement names it | The person turned the start off in the settings of Windows |
| An update takes the start away | A start at the sign-in that the holder wrote stays | A computer that is open to other devices is updated |
| The uninstaller takes a start of another folder away | None. The requirement names it, and that holder writes it again | — |
| The keys and the place in the groups stay after hanji was removed | None. The requirement names it, and the README says what to do before | hanji is installed again on a computer of a group |
| A change of a program alone, the place of the files of the installer | — | A run for a change of the installer |
| A program that prints another version | — | A program that is not one of the release |

Five requirements of the main specs that the delta did not hold spoke of three programs or of seven files. They are modified too: "hanji opens one window on Windows", "hanji has an entry in the start menu", "An installer replaces the installed version in its folder", "An installation ends no program of hanji" and "A file that cannot be moved leaves the installed version whole".

Asked: none. The behaviors that nothing written answered are details of what hanji already promises on macOS, or limits of Windows. Each is named in its requirement and among the limits above.

Dropped:

- An organisation, the removal of a device, the letting in of one, an administrator and a cut, under "A computer with Windows opens other devices and is opened by them": the scenarios of `remote` show them, and the requirement says that the two programs do what that spec says.
- The words of each other act, under "The window of hanji names what Windows Hello asks for": the scenarios of `remote` show them for the question of macOS, and one function gives them to the question and to the notice.
- "What differs is in the requirements of this spec that name it": the sentence was taken out. It named no behavior.

Not searched: what the review added.
