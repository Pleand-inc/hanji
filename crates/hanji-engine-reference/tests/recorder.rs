#![cfg(test)]

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const RECORDER: &str = env!("CARGO_BIN_EXE_record");
const SHORTEST_LIFE_WITHOUT_A_SIGNAL: Duration = Duration::from_secs(20);

struct Recorded {
    output: String,
    recorder: Output,
}

impl Recorded {
    fn failure(&self) -> String {
        String::from_utf8_lossy(&self.recorder.stderr).into_owned()
    }

    fn last_screen(&self) -> Vec<String> {
        let shown = String::from_utf8_lossy(&self.recorder.stdout).into_owned();
        let screens = shown.strip_suffix('\x0C').unwrap();
        let last = screens.rsplit('\x0C').next().unwrap();
        last.lines().map(str::to_owned).collect()
    }
}

fn recorded(name: &str, program: &str, keys: &str) -> Recorded {
    let output = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.output"));
    if output.exists() {
        fs::remove_file(&output).unwrap();
    }
    let mut recorder = Command::new(RECORDER)
        .args(["40", "5"])
        .arg(&output)
        .args(["/bin/sh", "-c", program])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut keyboard = recorder.stdin.take().unwrap();
    keyboard.write_all(keys.as_bytes()).unwrap();
    drop(keyboard);
    Recorded {
        recorder: recorder.wait_with_output().unwrap(),
        output: fs::read_to_string(output).unwrap(),
    }
}

#[test]
fn a_program_reads_the_answer_to_its_query_and_its_output_is_kept_as_it_came() {
    let program = r"
        stty raw -echo
        printf '\033[?u'
        answer=$(dd bs=1 count=5 2>/dev/null | od -An -c)
        printf 'got'
        printf ' %s' $answer
    ";
    let recorded = recorded("query", program, "");
    assert_eq!(recorded.output, "\x1B[?ugot 033 [ ? 0 u");
    assert!(recorded.recorder.status.success());
}

#[test]
fn a_program_that_asks_for_a_color_gets_one() {
    let program = r"
        stty raw -echo
        printf '\033]11;?\033\\'
        dd bs=1 count=8 2>/dev/null | tail -c 6
    ";
    let recorded = recorded("color", program, "");
    assert_eq!(recorded.output, "\x1B]11;?\x1B\\11;rgb");
}

#[test]
fn the_program_reads_the_keys_in_a_terminal_of_its_own_with_the_size() {
    let program = "read line; echo \"got $line\"; stty size < /dev/tty";
    let recorded = recorded("keys", program, "apple\r");
    assert!(
        recorded.output.ends_with("got apple\r\n5 40\r\n"),
        "{}",
        recorded.output
    );
}

#[test]
fn each_screen_is_told_as_the_text_of_its_rows_with_a_form_feed_behind_it() {
    let recorded = recorded("screen", r"printf 'a\033[2;3H사과 1'", "");
    assert_eq!(recorded.last_screen(), ["a", "  사과 1", "", "", ""]);
}

#[test]
fn the_recorder_fails_with_the_program_and_keeps_its_output() {
    let recorded = recorded("failing", "printf apple; exit 3", "");
    assert_eq!(recorded.output, "apple");
    assert!(!recorded.recorder.status.success());
    assert!(
        recorded
            .failure()
            .contains("the program ended with exit status: 3"),
        "{}",
        recorded.failure()
    );
}

#[test]
fn a_program_that_goes_on_after_its_last_key_is_hung_up_and_then_killed() {
    let last_word = "trap 'printf bye; exit' HUP; for turn in $(seq 200); do sleep 0.1; done";
    let deaf = "trap '' HUP; for turn in $(seq 200); do sleep 0.1; done";
    for (name, program, end) in [("hung-up", last_word, "bye"), ("killed", deaf, "")] {
        let began = Instant::now();
        let recorded = recorded(name, program, "");
        assert!(began.elapsed() < SHORTEST_LIFE_WITHOUT_A_SIGNAL);
        assert!(recorded.output.ends_with(end), "{}", recorded.output);
        assert!(
            recorded.failure().contains("the program was stopped"),
            "{}",
            recorded.failure()
        );
    }
}

#[test]
fn words_that_name_no_size_no_file_or_no_program_are_refused() {
    let every_word = ["40", "5", "unwritten.output"];
    let not_understood = (0..=every_word.len())
        .map(|count| every_word[..count].to_vec())
        .chain([vec!["wide", "5", "unwritten.output", "/bin/sh"]]);
    for words in not_understood {
        let refused = Command::new(RECORDER).args(&words).output().unwrap();
        let told = String::from_utf8_lossy(&refused.stderr).into_owned();
        assert!(told.starts_with("record: usage: "), "{words:?}: {told}");
    }
}
