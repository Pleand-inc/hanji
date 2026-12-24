#![cfg(test)]

use hanji_lisp::{Content, Kind, Reading};

use crate::host::{App, KIBIBYTE, MEBIBYTE, language, load, read, with_command};

const MAKES_TEXT: &str = "(define (mebibytes n)
  (let grow ((text \"0123456789abcdef\") (left 16))
    (if (= left 0)
        (let again ((n n)) (if (= n 0) 'made (begin (string-append text \"\") (again (- n 1)))))
        (grow (string-append text text) (- left 1)))))";

#[test]
fn a_recursion_without_end_ends_at_the_limit_of_depth() {
    let mut app = with_command("(define (f) (+ 1 (f)))", "(f)");

    let ended = app.run("run");

    assert_eq!(ended.spent.deepest, 10_000);
    let failure = ended.failure();
    assert_eq!(failure.kind, Kind::LimitDepth);
    assert!(failure.message.contains("10,000"), "{failure}");
}

#[test]
fn a_recursion_over_a_long_list_gives_its_result() {
    let mut app = with_command(
        "(define (sum items) (if (null? items) 0 (+ (car items) (sum (cdr items)))))",
        "(sum (iota 9000))",
    );

    assert_eq!(app.run("run").shown(), "40495500");
}

#[test]
fn ten_thousand_calls_wait_for_each_other_and_one_more_does_not() {
    let mut app = App::of(
        "(define (f n) (if (= n 0) 0 (+ 1 (f (- n 1)))))
         (define-command 'at (lambda () (f 10000)))
         (define-command 'past (lambda () (f 10001)))",
    );

    assert_eq!(app.run("at").shown(), "10000");
    assert_eq!(app.run("past").failure().kind, Kind::LimitDepth);
}

#[test]
fn a_call_of_map_is_one_of_the_ten_thousand_calls_of_each_element() {
    let mut app = App::of(
        "(define (f n) (if (= n 0) 0 (+ 1 (f (- n 1)))))
         (define-command 'at (lambda () (map f '(9999 9999 9999))))
         (define-command 'past (lambda () (map f '(10000))))",
    );

    assert_eq!(app.run("at").shown(), "(9999 9999 9999)");
    assert_eq!(app.run("past").failure().kind, Kind::LimitDepth);
}

#[test]
fn a_call_of_fold_and_of_sort_is_one_of_the_ten_thousand_calls_of_each_element() {
    let mut app = App::of(
        "(define (grow n made) (if (= n 0) made (+ 1 (grow (- n 1) made))))
         (define (before a b) (if (= a 0) #f (not (before (- a 1) b))))
         (define-command 'fold-at (lambda () (fold grow 0 '(9999 9999 9999))))
         (define-command 'fold-past (lambda () (fold grow 0 '(10000 10000))))
         (define-command 'sort-at (lambda () (sort '(9999 9999 9999) before)))
         (define-command 'sort-past (lambda () (sort '(10000 10000) before)))",
    );

    assert_eq!(app.run("fold-at").shown(), "29997");
    assert_eq!(app.run("fold-past").failure().kind, Kind::LimitDepth);
    assert_eq!(app.run("sort-at").shown(), "(9999 9999 9999)");
    assert_eq!(app.run("sort-past").failure().kind, Kind::LimitDepth);
}

#[test]
fn a_call_that_ended_gives_its_depth_back() {
    let mut app = with_command(
        "(define (f n) (if (= n 0) 0 (+ 1 (f (- n 1)))))",
        "(list (f 6000) (f 6000) (length (map f '(4000 4000 4000))) (length (sort (iota 3) (lambda (a b) (f 5000) (< a b)))))",
    );

    assert_eq!(app.run("run").shown(), "(6000 6000 3 3)");
}

#[test]
fn a_string_that_doubles_ends_at_the_limit_of_memory_before_it_is_made() {
    let mut app = with_command(
        "",
        "(let loop ((text \"0123456789\")) (loop (string-append text text)))",
    );

    let ended = app.run("run");

    assert!(ended.spent.bytes <= 16 * MEBIBYTE);
    let failure = ended.failure();
    assert_eq!(failure.kind, Kind::LimitMemory);
    assert!(failure.message.contains("16,777,216 bytes"), "{failure}");
}

#[test]
fn values_that_nothing_uses_any_more_count() {
    let mut app = with_command(MAKES_TEXT, "(mebibytes 20)");

    assert_eq!(app.run("run").failure().kind, Kind::LimitMemory);
}

#[test]
fn loading_and_building_have_limits_of_their_own() {
    let loading = read(&[("init.scm", &format!("{MAKES_TEXT} (mebibytes 20)"))]).unwrap();
    let loaded = load(loading, crate::host::Host::default());
    let mut app = with_command(
        &format!("{MAKES_TEXT} (define-part :window (lambda (view) (mebibytes 5)))"),
        "1",
    );

    assert_eq!(loaded.ended.failure().kind, Kind::LimitMemory);
    let failure = app.build(":window").failure();
    assert_eq!(failure.kind, Kind::LimitMemory);
    assert!(failure.message.contains("4,194,304 bytes"), "{failure}");
}

#[test]
fn values_below_the_limits_are_made() {
    let mut app = with_command(
        &format!(
            "{MAKES_TEXT} (mebibytes 10)
             (define-part :window (lambda (view) (let loop ((n 0)) (if (= n 16) 'made (begin (string-append half half) (loop (+ n 1)))))))
             (define half (let grow ((text \"0123456789abcdef\") (left 12)) (if (= left 0) text (grow (string-append text text) (- left 1)))))"
        ),
        "(mebibytes 10)",
    );

    let run = app.run("run");
    let built = app.build(":window");

    assert!(run.spent.bytes > 12 * MEBIBYTE, "{}", run.spent.bytes);
    assert_eq!(run.shown(), "made");
    assert!(built.spent.bytes > 2 * MEBIBYTE, "{}", built.spent.bytes);
    assert_eq!(built.shown(), "made");
}

#[test]
fn calls_that_wait_are_counted_in_bytes() {
    let mut app = App::of(
        "(define (f n) (if (= n 0) 0 (+ 1 (f (- n 1)))))
         (define (g n) (if (= n 0) 0 (g (- n 1))))
         (define-command 'waiting (lambda () (f 9000)))
         (define-command 'ended (lambda () (g 9000)))
         (define-command 'few (lambda () (f 10)))",
    );

    let waiting = app.run("waiting").spent.bytes;

    assert!(waiting > app.run("ended").spent.bytes);
    assert!(waiting > app.run("few").spent.bytes);
}

#[test]
fn a_command_that_passed_its_limit_has_its_whole_limit_again() {
    let mut app = App::of(&format!(
        "{MAKES_TEXT} (define-command 'run (lambda (n) (mebibytes n)))"
    ));
    let count = |count| vec![hanji_lisp::Data::Integer(count)];

    assert_eq!(
        app.run_with("run", count(20)).failure().kind,
        Kind::LimitMemory
    );
    assert_eq!(app.run_with("run", count(1)).shown(), "made");
}

#[test]
fn a_command_that_runs_again_counts_the_same_and_leaves_the_configuration_as_it_was() {
    let mut app = App::of(
        "(define names '(\"b\" \"a\"))
         (define-command 'run (lambda () (table :new-name (sort names string<?)) (string-length (string-join names \"-\"))))
         (define-command 'fail (lambda () (error \"no tab\" (reverse names))))
         (define-command 'names (lambda () names))",
    );
    let first = app.run("run").spent;
    let size_of_the_configuration = format!("{:?}", app.configuration).len();

    for _time in 0..1_000 {
        assert_eq!(app.run("run").spent, first);
        assert_eq!(app.run("fail").failure().kind, Kind::Raised);
    }

    assert_eq!(
        format!("{:?}", app.configuration).len(),
        size_of_the_configuration
    );
    assert_eq!(app.run("names").shown(), "(\"b\" \"a\")");
}

#[test]
fn forms_nest_256_deep_and_no_deeper() {
    let nested = |depth: usize| {
        format!(
            "(define a (quote {}1{}))",
            "(".repeat(depth),
            ")".repeat(depth)
        )
    };
    let at_the_limit = nested(254);
    assert!(read(&[("init.scm", &at_the_limit)]).is_ok());

    let failures = read(&[("init.scm", &nested(255))]).unwrap_err();

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.column, 18 + 254);
    assert!(failures[0].message.contains("256"), "{}", failures[0]);
}

#[test]
fn a_file_of_one_long_row_is_read_and_dropped_on_a_small_stack() {
    let numbers = "1234 ".repeat(200_000);
    let text =
        format!("(define numbers '({numbers})) (define-command 'run (lambda () (length numbers)))");
    assert!(text.len() <= MEBIBYTE);
    let run = move || App::of(&text).run("run").shown();

    let shown = std::thread::Builder::new()
        .stack_size(256 * KIBIBYTE)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();

    assert_eq!(shown, "200000");
}

fn read_with(contents: Vec<Content>) -> Vec<hanji_lisp::Failure> {
    let mut reading = Reading::starting_at(&language(), "init.scm");
    for content in contents {
        assert!(reading.wanted().is_some());
        reading.give(content);
    }
    reading.end().err().unwrap_or_default()
}

fn text_of(bytes: usize, start: &str) -> Content {
    let mut text = start.to_owned();
    text.push(';');
    text.push_str(&"a".repeat(bytes - text.len()));
    Content::Bytes(text.into_bytes())
}

#[test]
fn a_file_past_the_size_is_an_error_that_gives_the_file_and_the_limit() {
    for content in [Content::TooLarge, text_of(MEBIBYTE + 1, "")] {
        let failures = read_with(vec![content]);

        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].kind, Kind::Read);
        assert_eq!(failures[0].place.to_string(), "init.scm:1:1");
        assert!(failures[0].message.contains("1 MiB"), "{}", failures[0]);
    }
}

#[test]
fn a_file_at_the_size_is_read() {
    assert_eq!(read_with(vec![text_of(MEBIBYTE, "")]), []);
}

fn loads(count: usize) -> String {
    let loads: Vec<_> = (1..=count)
        .map(|index| format!("(load \"{index}.scm\")\n"))
        .collect();
    loads.concat()
}

#[test]
fn a_configuration_has_64_files_and_no_more() {
    let contents = |count: usize| {
        let mut contents = vec![Content::Bytes(loads(count).into_bytes())];
        contents.resize(64, Content::Bytes(Vec::new()));
        contents
    };
    assert_eq!(read_with(contents(63)), []);

    let failures = read_with(contents(64));

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.to_string(), "init.scm:64:1");
    assert!(failures[0].message.contains("64 files"), "{}", failures[0]);
}

#[test]
fn the_files_of_a_configuration_hold_4_mebibytes_together() {
    let contents = |bytes: usize| {
        let mut contents = vec![text_of(bytes, &loads(4))];
        contents.resize(5, text_of(bytes, ""));
        contents
    };
    assert_eq!(read_with(contents(800 * KIBIBYTE)), []);

    let failures = read_with(contents(900 * KIBIBYTE));

    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].kind, Kind::Read);
    assert_eq!(failures[0].place.to_string(), "init.scm:4:1");
    assert!(failures[0].message.contains("4 MiB"), "{}", failures[0]);
}
