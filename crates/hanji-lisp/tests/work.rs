#![cfg(test)]

use std::alloc::System;

use cap::Cap;
use hanji_lisp::{
    Call, Configuration, Content, Data, Evaluation, Function, Group, Kind, Language, Limits,
    Objection, Offer, Parameter, Purpose, Reading, Reply, Shape, Takes, Turn,
};

#[global_allocator]
static SYSTEM: Cap<System> = Cap::new(System, usize::MAX);

const STEPS_AT_ONCE: usize = 1_000;
const MOST_BYTES_MORE: usize = 2_048;
const SMALL: usize = 100;
const LARGE: usize = 1_000;
const LETTERS_IN_A_SIZE: usize = 64;

fn offer(name: &str, takes: Takes) -> Offer {
    Offer {
        name: name.to_owned(),
        allowed: Group::Everywhere,
        shape: Shape {
            needed: vec![Parameter::new("value", takes)],
            ..Shape::default()
        },
        gives: String::new(),
        sentence: String::new(),
        example: String::new(),
    }
}

fn language() -> Language {
    let offers = vec![
        offer("run-later", Takes::Function),
        offer("object-to", Takes::Symbol),
    ];
    Language::with(offers, Vec::new()).unwrap()
}

fn function_in(call: &Call) -> Option<Function> {
    if let Data::Function(function) = call.arguments[0].data {
        Some(function)
    } else {
        None
    }
}

fn objection_to(call: &Call) -> Reply {
    let Data::Symbol(word) = &call.arguments[0].data else {
        panic!("{call:?}");
    };
    Reply::Fails(Objection {
        kind: Kind::Value,
        message: word.clone(),
        expected: String::new(),
        found: String::new(),
        span: None,
    })
}

fn loaded(text: &str) -> (Configuration, Function) {
    let mut reading = Reading::starting_at(&language(), "init.scm");
    reading.give(Content::Bytes(text.as_bytes().to_vec()));
    let mut loading = reading.end().unwrap();
    let mut later = None;
    loop {
        match loading.advance(STEPS_AT_ONCE) {
            Turn::Paused => {}
            Turn::Asked(call) => {
                let function = function_in(&call);
                later = later.or(function);
                loading.reply(function.map_or_else(
                    || objection_to(&call),
                    |_| Reply::Value(Data::Boolean(true)),
                ));
            }
            Turn::Ended(result) => {
                result.unwrap();
                return (loading.end().unwrap(), later.unwrap());
            }
        }
    }
}

fn bytes_allocated(text: &str, (steps, arguments): (usize, Vec<Data>)) -> usize {
    let (mut configuration, function) = loaded(text);
    let limits = Limits {
        steps,
        ..Limits::of(Purpose::Running)
    };
    let mut evaluation = Evaluation::of(function, Purpose::Running, arguments).within(limits);
    let before = SYSTEM.total_allocated();
    loop {
        match evaluation.advance(&mut configuration, STEPS_AT_ONCE) {
            Turn::Paused => {}
            Turn::Asked(call) => evaluation.reply(objection_to(&call)),
            Turn::Ended(_) => return SYSTEM.total_allocated() - before,
        }
    }
}

fn table_of(size: usize) -> String {
    let entries: Vec<_> = (0..size).map(|index| format!(" :n{index} 0")).collect();
    format!("(table{})", entries.concat())
}

fn word_of(size: usize) -> String {
    "a".repeat(size * LETTERS_IN_A_SIZE)
}

struct Work {
    name: &'static str,
    steps: usize,
    program: fn(usize) -> String,
}

const NOT_BOUNDED: usize = 1_000_000;
const TOO_FEW: usize = 20;

const EACH_WORK: [Work; 11] = [
    Work {
        name: "a table that an error describes",
        steps: NOT_BOUNDED,
        program: |size| {
            let table = table_of(size);
            format!("(define big {table}) (run-later (lambda () (guard (e (#t 1)) (car big))))")
        },
    },
    Work {
        name: "a symbol that an error describes",
        steps: NOT_BOUNDED,
        program: |size| {
            let word = word_of(size);
            format!("(run-later (lambda () (guard (e (#t 1)) (car '{word}))))")
        },
    },
    Work {
        name: "the names of a table past the limit of steps",
        steps: TOO_FEW,
        program: |size| {
            let table = table_of(size);
            format!("(define big {table}) (run-later (lambda () (keys big)))")
        },
    },
    Work {
        name: "a symbol for the app past the limit of steps",
        steps: TOO_FEW,
        program: |size| {
            let word = word_of(size);
            format!("(run-later (lambda () (object-to '{word})))")
        },
    },
    Work {
        name: "the name of a function that is called",
        steps: NOT_BOUNDED,
        program: |size| {
            let word = word_of(size);
            format!("(define ({word}) 1) (run-later (lambda () (list ({word}))))")
        },
    },
    Work {
        name: "the name of a function that gets another count of arguments",
        steps: NOT_BOUNDED,
        program: |size| {
            let word = word_of(size);
            format!("(define ({word}) 1) (run-later (lambda () (guard (e (#t 1)) ({word} 1))))")
        },
    },
    Work {
        name: "the name of a function that waits when an error happens",
        steps: NOT_BOUNDED,
        program: |size| {
            let word = word_of(size);
            format!("(define ({word}) (car 1)) (run-later (lambda () (guard (e (#t 1)) ({word}))))")
        },
    },
    Work {
        name: "a name that is read before its definition",
        steps: NOT_BOUNDED,
        program: |size| {
            let word = word_of(size);
            format!(
                "(run-later (lambda () (define early (guard (e (#t 1)) {word})) (define {word} 1) early))"
            )
        },
    },
    Work {
        name: "the kind of an error with a long message",
        steps: NOT_BOUNDED,
        program: |size| of_an_error(size, "(error-kind kept)"),
    },
    Work {
        name: "the irritants of an error with a long message",
        steps: NOT_BOUNDED,
        program: |size| of_an_error(size, "(error-object-irritants kept)"),
    },
    Work {
        name: "the message of an error past the limit of steps",
        steps: TOO_FEW,
        program: |size| of_an_error(size, "(error-object-message kept)"),
    },
];

type DataOfASize = fn(usize) -> Data;

const EACH_ARGUMENT: [(&str, DataOfASize); 2] = [
    ("a list of the app past the limit of steps", |size| {
        Data::List(vec![Data::Integer(1); size])
    }),
    ("a table of the app past the limit of steps", |size| {
        Data::Table(vec![(":a".to_owned(), Data::Integer(1)); size])
    }),
];

fn of_an_error(size: usize, body: &str) -> String {
    let word = word_of(size);
    format!("(define kept (guard (e (#t e)) (object-to '{word}))) (run-later (lambda () {body}))")
}

fn work_that_grew() -> Vec<String> {
    let mut grown = Vec::new();
    let mut compare = |name: &str, bytes: [usize; 2]| {
        let [small, large] = bytes;
        if large.saturating_sub(small) > MOST_BYTES_MORE {
            grown.push(format!("{name}: {small} bytes became {large}"));
        }
    };
    for Work {
        name,
        steps,
        program,
    } in EACH_WORK
    {
        compare(
            name,
            [SMALL, LARGE].map(|size| bytes_allocated(&program(size), (steps, Vec::new()))),
        );
    }
    for (name, data) in EACH_ARGUMENT {
        let program = "(run-later (lambda (x) 1))";
        compare(
            name,
            [SMALL, LARGE].map(|size| bytes_allocated(program, (TOO_FEW, vec![data(size)]))),
        );
    }
    grown
}

#[test]
fn work_that_no_step_counts_does_not_grow_with_a_value() {
    let grown = work_that_grew();

    assert!(grown.is_empty(), "{}", grown.join("\n"));
}
