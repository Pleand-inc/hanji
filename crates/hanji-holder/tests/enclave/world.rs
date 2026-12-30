#![cfg(test)]

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::PathBuf;

use hanji_holder::enclave::Enclave;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-enclave-of-a-test");

#[cfg(unix)]
fn runs(number: &str) -> bool {
    use rustix::process::{Pid, test_kill_process};

    let process = Pid::from_raw(number.parse().unwrap()).unwrap();
    test_kill_process(process).is_ok()
}

#[cfg(windows)]
fn runs(number: &str) -> bool {
    let told = std::process::Command::new("tasklist")
        .args(["/NH", "/FI", &format!("PID eq {number}")])
        .output()
        .unwrap();
    assert!(told.status.success(), "{told:?}");
    String::from_utf8_lossy(&told.stdout).contains("program.exe")
}

pub struct Told {
    pub seconds: u32,
    pub status: &'static str,
    pub words: &'static str,
    pub answer: Vec<u8>,
}

pub struct Pretended {
    folder: PathBuf,
}

impl Pretended {
    pub fn that_does(told: &Told) -> Self {
        let number = getrandom::u64().unwrap();
        let folder = std::env::temp_dir().join(format!("hanji-enclave-{number:016x}"));
        fs::create_dir(&folder).unwrap();
        let pretended = Self { folder };
        fs::copy(PROGRAM, pretended.program()).unwrap();
        fs::write(pretended.beside("seconds"), told.seconds.to_string()).unwrap();
        fs::write(pretended.beside("status"), told.status).unwrap();
        fs::write(pretended.beside("words"), told.words).unwrap();
        fs::write(pretended.beside("answer"), &told.answer).unwrap();
        pretended
    }

    pub fn that_answers(answer: &[u8]) -> Self {
        Self::that_answers_after(0, answer)
    }

    pub fn that_answers_after(seconds: u32, answer: &[u8]) -> Self {
        Self::that_does(&Told {
            seconds,
            status: "0",
            words: "",
            answer: answer.to_vec(),
        })
    }

    fn program(&self) -> PathBuf {
        self.folder.join(format!("program{EXE_SUFFIX}"))
    }

    fn beside(&self, name: &str) -> PathBuf {
        self.program().with_extension(name)
    }

    pub fn enclave(&self) -> Enclave {
        Enclave::reached_by(self.program())
    }

    pub fn request(&self) -> Vec<u8> {
        fs::read(self.beside("request")).unwrap()
    }

    pub fn was_started(&self) -> bool {
        self.beside("process").exists()
    }

    pub fn is_running(&self) -> bool {
        let number = fs::read_to_string(self.beside("process")).unwrap();
        runs(&number)
    }
}

impl Drop for Pretended {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.folder).unwrap();
    }
}
