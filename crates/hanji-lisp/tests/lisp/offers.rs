use hanji_lisp::{
    Data, Evaluation, Group, Kind, Language, Limits, NotALanguage, Offer, Purpose, Reply, Shape,
    Turn,
};

use crate::host::{
    App, BYTES_OF_A_NODE, Ended, Host, all_offers, ending_of, language, load, read, shown,
    with_command,
};

const EACH_KIND: [(Purpose, &str); 3] = [
    (Purpose::Loading, "while the files are loaded"),
    (Purpose::Building, "while a part is built"),
    (Purpose::Running, "while a command runs"),
];

fn kinds_that_allow(group: Group) -> Vec<Purpose> {
    match group {
        Group::Everywhere => vec![Purpose::Loading, Purpose::Building, Purpose::Running],
        Group::Loading => vec![Purpose::Loading],
        Group::Building => vec![Purpose::Building],
        Group::Running => vec![Purpose::Running],
        Group::LoadingAndRunning => vec![Purpose::Loading, Purpose::Running],
        Group::BuildingAndRunning => vec![Purpose::Building, Purpose::Running],
    }
}

fn ending_in(purpose: Purpose, form: &str) -> Ended {
    let ready = "(define-value 'wide #f)";
    match purpose {
        Purpose::Loading => {
            let text = format!("{ready} {form}");
            let files = [("init.scm", text.as_str()), ("keys.scm", "")];
            load(read(&files).unwrap(), Host::default()).ended
        }
        Purpose::Building => {
            let part = format!("{ready} (define-part :window (lambda (seen) {form}))");
            App::of(&part).build(":window")
        }
        Purpose::Running => with_command(ready, form).run("run"),
    }
}

#[test]
fn each_example_ends_without_an_error_in_the_evaluations_that_allow_it() {
    let language = language();
    for described in language.names() {
        let purposes = if ["define", "load"].contains(&described.name.as_str())
            || described.example.starts_with("(define (")
        {
            vec![Purpose::Loading]
        } else {
            kinds_that_allow(described.allowed)
        };
        for purpose in purposes {
            let result = ending_in(purpose, &described.example).result;

            assert!(result.is_ok(), "{} {purpose:?}: {result:?}", described.name);
        }
    }
}

#[test]
fn a_call_in_an_evaluation_that_does_not_allow_it_names_those_that_do() {
    for offer in all_offers() {
        let allowing = kinds_that_allow(offer.allowed);
        for (purpose, _) in EACH_KIND {
            if allowing.contains(&purpose) {
                continue;
            }
            let failure = ending_in(purpose, &offer.example).failure();

            assert_eq!(
                failure.kind,
                Kind::NotAllowedHere,
                "{} {purpose:?}",
                offer.name
            );
            for (other, words) in EACH_KIND {
                assert_eq!(
                    failure.expected.contains(words),
                    allowing.contains(&other),
                    "{} {purpose:?}: {failure}",
                    offer.name
                );
            }
        }
    }
}

#[test]
fn an_operation_that_is_not_allowed_is_not_asked() {
    let mut app = with_command(
        "(define-value 'wide #f)
         (define-part :window (lambda (view) (set-value! 'wide #t)))",
        "(define-part :window (lambda (view) 1))",
    );
    let before = app.host.asked.len();

    app.run("run").failure();
    app.build(":window").failure();

    assert_eq!(app.host.asked.len(), before);
}

#[test]
fn a_file_defines_a_function_that_calls_what_a_later_evaluation_allows() {
    let mut app = with_command("(define (new) (open-tab))", "(new)");

    assert_eq!(app.run("run").shown(), "1");
}

#[test]
fn a_function_of_the_app_is_passed_by_its_name() {
    let mut app = App::of(
        "(define-command 'run open-tab) (define-command 'map (lambda () (map select-tab '(1 2))))",
    );

    assert_eq!(app.run("run").shown(), "1");
    assert_eq!(app.run("map").shown(), "(#t #t)");
    assert_eq!(app.host.asked[3..], ["(select-tab 1)", "(select-tab 2)"]);
}

#[test]
fn a_command_goes_on_with_the_answer_that_comes_late() {
    let mut app = with_command("", "(list (open-tab :folder \"~/a\") 'after)");
    let function = app.command("run");
    let mut evaluation = Evaluation::of(function, Purpose::Running, Vec::new());
    let Turn::Asked(call) = evaluation.advance(&mut app.configuration, 1_000) else {
        panic!("the operation is not asked");
    };
    let steps = evaluation.spent().steps;

    for _time in 0..10 {
        assert_eq!(
            evaluation.advance(&mut app.configuration, 1_000),
            Turn::Paused
        );
    }

    assert_eq!(evaluation.spent().steps, steps);
    assert_eq!(app.run("run").shown(), "(1 after)");
    evaluation.reply(Reply::Value(Data::Integer(7)));
    let Turn::Ended(Ok(result)) = evaluation.advance(&mut app.configuration, 1_000) else {
        panic!("the command does not end");
    };
    assert_eq!(shown(&result), "(7 after)");
    assert_eq!(call.name, "open-tab");
    assert_eq!(
        app.configuration.place_of(call.span).to_string(),
        "init.scm:2:39"
    );
    let (name, folder) = &call.properties[0];
    assert_eq!(name, ":folder");
    assert_eq!(folder.data, Data::Text("~/a".to_owned()));
    assert_eq!(app.configuration.place_of(folder.span).column, 57);
}

#[test]
fn a_reply_that_nothing_waits_for_changes_nothing() {
    let mut app = with_command("", "(+ 1 2)");
    let function = app.command("run");
    let mut evaluation = Evaluation::of(function, Purpose::Running, Vec::new());
    evaluation.reply(Reply::Value(Data::Integer(7)));

    assert_eq!(
        evaluation.advance(&mut app.configuration, 1_000),
        Turn::Ended(Ok(Data::Integer(3)))
    );
}

#[test]
fn an_evaluation_pauses_after_the_steps_that_it_is_given() {
    let mut app = with_command("", "(length (iota 1000))");
    let function = app.command("run");
    let mut evaluation = Evaluation::of(function, Purpose::Running, Vec::new());

    assert_eq!(evaluation.advance(&mut app.configuration, 2), Turn::Paused);
    assert_eq!(evaluation.spent().steps, 2);
    assert_eq!(evaluation.advance(&mut app.configuration, 0), Turn::Paused);
    assert_eq!(evaluation.spent().steps, 2);
}

#[test]
fn a_refusal_is_a_value_with_a_reason() {
    let mut app = with_command(
        "",
        "(let ((tab (open-tab))) (if (refused? tab) (list 'refused (refusal-reason tab)) tab))",
    );
    app.host
        .replies
        .push_back(Reply::Refusal("folder-missing".to_owned()));

    assert_eq!(app.run("run").shown(), "(refused folder-missing)");
    assert_eq!(app.run("run").shown(), "1");
}

#[test]
fn a_command_may_end_with_a_refusal() {
    let mut app = with_command("", "(select-tab 999999)");
    app.host
        .replies
        .push_back(Reply::Refusal("no-such-tab".to_owned()));

    assert_eq!(
        app.run("run").result.unwrap(),
        Data::Refusal("no-such-tab".to_owned())
    );
}

#[test]
fn a_refusal_that_is_given_to_an_operation_is_an_error_that_names_the_reason() {
    for body in [
        "(name-tab (open-tab) \"review\")",
        "(set-value! 'wide (open-tab))",
        "(set-value! 'wide (list 1 (open-tab)))",
        "(set-value! 'wide (table :a (open-tab)))",
        "(scroll (list (open-tab)))",
    ] {
        let mut app = with_command("", body);
        app.host
            .replies
            .push_back(Reply::Refusal("too-many-tabs".to_owned()));

        let failure = app.run("run").failure();

        assert_eq!(failure.kind, Kind::Type, "{body}");
        assert!(failure.message.contains("too-many-tabs"), "{failure}");
        assert_eq!(app.host.asked.len(), 2, "{body}");
    }
}

#[test]
fn an_error_of_the_host_stands_at_the_call() {
    let mut app = App::of("(define-command 'run (lambda ()\n  (value (car '(list-shwon)))))");

    let failure = app.run("run").failure();

    assert_eq!(failure.kind, Kind::Value);
    assert_eq!(failure.place.to_string(), "init.scm:2:3");
    assert_eq!(failure.expected, "a declared name");
    assert_eq!(failure.found, "list-shwon");
}

#[test]
fn a_wrong_argument_stands_at_the_argument_where_the_offer_says_so() {
    let failures = [
        "(define-command 'run 1)",
        "(define-value (car '(\"a\")) 1)",
        "(define-part :bar (lambda (view) 1))",
    ]
    .map(|text| {
        load(read(&[("init.scm", text)]).unwrap(), Host::default())
            .ended
            .failure()
    });

    let columns = failures.each_ref().map(|failure| failure.place.column);
    assert_eq!(columns, [22, 15, 1]);
}

#[test]
fn a_wrong_argument_that_a_walk_gives_stands_at_the_walk() {
    let failure = load(
        read(&[("init.scm", "(for-each define-command '(1) (list car))")]).unwrap(),
        Host::default(),
    )
    .ended
    .failure();

    assert_eq!(failure.place.column, 1);
}

#[test]
fn an_object_of_the_host_is_taken_where_its_kind_is_asked_for() {
    let mut app = App::of(
        "(define-part :window (lambda (view) (row :gap 4 (text \"a\") #f (text \"b\"))))
         (define-part :tab-bar (lambda (view) (row \"a\")))
         (define-part :agent-list (lambda (view) (eq? (text \"a\") (text \"a\"))))",
    );

    assert_eq!(app.build(":window").shown(), "<object 3>");
    assert_eq!(
        app.host.asked.last().unwrap(),
        "(row :gap 4 <object 1> #f <object 2>)"
    );
    let failure = app.build(":tab-bar").failure();
    assert_eq!(failure.kind, Kind::Type);
    assert_eq!(failure.expected, "a node or #f");
    assert_eq!(app.build(":agent-list").shown(), "#f");
}

#[test]
fn the_bytes_of_an_object_count_for_the_evaluation_that_asked_for_it() {
    let mut app = App::of("(define-part :window (lambda (view) (text \"\")))");
    let bytes = app.build(":window").spent.bytes;
    let limits = Limits {
        bytes: bytes - 1,
        ..Limits::of(Purpose::Building)
    };
    let view = Data::Table(Vec::new());
    let evaluation = Evaluation::of(app.part(":window"), Purpose::Building, vec![view]);

    let failure = app.end(evaluation.within(limits)).failure();

    assert!(bytes > BYTES_OF_A_NODE);
    assert_eq!(app.host.nodes, 2);
    assert_eq!(failure.kind, Kind::LimitMemory);
}

#[test]
fn the_host_tells_whether_a_function_takes_a_count_of_arguments() {
    let app = App::of(
        "(define-command 'none (lambda () 1))
         (define-command 'from-one (lambda (a . b) 1))
         (define-command 'car car)
         (define-command 'scroll scroll)
         (define-command 'log log-message)",
    );
    let rows = [
        ("none", [true, false, false, false]),
        ("from-one", [false, true, true, true]),
        ("car", [false, true, false, false]),
        ("scroll", [false, true, true, false]),
        ("log", [false, true, false, false]),
    ];
    for (name, expected) in rows {
        let function = app.command(name);

        let found = [0, 1, 2, 3].map(|count| app.configuration.takes(function, count));

        assert_eq!(found, expected, "{name}");
    }
}

#[test]
fn the_view_that_a_command_gets_is_read_as_a_table() {
    let mut app = with_command(
        "",
        "(map (lambda (tab) (get tab :name)) (get (view) :tabs))",
    );

    assert_eq!(app.run("run").shown(), "(\"review\")");
}

#[test]
fn a_text_of_the_host_that_looks_like_code_is_a_string() {
    let mut app = App::of("(define-command 'run (lambda (name) (list (string? name) name)))");

    let ended = app.run_with("run", vec![Data::Text("(close-tab 1)".to_owned())]);

    assert_eq!(ended.shown(), "(#t \"(close-tab 1)\")");
    assert_eq!(app.host.asked.len(), 1);
}

#[test]
fn a_decimal_of_the_host_that_is_not_finite_is_an_error() {
    let mut app = with_command("", "(open-tab)");
    app.host
        .replies
        .push_back(Reply::Value(Data::Decimal(f64::INFINITY)));

    assert_eq!(app.run("run").failure().kind, Kind::Number);
}

#[test]
fn an_offer_with_a_name_that_is_taken_makes_no_language() {
    let offer = |name: &str| Offer {
        name: name.to_owned(),
        allowed: Group::Everywhere,
        shape: Shape::default(),
        gives: String::new(),
        sentence: String::new(),
        example: String::new(),
    };

    let of_the_language = Language::with(vec![offer("car")], Vec::new()).unwrap_err();
    let of_the_app = Language::with(vec![offer("a"), offer("a")], Vec::new()).unwrap_err();

    assert_eq!(of_the_language, NotALanguage::NameTwice("car".to_owned()));
    assert_eq!(of_the_app.to_string(), "the name a is offered twice");
}

#[test]
fn the_names_describe_each_form_function_and_operation() {
    let language = language();

    for described in language.names() {
        for text in [&described.gives, &described.sentence, &described.example] {
            assert!(!text.is_empty(), "{}", described.name);
        }
    }
    let arguments_of = |name: &str| {
        language
            .names()
            .iter()
            .find(|described| described.name == name)
            .map(|described| described.arguments.clone())
    };
    assert_eq!(
        arguments_of("guard").unwrap(),
        "(name (test body ...) ...) body ..."
    );
    assert_eq!(arguments_of("map").unwrap(), "function list ...");
    assert_eq!(
        arguments_of("open-tab").unwrap(),
        "[:folder value] [:command value] [:resume-command value]"
    );
    assert_eq!(arguments_of("scroll").unwrap(), "lines [options]");
    assert_eq!(arguments_of("row").unwrap(), "[:gap value] child ...");
    assert_eq!(arguments_of("opne-tab"), None);
}

#[test]
fn an_error_inside_a_part_leaves_the_configuration_in_use() {
    let mut app = with_command("(define-part :window (lambda (view) (car view)))", "'works");

    assert_eq!(app.build(":window").failure().kind, Kind::Type);
    assert_eq!(app.run("run").shown(), "works");
    assert_eq!(ending_of("'works").shown(), "works");
}
