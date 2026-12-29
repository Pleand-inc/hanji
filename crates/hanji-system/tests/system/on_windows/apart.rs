use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::process::Stdio;

use hanji_system::start_apart;

use super::console::wait_until;
use super::other_programs::{Copy, FILE, arguments_of, program};
use crate::room::Room;

#[test]
fn each_word_arrives_as_it_was_given() {
    let room = Room::for_the_test("words");
    let copy = Copy::of_this_program(&room, "of words");
    let given = [r"C:\two words\", r#"a \"quoted\" word"#, "%PATH%", "한글"];
    let own = arguments_of("keeps_its_words");
    let skipped = given.iter().flat_map(|word| ["--skip", word]);
    let words: Vec<&str> = own.iter().map(String::as_str).chain(skipped).collect();
    let words_of_the_system: Vec<&OsStr> = words.iter().map(OsStr::new).collect();
    start_apart(&copy.path, &words_of_the_system).unwrap();
    let kept = copy.path.with_extension("words");
    wait_until(|| kept.exists() && !copy.runs());
    let kept = fs::read_to_string(kept).unwrap();
    let arrived: Vec<&str> = kept.lines().skip(1).collect();
    assert_eq!(arrived, words);
}

#[test]
fn a_program_that_is_started_apart_outlives_the_one_that_started_it_and_holds_none_of_its_ends() {
    let room = Room::for_the_test("apart");
    let copy = Copy::of_this_program(&room, "apart");
    let mut starts_it = program("starts_a_copy_apart")
        .env(FILE, &copy.path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = String::new();
    let mut output = starts_it.stdout.take().unwrap();
    output.read_to_string(&mut said).unwrap();
    assert!(starts_it.wait().unwrap().success(), "{said}");
    assert!(copy.runs());
    copy.end();
}
