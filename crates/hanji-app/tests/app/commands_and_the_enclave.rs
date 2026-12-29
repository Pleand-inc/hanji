#![cfg(test)]

use std::env::temp_dir;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{self, Command, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const ENCLAVE_THAT_NOTES_EACH_CALL: &str = "#!/bin/sh\necho called >> \"$0.calls\"\n";
const MAY_BE_RUN: u32 = 0o755;

fn puts_the_enclave(program: &Path) {
    fs::write(program, ENCLAVE_THAT_NOTES_EACH_CALL).unwrap();
    fs::set_permissions(program, fs::Permissions::from_mode(MAY_BE_RUN)).unwrap();
}

#[test]
fn no_command_of_hanji_calls_the_enclave() {
    let folder = temp_dir().join(format!("hanji-app-commands-{}", process::id()));
    fs::create_dir_all(&folder).unwrap();
    let app = folder.join("hanji-app");
    fs::copy(PROGRAM, &app).unwrap();
    let enclave = folder.join("hanji-enclave");
    puts_the_enclave(&enclave);
    let calls = folder.join("hanji-enclave.calls");
    let written = folder.join("written");
    let commands: [&[&str]; 7] = [
        &["--version"],
        &["check"],
        &["draw", "--list"],
        &["names"],
        &["lines"],
        &["format"],
        &["write-default", written.to_str().unwrap()],
    ];
    for command in commands {
        let output = Command::new(&app)
            .args(command)
            .env("HOME", &folder)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let errors = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.code().is_some(), "{command:?}");
        assert!(!errors.contains("is no argument"), "{errors}");
        assert!(!calls.exists(), "{command:?}");
    }
    assert!(Command::new(&enclave).status().unwrap().success());
    assert!(calls.exists());
    fs::remove_dir_all(&folder).unwrap();
}
