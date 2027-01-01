#![cfg(test)]

use std::time::Duration;

use hanji_configuration::command_palette::AnswerInThePalette;
use hanji_configuration::expression::{EndedExpression, Expression, ExpressionNumber};
use hanji_configuration::names::PartName;
use hanji_configuration::request::{Effect, Notice, TabRequest};
use hanji_lisp::Data;
use hanji_protocol::answer::Refusal;

use crate::world::{Answer, World, command_with, part_with, three_tabs, view_of};

const ONLY_IN_A_FILE: &str = "파일에서만 쓸 수 있어요. init.scm에 적어 주세요";
const COMMAND_THAT_OPENS_A_TAB: &str = "(define-command 'slow (lambda () (open-tab)))";

fn want(world: &mut World, (number, text): (u64, &str)) {
    let expression = Expression {
        number: ExpressionNumber(number),
        text: text.to_owned(),
    };
    assert!(world.runtime.run_an_expression(expression));
}

fn ended(world: &World) -> Vec<EndedExpression> {
    let effects = world.effects.iter();
    effects
        .filter_map(|effect| {
            if let Effect::TheExpressionEnded(ended) = effect {
                Some((**ended).clone())
            } else {
                None
            }
        })
        .collect()
}

fn end_of(world: &mut World, text: &str) -> EndedExpression {
    world.forget();
    want(world, (1, text));
    world.settle();
    let ended = ended(world);
    assert_eq!(ended.len(), 1, "{text}");
    ended[0].clone()
}

fn answer_to(world: &mut World, text: &str) -> AnswerInThePalette {
    end_of(world, text).answer
}

fn value(written: &str) -> AnswerInThePalette {
    AnswerInThePalette {
        sentence: None,
        lines: vec![written.to_owned()],
    }
}

fn sentence_to(world: &mut World, text: &str) -> String {
    let answer = answer_to(world, text);
    answer
        .sentence
        .unwrap_or_else(|| panic!("{text} gives {:?}", answer.lines))
}

fn notice_elsewhere(ended: &EndedExpression) -> String {
    let notice = ended.notice_elsewhere.as_ref();
    notice
        .and_then(Notice::text)
        .map_or_else(String::new, str::to_owned)
}

#[test]
fn each_kind_of_value_is_written_as_the_lisp_writes_it() {
    let mut world = World::with("");

    for (text, wanted) in [
        ("(+ 1 0.5)", "1.5"),
        ("  (string-append \"결\" \"제\")", "\"결제\""),
        ("(list 1 'a \"b\")", "(1 a \"b\")"),
        ("(table :a #t)", "(table :a #t)"),
        ("(list)", "()"),
        ("(cons 1 2)", "(1 . 2)"),
        ("(begin 2.0)", "2.0"),
        (r#"(begin "a\"b")"#, r#""a\"b""#),
        ("(guard (e (#t e)) (car 1))", "an error of the kind type"),
        ("(begin car)", "car"),
        ("(lambda (a) a)", "a function"),
        ("(length (get (view) :tabs))", "3"),
    ] {
        assert_eq!(answer_to(&mut world, text), value(wanted), "{text}");
    }
}

#[test]
fn an_expression_knows_what_the_files_in_force_define() {
    let files = "(define (double number) (* 2 number)) (define-value 'wide #f)";
    let reads_the_value = part_with("(text (if (value 'wide) \"wide\" \"narrow\"))");
    let mut world = World::with(&format!("{files} {reads_the_value}"));

    assert_eq!(answer_to(&mut world, "(double 21)"), value("42"));
    assert_eq!(answer_to(&mut world, "(set-value! 'wide #t)"), value("#t"));
    assert_eq!(world.list(), ["wide"]);
    assert_eq!(answer_to(&mut world, "(value 'wide)"), value("#t"));
}

#[test]
fn files_that_did_not_come_into_force_change_nothing_for_an_expression() {
    let mut world = World::with("(define (double number) (* 2 number))");

    world.save("(define (half number) (/ number 2)) (car '())");

    assert_eq!(answer_to(&mut world, "(double 21)"), value("42"));
    let sentence = sentence_to(&mut world, "(half 42)");
    assert!(sentence.contains("모르는 이름이에요: half"), "{sentence}");
}

#[test]
fn an_expression_runs_without_a_file_of_the_user_and_with_settings_alone() {
    for files in [&[][..], &[("settings.scm", "(set-options! :font-size 15)")]] {
        let mut world = World::of_hanji(files);

        assert_eq!(answer_to(&mut world, "(+ 1 2)"), value("3"));
    }
}

#[test]
fn a_function_of_the_default_configuration_is_an_unknown_name() {
    let mut world = World::of_hanji(&[]);

    let sentence = sentence_to(&mut world, "(command-palette-of (view) (table))");

    let wanted = "2번째 글자: 모르는 이름이에요: command-palette-of";
    assert_eq!(sentence, wanted);
}

#[test]
fn a_misspelled_name_gives_the_nearest_one_alone_and_the_log_holds_it() {
    let mut world = World::with("");

    let ended = end_of(&mut world, "(slect-tab 2)");

    let wanted = AnswerInThePalette {
        sentence: Some("2번째 글자: 모르는 이름이에요: slect-tab".to_owned()),
        lines: vec!["비슷한 이름: select-tab".to_owned()],
    };
    assert_eq!(ended.answer, wanted);
    assert_eq!(world.notices(), [""; 0]);
    assert_eq!(world.count_in_the_log("slect-tab"), 1);
}

#[test]
fn a_name_that_is_near_no_other_gives_what_the_lisp_says_of_it() {
    let mut world = World::with("");

    let unknown = answer_to(&mut world, "(frobnicate)");
    let of_another_lisp = answer_to(&mut world, "(setq x 1)");

    for (answer, name) in [(unknown, "frobnicate"), (of_another_lisp.clone(), "setq")] {
        let wanted = format!("2번째 글자: 모르는 이름이에요: {name}");
        assert_eq!(answer.sentence, Some(wanted));
        assert!(answer.lines[0].contains(name), "{:?}", answer.lines);
    }
    let lines = of_another_lisp.lines.join(" ");
    assert!(
        lines.contains("set-value!") || lines.contains("define"),
        "{lines}"
    );
}

#[test]
fn a_wrong_value_gives_the_message_what_was_expected_and_what_was_found() {
    let mut world = World::with("");

    let answer = answer_to(&mut world, "(length 3)");

    let sentence = "1번째 글자: 값의 종류가 맞지 않아요";
    assert_eq!(answer.sentence.as_deref(), Some(sentence));
    assert_eq!(
        answer.lines,
        [
            "the first argument has another kind than expected",
            "expected a list",
            "found the integer 3"
        ]
    );
}

#[test]
fn spaces_before_the_parenthesis_count_and_the_log_tells_the_field_from_a_file() {
    let mut world = World::with("");

    let sentence = sentence_to(&mut world, "  (length 3)");

    assert_eq!(sentence, "3번째 글자: 값의 종류가 맞지 않아요");
    assert_eq!(world.count_in_the_log("/expression:1:3: type"), 1);
}

#[test]
fn an_error_in_a_function_of_the_user_names_the_file() {
    let mut world = World::with("\n(define (count-of)\n\n  (length 3))");

    let sentence = sentence_to(&mut world, "(count-of)");

    assert_eq!(sentence, "init.scm:4:3: 값의 종류가 맞지 않아요");
    assert_eq!(world.count_in_the_log("init.scm:4:3: type: "), 1);
    assert_eq!(world.count_in_the_log("in count-of at /expression:1:1"), 1);
}

#[test]
fn a_function_of_the_user_that_binds_a_key_is_an_error_of_its_file() {
    let mut world = World::with("(define (binds) (bind-key \"cmd+e\" 'new-tab))");

    let sentence = sentence_to(&mut world, "(binds)");

    assert_eq!(sentence, "init.scm:1:17: 여기에서는 쓸 수 없어요");
    assert!(!world.press("cmd+e"));
}

#[test]
fn a_define_where_the_lisp_allows_one_runs() {
    let mut world = World::with("");

    let answer = answer_to(&mut world, "(let () (define width 3) (* width 2))");

    assert_eq!(answer, value("6"));
}

#[test]
fn a_parenthesis_that_is_missing_or_too_many_is_an_error_at_its_place() {
    let mut world = World::with("");

    for (text, place) in [("(select-tab 2", 1), ("(select-tab 2))", 15)] {
        let sentence = sentence_to(&mut world, text);

        let wanted = format!("{place}번째 글자: 쓰는 법에 맞지 않아요");
        assert_eq!(sentence, wanted, "{text}");
        assert_eq!(world.acts(), [], "{text}");
    }
}

#[test]
fn the_end_of_the_field_is_the_end_of_the_text_in_the_words_of_the_lisp() {
    let mut world = World::with("");

    for text in ["(length (list 1 2)", "(string-length \"a)"] {
        let lines = answer_to(&mut world, text).lines.join("\n");
        assert!(lines.contains("the end of the text"), "{lines}");
        assert!(!lines.contains("file"), "{lines}");
    }
}

#[test]
fn what_holds_only_in_a_file_is_told_to_be_written_there() {
    let mut world = World::with("");

    for (text, place) in [
        ("(bind-key \"cmd+e\" 'new-tab)", 1),
        ("(define width 3)", 1),
        ("(load \"a.scm\")", 1),
        ("(begin (define width 3) (* width 2))", 8),
        ("(list 1 (define-value 'a 1))", 9),
    ] {
        let wanted = AnswerInThePalette {
            sentence: Some(format!("{place}번째 글자: {ONLY_IN_A_FILE}")),
            lines: Vec::new(),
        };

        assert_eq!(answer_to(&mut world, text), wanted, "{text}");
    }
    assert!(!world.press("cmd+e"));
}

#[test]
fn what_holds_only_in_a_part_is_an_error_at_its_place() {
    let mut world = World::with("");

    let sentence = sentence_to(&mut world, "(row (text \"a\"))");

    assert!(
        sentence.ends_with("번째 글자: 여기에서는 쓸 수 없어요"),
        "{sentence}"
    );
}

#[test]
fn two_forms_run_neither() {
    let mut world = World::with("");

    let answer = answer_to(&mut world, "(select-tab 2) (select-tab 3)");

    let wanted = AnswerInThePalette {
        sentence: Some("식은 하나만 돌릴 수 있어요".to_owned()),
        lines: Vec::new(),
    };
    assert_eq!(answer, wanted);
    assert_eq!(world.acts(), []);
}

#[test]
fn a_refusal_gives_the_sentence_of_the_notice_that_a_command_would_show() {
    for (refusal, text) in [
        (Refusal::NoSuchTab, "(close-tab 99)"),
        (
            Refusal::FolderMissing {
                folder: "~/none".to_owned(),
            },
            "(open-tab :folder \"~/none\")",
        ),
    ] {
        let mut of_a_command = World::with(&command_with(text));
        of_a_command
            .answers
            .push_back(Answer::Refuses(refusal.clone()));
        of_a_command.run("go");
        let mut world = World::with("");
        world.answers.push_back(Answer::Refuses(refusal));

        let ended = end_of(&mut world, text);

        let notices = of_a_command.notices();
        assert_eq!(ended.answer.sentence.as_ref(), notices.first(), "{text}");
        assert_eq!(ended.answer.lines, [""; 0]);
        assert_eq!(notice_elsewhere(&ended), notices[0]);
        assert_eq!(world.notices(), [""; 0]);
    }
}

#[test]
fn a_refusal_in_a_list_or_a_table_is_a_part_of_the_value() {
    let mut world = World::with("");
    for (text, wanted) in [
        (
            "(list (close-tab 99))",
            "(a refusal with the reason no-such-tab)",
        ),
        (
            "(table :a (close-tab 99))",
            "(table :a a refusal with the reason no-such-tab)",
        ),
    ] {
        world.answers.push_back(Answer::Refuses(Refusal::NoSuchTab));

        assert_eq!(answer_to(&mut world, text), value(wanted));
    }
}

#[test]
fn a_refusal_that_shows_no_notice_gives_its_reason() {
    let mut world = World::with("");
    world.change_the_view(|view| view.connection = hanji_configuration::view::Connection::Lost);

    let ended = end_of(&mut world, "(close-tab 1)");

    let wanted = "명령이 거절됐어요: disconnected";
    assert_eq!(ended.answer.sentence.as_deref(), Some(wanted));
}

#[test]
fn the_error_of_an_expression_is_the_notice_of_a_command_with_the_place_in_the_text() {
    let mut world = World::with("");

    let ended = end_of(&mut world, "(begin (open-tab) (length 3))");

    let notice = notice_elsewhere(&ended);
    assert!(notice.contains("19번째 글자"), "{notice}");
    assert!(notice.contains("값의 종류가 맞지 않아요"), "{notice}");
    assert_eq!(world.notices(), [""; 0]);
    assert!(matches!(world.requests()[..], [TabRequest::Open { .. }]));
}

#[test]
fn an_expression_waits_for_the_command_before_it() {
    let mut world = World::with(COMMAND_THAT_OPENS_A_TAB);
    world.answers.push_back(Answer::Waits);
    world.run("slow");

    want(&mut world, (1, "(length (get (view) :tabs))"));
    world.settle();
    assert_eq!(ended(&world), []);
    world.accept_what_waits();

    assert_eq!(ended(&world)[0].answer, value("4"));
}

#[test]
fn expressions_run_in_their_order_with_their_numbers() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);

    want(&mut world, (1, "(begin (open-tab) 1)"));
    want(&mut world, (2, "(+ 1 1)"));
    world.settle();
    assert_eq!(ended(&world), []);
    world.accept_what_waits();

    let ended = ended(&world);
    let ended: Vec<_> = ended
        .iter()
        .map(|held| (held.number.0, &held.answer))
        .collect();
    assert_eq!(ended, [(1, &value("1")), (2, &value("2"))]);
}

#[test]
fn an_expression_that_reaches_a_limit_of_a_command_ends_with_its_error() {
    let files = "(define (turn) (turn)) (define (deep) (+ 1 (deep)))
        (define (grow text) (grow (string-append text text)))";
    let mut world = World::with(files);

    for (text, words, number) in [
        ("(turn)", "계산이 너무 길어요", "1,000,000"),
        ("(deep)", "너무 깊이 겹쳤어요", ""),
        ("(grow \"ab\")", "메모리를 너무 많이 썼어요", ""),
    ] {
        let answer = answer_to(&mut world, text);

        let sentence = answer.sentence.unwrap();
        assert!(sentence.contains(words), "{text}: {sentence}");
        let lines = answer.lines.join(" ").replace("1000000", "1,000,000");
        assert!(lines.contains(number), "{text}: {lines}");
    }
}

#[test]
fn an_expression_that_waits_too_long_ends_with_the_limit_of_waiting() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);
    want(&mut world, (1, "(open-tab)"));
    world.settle();

    world.wait(Duration::from_secs(14));
    assert_eq!(ended(&world), []);
    world.wait(Duration::from_secs(2));

    let sentence = ended(&world)[0].answer.sentence.clone().unwrap();
    assert!(sentence.contains("답을 너무 오래 기다렸어요"), "{sentence}");
}

#[test]
fn what_an_expression_defines_inside_itself_is_gone_after_it() {
    let mut world = World::with("");

    let first = answer_to(&mut world, "(let ((count 3)) (* count 2))");
    let second = sentence_to(&mut world, "(* count 2)");

    assert_eq!(first, value("6"));
    assert!(second.contains("모르는 이름이에요: count"), "{second}");
}

#[test]
fn an_expression_adds_no_command_no_key_and_no_part_and_runs_no_file_again() {
    let init = "(log-message \"file-evaluated\") (define-value 'count 0)
        (define-command 'mine :title \"내 것\" (lambda () #t)) (bind-key \"cmd+e\" 'mine)";
    let mut world = World::with(init);
    let commands = world.runtime.layers().commands_to_find();
    let trees = world.runtime.trees().clone();
    let evaluated = world.count_in_the_log("file-evaluated");
    assert_eq!(evaluated, 1, "{:?}", world.log());
    answer_to(&mut world, "(set-value! 'count 5)");

    let answer = answer_to(&mut world, "(log-message \"ran\")");

    assert_eq!(answer.sentence, None);
    assert_eq!(world.count_in_the_log("file-evaluated"), 0);
    assert_eq!(world.count_in_the_log("ran"), 1);
    assert_eq!(world.value("count"), Data::Integer(5));
    assert_eq!(world.runtime.layers().commands_to_find(), commands);
    assert_eq!(*world.runtime.trees(), trees);
    assert!(world.press("cmd+e"));
}

#[test]
fn a_command_of_the_user_may_have_any_name() {
    let init = "(define-command 'expression (lambda () #t))
        (define-command 'expression- (lambda () #t))";
    let mut world = World::with(init);

    assert_eq!(answer_to(&mut world, "(+ 1 2)"), value("3"));
}

#[test]
fn a_file_of_the_user_that_loads_others_serves_an_expression_too() {
    let files = [
        ("init.scm", "(load \"more.scm\")"),
        ("more.scm", "(define (double number) (* 2 number))"),
        ("settings.scm", "(set-options! :font-size 15)"),
    ];
    let mut world = World::of_hanji(&files);

    assert_eq!(answer_to(&mut world, "(double 4)"), value("8"));
}

#[test]
fn a_change_of_the_computer_names_the_expression_that_it_stops() {
    let mut world = World::with("");
    world.answers.push_back(Answer::Waits);
    want(&mut world, (1, "(open-tab)"));
    world.settle();

    world
        .runtime
        .window_changed_the_computer(view_of(three_tabs().tabs));
    world.settle();

    let wanted = "창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: (open-tab)";
    assert_eq!(world.notices(), [wanted]);
    assert_eq!(ended(&world), []);
}

#[test]
fn the_palette_of_the_user_gets_the_expression_and_its_answer() {
    use hanji_configuration::command_palette::{CommandPalette, PaletteOfTheWindow};
    let node = "(column (text :find-field #t \"\")
        (if (get palette :expression) (text \"expression\") #f)
        (let ((answer (get palette :answer)))
          (if answer (list (text (or (get answer :sentence) \"value\"))
                           (map (lambda (line) (text line)) (get answer :lines)))
              #f)))";
    let part = format!("(define-part :command-palette (lambda (view palette) {node}))");
    let mut world = World::with(&part);
    let told = AnswerInThePalette {
        sentence: Some("sentence".to_owned()),
        lines: vec!["one".to_owned()],
    };

    for (text, answer, wanted) in [
        ("zzz", None, &[""][..]),
        ("(a)", None, &["", "expression"]),
        ("(a)", Some(value("3")), &["", "expression", "value", "3"]),
        ("(a)", Some(told), &["", "expression", "sentence", "one"]),
    ] {
        let palette = CommandPalette {
            text: text.to_owned(),
            answer,
            ..CommandPalette::default()
        };
        world
            .runtime
            .set_the_command_palette(PaletteOfTheWindow::Open(palette));
        world.settle();

        assert_eq!(world.texts(PartName::CommandPalette), wanted);
    }
}
