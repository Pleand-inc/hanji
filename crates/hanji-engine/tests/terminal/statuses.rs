#![cfg(test)]

use hanji_engine::terminal::{BlockedOn, Status, StatusRecord, Terminal};

use crate::reading::after;

const WORDS_OF_THE_STATUSES: [(&str, Status); 5] = [
    ("idle", Status::Idle),
    ("working", Status::Working),
    ("done", Status::Done),
    ("blocked", Status::Blocked),
    ("error", Status::Error),
];

fn report(text: &str) -> String {
    format!("\x1B]7501;{text}\x1B\\")
}

fn after_reports(reports: &[&str]) -> Terminal {
    let text: String = reports.iter().map(|text| report(text)).collect();
    after((80, 24), &text)
}

fn main_record(terminal: &Terminal) -> &StatusRecord {
    terminal
        .status_records()
        .iter()
        .find(|record| record.id().is_none())
        .unwrap()
}

fn app_of(terminal: &Terminal, id: &str) -> Option<String> {
    terminal
        .status_records()
        .iter()
        .find(|record| record.id() == Some(id))
        .unwrap()
        .app()
        .map(ToOwned::to_owned)
}

fn statuses_of(terminal: &Terminal) -> Vec<(&str, Status)> {
    terminal
        .status_records()
        .iter()
        .map(|record| (record.id().unwrap_or("main"), record.status()))
        .collect()
}

fn ids_of(terminal: &Terminal) -> Vec<&str> {
    statuses_of(terminal)
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

fn counts_of(record: &StatusRecord) -> (u64, u64) {
    (
        record.count_at_the_last_report(),
        record.count_at_the_present_status(),
    )
}

fn one_in_each_status() -> Terminal {
    after_reports(&[
        "state=done",
        "state=error:id=a",
        "state=idle:id=b",
        "state=working:id=c",
        "state=blocked:id=d",
    ])
}

#[test]
fn an_agent_waits_for_a_permission() {
    let terminal = after_reports(&["state=blocked:kind=permission:app=claude-code:msg=7ZWc"]);
    let main = main_record(&terminal);
    assert_eq!(main.id(), None);
    assert_eq!(main.status(), Status::Blocked);
    assert_eq!(main.blocked_on(), Some(BlockedOn::Permission));
    assert_eq!(main.app(), Some("claude-code"));
    assert_eq!(main.message(), Some("한"));
    assert_eq!(main.title(), None);
    assert_eq!(main.progress(), None);
}

#[test]
fn each_kind_of_a_block_is_kept() {
    for (word, kind) in [
        ("permission", BlockedOn::Permission),
        ("question", BlockedOn::Question),
        ("auth", BlockedOn::Auth),
    ] {
        let terminal = after_reports(&[&format!("state=blocked:kind={word}")]);
        assert_eq!(main_record(&terminal).blocked_on(), Some(kind), "{word}");
    }
}

#[test]
fn what_the_next_report_leaves_out_is_gone() {
    let terminal = after_reports(&[
        "state=blocked:kind=permission:app=claude-code:msg=7ZWc:title=7ZWc:progress=4",
        "state=working",
    ]);
    let main = main_record(&terminal);
    assert_eq!(main.status(), Status::Working);
    assert_eq!(main.blocked_on(), None);
    assert_eq!(main.app(), None);
    assert_eq!(main.message(), None);
    assert_eq!(main.title(), None);
    assert_eq!(main.progress(), None);
}

#[test]
fn a_change_of_the_screen_leaves_the_records() {
    let working = report("state=working");
    for switched in ["\x1B[?1049h", "\x1B[?1049h\x1B[?1049l"] {
        let terminal = after((80, 24), &format!("{working}{switched}"));
        assert_eq!(statuses_of(&terminal), [("main", Status::Working)]);
    }
}

#[test]
fn each_status_is_kept_with_its_title_and_the_progress_where_it_has_one() {
    for (word, status) in WORDS_OF_THE_STATUSES {
        let terminal = after_reports(&[&format!("state={word}:title=7ZWc:progress=40")]);
        let main = main_record(&terminal);
        assert_eq!(main.status(), status);
        assert_eq!(main.title(), Some("한"));
        let has_a_progress = matches!(status, Status::Working | Status::Blocked);
        assert_eq!(main.progress(), has_a_progress.then_some(40), "{word}");
    }
}

#[test]
fn a_record_with_an_id_takes_the_place_of_the_one_with_the_same() {
    let terminal = after_reports(&["state=idle", "state=working:id=a", "state=done:id=a"]);
    assert_eq!(
        statuses_of(&terminal),
        [("main", Status::Idle), ("a", Status::Done)]
    );
}

#[test]
fn a_child_has_the_app_of_the_main_record() {
    let terminal = after_reports(&["state=working:app=claude-code", "state=blocked:id=task/1"]);
    assert_eq!(terminal.status_records().len(), 2);
    assert_eq!(app_of(&terminal, "task/1").as_deref(), Some("claude-code"));
}

#[test]
fn a_child_has_the_app_of_the_nearest_record_above_it() {
    let above = [
        "state=working:app=claude-code",
        "state=working:id=task:app=codex",
    ];
    let terminal = after_reports(&[above[0], above[1], "state=working:id=task/1"]);
    assert_eq!(app_of(&terminal, "task/1").as_deref(), Some("codex"));
    let neighbour = after_reports(&[above[0], above[1], "state=working:id=tasks"]);
    assert_eq!(app_of(&neighbour, "tasks").as_deref(), Some("claude-code"));
}

#[test]
fn a_child_follows_the_app_of_the_record_above_it() {
    let terminal = after_reports(&[
        "state=working:id=a/b",
        "state=working:id=a",
        "state=working:id=c:app=vim",
        "state=working:app=codex",
    ]);
    assert_eq!(app_of(&terminal, "a").as_deref(), Some("codex"));
    assert_eq!(app_of(&terminal, "a/b").as_deref(), Some("codex"));
    assert_eq!(app_of(&terminal, "c").as_deref(), Some("vim"));
}

#[test]
fn a_record_keeps_its_app_when_the_one_above_it_goes() {
    let mut terminal = after_reports(&["state=working:app=claude-code", "state=error:id=a"]);
    terminal.the_program_ended();
    assert_eq!(statuses_of(&terminal), [("a", Status::Error)]);
    assert_eq!(app_of(&terminal, "a").as_deref(), Some("claude-code"));
    terminal.take(report("state=working:app=codex").as_bytes());
    assert_eq!(app_of(&terminal, "a").as_deref(), Some("claude-code"));
}

#[test]
fn the_records_come_in_the_order_of_their_last_report() {
    let terminal = after_reports(&["state=working", "state=blocked:id=a", "state=blocked:id=b"]);
    assert_eq!(ids_of(&terminal), ["main", "a", "b"]);
    let counts: Vec<u64> = terminal
        .status_records()
        .iter()
        .map(StatusRecord::count_at_the_last_report)
        .collect();
    assert!(counts[0] < counts[1] && counts[1] < counts[2]);
}

#[test]
fn the_same_status_again_raises_the_count_of_the_report_alone() {
    let mut terminal = after_reports(&["state=done"]);
    let (last_report, status) = counts_of(main_record(&terminal));
    terminal.take(report("state=done:msg=7ZWc").as_bytes());
    let later = counts_of(main_record(&terminal));
    assert!(later.0 > last_report);
    assert_eq!(later.1, status);
}

#[test]
fn another_status_in_between_raises_the_count_of_the_status() {
    let mut terminal = after_reports(&["state=done"]);
    let (_, status) = counts_of(main_record(&terminal));
    let both = format!("{}{}", report("state=working"), report("state=done"));
    terminal.take(both.as_bytes());
    assert_eq!(main_record(&terminal).status(), Status::Done);
    assert!(counts_of(main_record(&terminal)).1 > status);
}

#[test]
fn a_dropped_report_is_not_counted() {
    let mut terminal = after_reports(&["state=working"]);
    let (last_report, _) = counts_of(main_record(&terminal));
    let both = format!("{}{}", report("state=paused"), report("state=working"));
    terminal.take(both.as_bytes());
    assert_eq!(counts_of(main_record(&terminal)).0, last_report + 1);
}

#[test]
fn a_report_that_clears_a_record_is_counted() {
    let mut terminal = after_reports(&["state=working", "state=working:id=a"]);
    let count_of_a = terminal
        .status_records()
        .iter()
        .find(|record| record.id() == Some("a"))
        .map(StatusRecord::count_at_the_last_report)
        .unwrap();
    let both = format!("{}{}", report("state=clear:id=a"), report("state=working"));
    terminal.take(both.as_bytes());
    assert_eq!(counts_of(main_record(&terminal)).0, count_of_a + 2);
}

#[test]
fn the_counts_go_on_after_a_full_reset() {
    let mut terminal = after_reports(&["state=done"]);
    let (last_report, status) = counts_of(main_record(&terminal));
    terminal.take(format!("\x1Bc{}", report("state=done")).as_bytes());
    let later = counts_of(main_record(&terminal));
    assert!(later.0 > last_report && later.1 > status);
}

#[test]
fn pairs_that_say_nothing_are_skipped() {
    let terminal =
        after_reports(&["state=idle:state=working:color=red:x:app=a!b:progress=101:kind=auth"]);
    let main = main_record(&terminal);
    assert_eq!(main.status(), Status::Working);
    assert_eq!(main.app(), None);
    assert_eq!(main.progress(), None);
    assert_eq!(main.blocked_on(), None);
}

#[test]
fn spaces_around_a_key_and_a_value_are_taken_off() {
    let terminal = after_reports(&["  state  =  working  : app = codex "]);
    let main = main_record(&terminal);
    assert_eq!(main.status(), Status::Working);
    assert_eq!(main.app(), Some("codex"));
}

#[test]
fn values_that_do_not_fit_count_as_not_given() {
    let done = after_reports(&["state=done:progress=50"]);
    assert_eq!(main_record(&done).progress(), None);
    let longest_app = "a".repeat(32);
    let blocked = after_reports(&[&format!("state=blocked:kind=other:app={longest_app}a")]);
    assert_eq!(main_record(&blocked).status(), Status::Blocked);
    assert_eq!(main_record(&blocked).blocked_on(), None);
    assert_eq!(main_record(&blocked).app(), None);
    let whole = after_reports(&[&format!("state=blocked:app={longest_app}")]);
    assert_eq!(main_record(&whole).app(), Some(longest_app.as_str()));
    for app in ["", "a/b", "a,b", "a=b"] {
        let terminal = after_reports(&[&format!("state=working:app={app}")]);
        assert_eq!(main_record(&terminal).app(), None, "{app}");
    }
}

#[test]
fn a_progress_is_a_number_from_0_to_100() {
    for (progress, kept) in [
        ("0", Some(0)),
        ("100", Some(100)),
        ("101", None),
        ("300", None),
        ("", None),
        ("-1", None),
        ("+1", None),
        ("4.5", None),
    ] {
        let terminal = after_reports(&[&format!("state=working:progress={progress}")]);
        assert_eq!(main_record(&terminal).progress(), kept, "{progress:?}");
    }
}

#[test]
fn a_faulty_report_leaves_the_records() {
    let long_part = "a".repeat(33);
    let long_id = vec!["a".repeat(25); 5].join("/");
    let long_message = "YWFh".repeat(684);
    let long_title = "YWFh".repeat(65);
    let many_parts = ["a"; 9].join("/");
    for faulty in [
        "msg=7ZWc",
        "state=paused",
        "state=",
        "state=done:id=",
        "state=done:id=a//b",
        "state=done:id=/a",
        "state=done:id=a/",
        "state=done:id=a,b",
        "state=done:id=a!b",
        "state=done:msg=7Z*Wc",
        "state=done:title=7Z*Wc",
        "state=done:id=a!b:id=a",
        "state=done:msg=7Z*Wc:msg=7ZWc",
        "state=done:title=7Z*Wc:title=7ZWc",
        "state=done:msg=7ZWcA",
        "state=done:title=7ZWcA",
        "state=done:msg=/w==",
        "state=done:msg=YQpi",
        "state=done:title=YQpi",
        "state=done:msg=woU=",
        "state=done:seventeenletters1=a",
        &format!("state=done:id={long_part}"),
        &format!("state=done:id={long_id}"),
        &format!("state=done:id={many_parts}"),
        &format!("state=done:msg={long_message}"),
        &format!("state=done:title={long_title}"),
    ] {
        let terminal = after_reports(&["state=working", faulty]);
        assert_eq!(
            statuses_of(&terminal),
            [("main", Status::Working)],
            "{faulty}"
        );
    }
}

#[test]
fn a_report_at_each_limit_is_taken() {
    let parts = ["a"; 8].join("/");
    let id = [
        "a".repeat(32),
        "b".repeat(32),
        "c".repeat(32),
        "d".repeat(29),
    ]
    .join("/");
    let message = "YWFh".repeat(683);
    let title = "YWFh".repeat(64);
    for taken in [
        "state=done:id=aZ09_.+-",
        "state=done:sixteen-letters1=a",
        &format!("state=done:id={parts}"),
        &format!("state=done:id={id}"),
        &format!("state=done:msg={message}"),
        &format!("state=done:title={title}"),
    ] {
        let terminal = after_reports(&[taken]);
        assert_eq!(terminal.status_records().len(), 1, "{taken}");
    }
}

#[test]
fn a_cleared_record_goes_with_those_below_it() {
    let four = ["", ":id=a", ":id=a/b", ":id=ab"].map(|id| report(&format!("state=done{id}")));
    let cleared = format!("{}{}", four.concat(), report("state=clear:id=a"));
    assert_eq!(ids_of(&after((80, 24), &cleared)), ["main", "ab"]);
    let all_cleared = format!("{}{}", four.concat(), report("state=clear"));
    assert!(after((80, 24), &all_cleared).status_records().is_empty());
}

#[test]
fn the_results_stay_when_the_program_ends() {
    let mut terminal = one_in_each_status();
    terminal.the_program_ended();
    assert_eq!(ids_of(&terminal), ["main", "a"]);
}

#[test]
fn the_results_stay_at_the_next_prompt() {
    let mut terminal = one_in_each_status();
    terminal.take(b"\x1B]133;A\x1B\\");
    assert_eq!(ids_of(&terminal), ["main", "a"]);
}

#[test]
fn a_killed_agent_that_was_working_has_no_record_at_the_next_prompt() {
    let killed = report("state=working");
    let marked = after((80, 24), &format!("{killed}\x1B]133;A\x1B\\$"));
    assert!(marked.status_records().is_empty());
    let unmarked = after((80, 24), &format!("{killed}$"));
    assert_eq!(statuses_of(&unmarked), [("main", Status::Working)]);
}

#[test]
fn a_soft_reset_leaves_the_records() {
    let terminal = after((80, 24), &format!("{}\x1B[!p", report("state=working")));
    assert_eq!(statuses_of(&terminal), [("main", Status::Working)]);
}

#[test]
fn a_sixty_fifth_record_takes_away_the_one_that_was_reported_longest_ago() {
    let reports: String = (1..=64)
        .map(|number| report(&format!("state=done:id=r{number}")))
        .collect();
    let again = report("state=done:id=r1");
    let full = after((80, 24), &format!("{reports}{again}"));
    assert_eq!(full.status_records().len(), 64);
    let terminal = after(
        (80, 24),
        &format!("{reports}{again}{}", report("state=done:id=new")),
    );
    let ids = ids_of(&terminal);
    assert_eq!(ids.len(), 64);
    assert!(ids.contains(&"r1") && ids.contains(&"r3") && ids.contains(&"new"));
    assert!(!ids.contains(&"r2"));
}
