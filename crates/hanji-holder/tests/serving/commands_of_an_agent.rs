#![cfg(test)]

use std::fs::{self, File};
use std::os::unix::net::UnixListener;
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::programs::Person;
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::Tab;

use crate::newer::{a_new_version_takes_over, world_started_from_a_copy_in_its_place};
use crate::viewer::{PLACE_OF_A_NEW_TAB, Viewer};
use crate::world::World;

pub const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-holder");
pub const ASKED: &str = "로그인 고치기";
pub const PLACE: &str = "fix-login";

const LONGEST_COMMAND: Duration = Duration::from_secs(10);
const BYTES_OF_MORE_THAN_A_MESSAGE: usize = 2 * 1024 * 1024;
const PROGRAM_OF_THE_TAB: &str = "sh";
const BOTH_TEXTS: &str = r#"{"asked": "로그인 고치기", "place": "fix-login"}"#;
const A_PROMPT: &str = r#"{"session_id": "s1", "cwd": "/work/fix-login", "hook_event_name": "UserPromptSubmit", "prompt": "로그인을 고쳐 줘"}"#;
const EACH_COMMAND_WITH_ITS_INPUT: [(&str, &str); 2] = [("report", A_PROMPT), ("tell", BOTH_TEXTS)];

struct Told {
    viewer: Viewer,
    tab: TabNumber,
    world: World,
}

pub fn opens_with_its_secret_in(world: &World, viewer: &mut Viewer, file: &str) -> TabNumber {
    let lines = format!("echo $HANJI_AGENT_SECRET > {}; exec cat", world.path(file));
    let tab = viewer.opens_lines(&lines);
    world.secret_in(file);
    tab.number
}

fn command_in(world: &World, (asked, input): (&str, &str), secret: Option<&str>) -> Command {
    let file = world.path(&format!("input-of-{asked}"));
    fs::write(&file, input).unwrap();
    let mut command = Command::new(PROGRAM);
    command
        .args([asked, "--folder"])
        .arg(&world.plan.folder)
        .env_remove("HANJI_AGENT_SECRET")
        .stdin(File::open(file).unwrap());
    if let Some(secret) = secret {
        command.env("HANJI_AGENT_SECRET", secret);
    }
    command
}

fn runs(world: &World, command: (&str, &str), secret: Option<&str>) -> Output {
    command_in(world, command, secret).output().unwrap()
}

fn report_from(folder: &str) -> String {
    format!(r#"{{"session_id": "s1", "cwd": "{folder}", "prompt": "로그인을 고쳐 줘"}}"#)
}

fn is_silent_and_succeeds(output: &Output) {
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{errors}");
    assert_eq!(output.stdout, b"");
}

fn fails_with_one_sentence_that_holds(why: &str, output: &Output) {
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{errors}");
    assert_eq!(output.stdout, b"", "{why}");
    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert!(errors.contains(why), "{errors}");
    assert!(!errors.contains("made up"), "{errors}");
}

fn string_of(letter: &str) -> String {
    letter.repeat(BYTES_OF_MORE_THAN_A_MESSAGE)
}

impl Told {
    fn nothing(name: &str) -> Self {
        let world = World::named(name);
        let mut viewer = world.viewer();
        let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
        Self { viewer, tab, world }
    }

    fn both_texts(name: &str) -> Self {
        let mut told = Self::nothing(name);
        told.world.agent_tells("secret", (Some(ASKED), Some(PLACE)));
        told.viewer.until_the_texts_are(told.tab, [ASKED, PLACE]);
        told
    }

    fn a_prompt_from_the_shop(name: &str) -> Self {
        let mut told = Self::nothing(name);
        let prompt = r#"{"session_id": "s0", "cwd": "/work/shop", "prompt": "결제를 고쳐 줘"}"#;
        told.agent_runs(("report", prompt));
        told.until_the_texts_are(["결제를 고쳐 줘", "shop"]);
        told
    }

    fn agent_reports_with(&self, words: &[&str], input: &str) -> Output {
        let secret = self.world.secret_in("secret");
        let mut command = command_in(&self.world, ("report", input), Some(&secret));
        command.args(words).output().unwrap()
    }

    fn agent_reports_from(&self, folder: &str, home: &str) {
        let output = self.agent_reports_with(&["--home", home], &report_from(folder));
        is_silent_and_succeeds(&output);
    }

    fn agent_runs(&self, command: (&str, &str)) {
        let secret = self.world.secret_in("secret");
        is_silent_and_succeeds(&runs(&self.world, command, Some(&secret)));
    }

    fn until_the_texts_are(&mut self, name_and_place: [&str; 2]) {
        self.viewer.until_the_texts_are(self.tab, name_and_place);
    }

    fn wait_for_the_session(&self, session: &str) {
        let kept = format!("\"session\": \"{session}\"");
        self.world.wait_for_the_file("held/records.json", &kept);
    }

    fn still_has(&mut self, name_and_place: [&str; 2]) {
        self.viewer.ping();
        let Tab { name, place, .. } = self.viewer.tab(self.tab);
        assert_eq!([name, place], name_and_place);
    }
}

#[test]
fn a_hook_tells_both_texts() {
    let mut told = Told::nothing("tells-both");
    told.agent_runs(("tell", BOTH_TEXTS));
    told.until_the_texts_are([ASKED, PLACE]);
}

#[test]
fn a_telling_leaves_the_text_that_its_input_lacks_and_ignores_other_names() {
    let mut told = Told::both_texts("tells-one");
    told.agent_runs(("tell", r#"{"place": "shop", "note": "a"}"#));
    told.until_the_texts_are([ASKED, "shop"]);
}

#[test]
fn a_telling_whose_input_names_no_text_succeeds_and_changes_none() {
    let mut told = Told::both_texts("tells-none");
    told.agent_runs(("tell", "{}"));
    told.still_has([ASKED, PLACE]);
}

#[test]
fn a_telling_of_something_else_fails_and_changes_no_text() {
    let mut told = Told::both_texts("something-else");
    let secret = told.world.secret_in("secret");
    for input in [
        "",
        "로그인",
        r#"["a"]"#,
        r#"["a", "b"]"#,
        r#"{"asked": 3}"#,
        r#"{"asked": null}"#,
        r#"{"asked": "a", "place": ["b"]}"#,
    ] {
        let output = runs(&told.world, ("tell", input), Some(&secret));
        fails_with_one_sentence_that_holds("the input holds no texts", &output);
        told.still_has([ASKED, PLACE]);
    }
}

#[test]
fn a_telling_without_a_secret_or_with_that_of_no_agent_fails_and_changes_no_text() {
    let mut told = Told::both_texts("no-secret");
    for (secret, why) in [
        (None, "HANJI_AGENT_SECRET is not set"),
        (Some("made up"), "tell-refused"),
    ] {
        let other = r#"{"asked": "결제 고치기", "place": "payment"}"#;
        let output = runs(&told.world, ("tell", other), secret);
        fails_with_one_sentence_that_holds(why, &output);
        told.still_has([ASKED, PLACE]);
    }
}

#[test]
fn the_input_of_a_hook_for_a_prompt_gives_the_session_and_both_texts() {
    let mut told = Told::nothing("hook-for-a-prompt");
    told.agent_runs(("report", A_PROMPT));
    told.until_the_texts_are(["로그인을 고쳐 줘", PLACE]);
    told.wait_for_the_session("s1");
}

#[test]
fn the_input_of_a_hook_for_the_start_of_a_session_leaves_the_texts() {
    let mut told = Told::nothing("hook-for-a-session");
    told.agent_runs(("report", A_PROMPT));
    told.until_the_texts_are(["로그인을 고쳐 줘", PLACE]);
    let start = r#"{"session_id": "s2", "cwd": "/work/shop", "hook_event_name": "SessionStart"}"#;
    told.agent_runs(("report", start));
    told.wait_for_the_session("s2");
    told.still_has(["로그인을 고쳐 줘", PLACE]);
}

#[test]
fn a_prompt_without_a_folder_leaves_the_place_text() {
    let mut told = Told::nothing("no-folder");
    told.agent_runs(("report", A_PROMPT));
    let without_a_folder = r#"{"session_id": "s2", "prompt": "결제를 고쳐 줘"}"#;
    told.agent_runs(("report", without_a_folder));
    told.until_the_texts_are(["결제를 고쳐 줘", PLACE]);
}

#[test]
fn a_prompt_that_is_longer_than_a_message_is_reported() {
    let mut told = Told::nothing("long-prompt");
    let prompt = string_of("a");
    let input = format!(r#"{{"session_id": "s1", "prompt": "{prompt}"}}"#);
    told.agent_runs(("report", &input));
    told.until_the_texts_are([&"a".repeat(80), PLACE_OF_A_NEW_TAB]);
    told.wait_for_the_session("s1");
}

#[test]
fn told_texts_that_are_longer_than_a_message_are_told() {
    let mut told = Told::nothing("long-texts");
    let (asked, place) = (string_of("a"), string_of("b"));
    let input = format!(r#"{{"asked": "{asked}", "place": "{place}"}}"#);
    told.agent_runs(("tell", &input));
    told.until_the_texts_are([&"a".repeat(80), &"b".repeat(80)]);
}

#[test]
fn a_folder_that_is_longer_than_a_message_is_reported() {
    let mut told = Told::nothing("long-folder");
    let folder = format!("/{}/{}", string_of("a"), "c".repeat(200));
    let input =
        format!(r#"{{"session_id": "s1", "prompt": "로그인을 고쳐 줘", "cwd": "{folder}"}}"#);
    told.agent_runs(("report", &input));
    told.until_the_texts_are(["로그인을 고쳐 줘", &"c".repeat(80)]);
}

#[test]
fn a_report_from_the_home_folder_that_is_named_empties_the_place_text() {
    let mut told = Told::a_prompt_from_the_shop("named-home");
    told.agent_reports_from("/home/person", "/home/person");
    told.until_the_texts_are(["로그인을 고쳐 줘", ""]);
}

#[test]
fn a_separator_at_the_end_of_the_named_home_folder_makes_no_difference() {
    let mut told = Told::a_prompt_from_the_shop("named-home-with-a-separator");
    told.agent_reports_from("/home/person", "/home/person/");
    told.until_the_texts_are(["로그인을 고쳐 줘", ""]);
}

#[test]
fn a_report_from_below_the_named_home_folder_gives_the_last_part() {
    let mut told = Told::nothing("below-the-named-home");
    told.agent_reports_from("/home/person/work/fix-login", "/home/person");
    told.until_the_texts_are(["로그인을 고쳐 줘", PLACE]);
}

#[test]
fn the_home_folder_of_the_computer_empties_the_place_text_beside_a_named_one() {
    let mut told = Told::a_prompt_from_the_shop("home-of-the-computer");
    let home = Person::of_the_user_database().unwrap().home;
    told.agent_reports_from(home.to_str().unwrap(), "/home/person");
    told.until_the_texts_are(["로그인을 고쳐 줘", ""]);
}

#[test]
fn an_empty_home_folder_changes_nothing_of_a_report() {
    let mut told = Told::nothing("empty-home");
    told.agent_reports_from("/work/fix-login", "");
    told.until_the_texts_are(["로그인을 고쳐 줘", PLACE]);
}

#[test]
fn a_report_whose_last_word_is_the_option_of_the_home_folder_reports_nothing() {
    let mut told = Told::nothing("no-word-after-home");
    let before = r#"{"session_id": "s0", "cwd": "/work/fix-login", "prompt": "로그인을 고쳐 줘"}"#;
    told.agent_runs(("report", before));
    told.until_the_texts_are(["로그인을 고쳐 줘", PLACE]);
    told.wait_for_the_session("s0");
    let input = r#"{"session_id": "s1", "cwd": "/work/shop", "prompt": "결제를 고쳐 줘"}"#;

    let output = told.agent_reports_with(&["--home"], input);

    fails_with_one_sentence_that_holds("--home names no folder", &output);
    told.still_has(["로그인을 고쳐 줘", PLACE]);
    told.wait_for_the_session("s0");
    let sent = told.world.sends_a_text("s1", "a");
    assert_eq!(sent, Outcome::Refused(Refusal::SessionUnknown));
}

#[test]
fn a_telling_refuses_the_option_of_the_home_folder() {
    let mut told = Told::both_texts("telling-with-a-home");
    let secret = told.world.secret_in("secret");
    let telling = ("tell", r#"{"place": "shop"}"#);
    let mut command = command_in(&told.world, telling, Some(&secret));

    let output = command.args(["--home", "/home/person"]).output().unwrap();

    fails_with_one_sentence_that_holds("--home is no word", &output);
    told.still_has([ASKED, PLACE]);
}

#[test]
fn each_command_that_fails_says_nothing_to_its_agent() {
    let world = World::named("fails-silently");
    for (word, input) in EACH_COMMAND_WITH_ITS_INPUT {
        for (input, secret, why) in [
            ("no JSON", Some("made up"), "the input"),
            (input, None, "HANJI_AGENT_SECRET is not set"),
            (input, Some("made up"), "-refused"),
        ] {
            let output = runs(&world, (word, input), secret);
            fails_with_one_sentence_that_holds(why, &output);
        }
    }
}

#[test]
fn a_report_without_a_session_fails() {
    let world = World::named("no-session");
    for (input, why) in [
        ("", "the input names no session"),
        (r#"["s1", null, null]"#, "the input names no session"),
        (r#"{"source": "startup"}"#, "session_id"),
    ] {
        let output = runs(&world, ("report", input), Some("made up"));
        fails_with_one_sentence_that_holds(why, &output);
    }
}

#[test]
fn each_command_fails_while_no_holder_runs() {
    let world = World::planned("no-holder");
    for command in EACH_COMMAND_WITH_ITS_INPUT {
        let output = runs(&world, command, Some("made up"));
        fails_with_one_sentence_that_holds("the holder did not take it", &output);
    }
}

#[test]
fn each_command_ends_within_ten_seconds_when_the_holder_does_not_answer() {
    let world = World::planned("no-answer");
    fs::create_dir_all(&world.plan.folder).unwrap();
    let door = UnixListener::bind(world.socket()).unwrap();
    thread::spawn(move || door.incoming().collect::<Vec<_>>());
    thread::scope(|scope| {
        for command in EACH_COMMAND_WITH_ITS_INPUT {
            let world = &world;
            scope.spawn(move || {
                let began = Instant::now();
                let output = runs(world, command, Some("made up"));
                assert!(began.elapsed() < LONGEST_COMMAND);
                fails_with_one_sentence_that_holds("not done in time", &output);
            });
        }
    });
}

fn opens_a_program_that_tells_its_place(world: &World, viewer: &mut Viewer) -> Tab {
    let lines = format!(
        "read line
         echo '{{\"place\": \"fix-login\"}}' | \"$HANJI_HOLDER\" tell
         echo ended with $? > {}; exec cat",
        world.path("ended")
    );
    viewer.opens_lines(&lines)
}

#[test]
fn a_program_tells_by_the_variable_that_names_the_holder() {
    let world = World::named("by-the-variable");
    let mut viewer = world.viewer();
    let tab = opens_a_program_that_tells_its_place(&world, &mut viewer);
    viewer.types(tab.agent, "\n");
    world.wait_for_the_file("ended", "\n");
    assert_eq!(world.file("ended"), "ended with 0\n");
    viewer.until_the_texts_are(tab.number, [PROGRAM_OF_THE_TAB, PLACE]);
}

#[test]
fn a_program_of_before_a_handover_tells_the_new_version_by_the_same_variable() {
    let world = world_started_from_a_copy_in_its_place("variable-stays");
    let mut viewer = world.viewer();
    let tab = opens_a_program_that_tells_its_place(&world, &mut viewer);
    a_new_version_takes_over(&world);
    let mut later = world.viewer();
    later.types(tab.agent, "\n");
    world.wait_for_the_file("ended", "\n");
    assert_eq!(world.file("ended"), "ended with 0\n");
    later.until_the_texts_are(tab.number, [PROGRAM_OF_THE_TAB, PLACE]);
}
