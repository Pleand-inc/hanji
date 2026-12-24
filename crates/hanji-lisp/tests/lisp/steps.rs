use hanji_lisp::{Data, Kind, Limits, Objection, Purpose, Reply};

use crate::host::{App, KIBIBYTE, load, read, with_command};

const STEPS_OF_A_COMMAND: usize = 1_000_000;
const STEPS_OF_A_PART: usize = 100_000;

fn steps_with(app: &mut App, argument: Data) -> usize {
    let ended = app.run_with("run", vec![argument]);
    let spent = ended.spent.steps;
    ended.result.unwrap();
    spent
}

fn taking_an_argument(body: &str) -> App {
    App::of(&format!("(define-command 'run (lambda (x) {body}))"))
}

#[test]
fn a_command_that_calls_itself_without_end_ends_at_its_limit_of_steps() {
    let mut app = App::of(
        "(define (again) (again))
         (define-command 'run again)
         (define-command 'next (lambda () 1))",
    );

    let ended = app.run("run");

    assert_eq!(ended.spent.steps, STEPS_OF_A_COMMAND);
    let failure = ended.failure();
    assert_eq!(failure.kind, Kind::LimitSteps);
    assert!(failure.message.contains("1,000,000 steps"), "{failure}");
    assert_eq!(app.run("next").shown(), "1");
}

#[test]
fn a_part_that_calls_itself_without_end_ends_at_a_smaller_limit() {
    let mut app = with_command("(define-part :window (lambda (view) (let f () (f))))", "1");

    let ended = app.build(":window");

    assert_eq!(ended.spent.steps, STEPS_OF_A_PART);
    let failure = ended.failure();
    assert_eq!(failure.kind, Kind::LimitSteps);
    assert!(failure.message.contains("100,000 steps"), "{failure}");
}

#[test]
fn a_file_that_calls_a_function_without_end_ends_at_the_limit_of_loading() {
    let loading = read(&[("init.scm", "(define (f) (f)) (f)")]).unwrap();

    let loaded = load(loading, crate::host::Host::default());

    assert_eq!(loaded.ended.spent.steps, STEPS_OF_A_COMMAND);
    assert!(loaded.configuration.is_none());
    let failure = loaded.ended.failure();
    assert_eq!(failure.kind, Kind::LimitSteps);
    assert!(failure.message.contains("1,000,000 steps"), "{failure}");
}

#[test]
fn each_form_that_is_evaluated_counts_one_step() {
    let steps_of = |count: usize| {
        let body = "1 ".repeat(count);
        let mut app = with_command(&format!("(define (f) {body})"), "(f)");
        app.run("run").spent.steps
    };

    assert_eq!(steps_of(1_000) - steps_of(500), 500);
}

#[test]
fn a_call_counts_a_step_beside_its_parts() {
    let steps_of = |body: &str| with_command("", body).run("run").spent.steps;

    assert_eq!(steps_of("(not 1)") - steps_of("1"), 3);
}

#[test]
fn a_long_text_that_is_read_counts_a_step_for_each_64_bytes() {
    let mut app = taking_an_argument("(string-length x)");
    let base = steps_with(&mut app, Data::Text(String::new()));

    let long = "a".repeat(64 * KIBIBYTE);
    let read_twice = steps_with(&mut app, Data::Text(long.clone())) - base;
    let mut other = taking_an_argument("1");
    let given = steps_with(&mut other, Data::Text(long))
        - steps_with(&mut other, Data::Text(String::new()));

    assert_eq!(given, 1_024);
    assert_eq!(read_twice - given, 1_024);
}

#[test]
fn a_long_text_that_is_made_counts_a_step_for_each_64_bytes() {
    let mut app = App::of(&format!(
        "(define long \"{}\") (define short \"\")
         (define-command 'run (lambda () (string-append long long)))
         (define-command 'short (lambda () (string-append short short)))",
        "a".repeat(32 * KIBIBYTE)
    ));

    let long = app.run("run").spent.steps;
    let short = app.run("short").spent.steps;

    assert_eq!(long - short, 1_024);
}

#[test]
fn a_table_that_is_read_counts_a_step_for_each_name() {
    let entries: Vec<_> = (0..1_000).map(|index| format!(" :n{index} 1")).collect();
    let mut app = App::of(&format!(
        "(define long (table{})) (define short (table))
         (define-command 'run (lambda () (keys long)))
         (define-command 'short (lambda () (keys short)))",
        entries.concat()
    ));

    let long = app.run("run").spent.steps;
    let short = app.run("short").spent.steps;

    assert_eq!(long - short, 1_000);
}

#[test]
fn a_list_that_is_read_counts_a_step_for_each_element() {
    let calls = [
        "(length x)",
        "(reverse x)",
        "(list? x)",
        "(append x '())",
        "(apply list x)",
        "(memq 'a x)",
        "(member 'a x)",
        "(assq 'a (map list x))",
        "(for-each abs x)",
        "(equal? x x)",
        "(list-tail x 100)",
        "(sort x <)",
    ];
    for call in calls {
        let mut app = App::of(&format!(
            "(define long (iota 1000)) (define short (iota 100))
             (define (f x) {call})
             (define-command 'run (lambda () (f long)))
             (define-command 'short (lambda () (f short)))",
        ));

        let long = app.run("run");
        let short = app.run("short");
        let more = long.spent.steps - short.spent.steps;
        long.result.unwrap();
        short.result.unwrap();

        let least = if call.starts_with("(list-tail") {
            0
        } else {
            900
        };
        assert!(more >= least, "{call} counts {more} steps more");
        assert!(more < 100_000, "{call} counts {more} steps more");
    }
}

#[test]
fn one_call_with_more_work_than_the_limit_ends_inside_it() {
    let mut app = with_command(
        "(define one (iota 200000)) (define another (iota 200000))
         (define-part :window (lambda (view) (equal? one another)))",
        "(equal? one another)",
    );

    let ended = app.build(":window");

    assert!(ended.spent.steps <= STEPS_OF_A_PART);
    assert_eq!(ended.failure().kind, Kind::LimitSteps);
    assert_eq!(app.run("run").shown(), "#t");
}

#[test]
fn an_evaluation_ends_with_the_last_step_of_its_limit() {
    let mut app = with_command("", "(not 1)");
    let steps = app.run("run").spent.steps;
    let within = |steps: usize| Limits {
        steps,
        ..Limits::of(Purpose::Running)
    };

    assert_eq!(app.run_within("run", within(steps)).shown(), "#f");
    assert_eq!(
        app.run_within("run", within(steps - 1)).failure().kind,
        Kind::LimitSteps
    );
}

fn steps_that_a_long_one_adds(body: &str, [short, long]: [&str; 2]) -> usize {
    let [short, long] = [short, long].map(|value| {
        let mut app = with_command(&format!("(define x {value})"), body);
        app.run("run").spent.steps
    });
    long - short
}

#[test]
fn a_call_of_the_app_that_fails_counts_each_element_that_it_copied() {
    for body in [
        "(guard (e (#t 1)) (open-tab :command x :folder 5))",
        "(guard (e (#t 1)) (scroll x 5))",
        "(guard (e (#t 1)) (set-value! 'a x))",
    ] {
        let more = steps_that_a_long_one_adds(body, ["(iota 10)", "(iota 5000)"]);

        assert!(more >= 1_000, "{body} counts {more} steps more");
    }
}

#[test]
fn a_call_of_the_app_ends_inside_the_copy_that_passes_the_limit() {
    let mut app = with_command("(define x (iota 1000))", "(scroll x)");
    let within = Limits {
        steps: 500,
        ..Limits::of(Purpose::Running)
    };

    let ended = app.run_within("run", within);

    assert_eq!(ended.spent.steps, 500);
    assert_eq!(ended.failure().kind, Kind::LimitSteps);
}

#[test]
fn a_text_that_is_given_to_the_app_counts_a_step_for_each_64_bytes() {
    let long = "a".repeat(64 * KIBIBYTE);
    for [before, after] in [["\"", "\""], ["'", ""], ["(table :", " 1)"]] {
        let [short, long] = ["a", &long].map(|text| format!("{before}{text}{after}"));

        let more = steps_that_a_long_one_adds("(scroll x)", [&short, &long]);

        assert!(more >= 1_023, "{before} counts {more} steps more");
    }
}

#[test]
fn a_name_that_the_app_gives_counts_a_step_for_each_64_bytes() {
    let long = "a".repeat(64 * KIBIBYTE);
    let shapes: [fn(String) -> Data; 3] = [Data::Symbol, Data::Refusal, |name| {
        Data::Table(vec![(name, Data::Integer(1))])
    }];
    for given in shapes {
        let mut app = taking_an_argument("1");

        let more =
            steps_with(&mut app, given(long.clone())) - steps_with(&mut app, given("a".to_owned()));

        assert_eq!(more, 1_023, "{:?}", given("a".to_owned()));
    }
}

#[test]
fn an_error_that_is_raised_again_counts_a_step_for_each_64_bytes_of_its_text() {
    let steps_of = |bytes: usize| {
        let mut app = with_command(
            "",
            "(let ((kept (guard (e (#t e)) (open-tab)))) (guard (e (#t 1)) (raise kept)))",
        );
        app.host.replies.push_back(Reply::Fails(Objection {
            kind: Kind::Value,
            message: "a".repeat(bytes),
            expected: String::new(),
            found: String::new(),
            span: None,
        }));
        app.run("run").spent.steps
    };

    assert_eq!(steps_of(64 * KIBIBYTE) - steps_of(0), 1_024);
}

#[test]
fn a_search_in_a_table_ends_at_the_entry_that_passes_the_limit() {
    let entries: Vec<_> = (0..1_000).map(|index| format!(" :n{index} 1")).collect();
    let table = format!("(define long (table{}))", entries.concat());
    let within = Limits {
        steps: 500,
        ..Limits::of(Purpose::Running)
    };
    for call in ["(get long :n999)", "(has? long :a)", "(put long :a 1)"] {
        let ended = with_command(&table, call).run_within("run", within);

        assert_eq!(ended.spent.steps, 500, "{call}");
        assert_eq!(ended.failure().kind, Kind::LimitSteps, "{call}");
    }
}
