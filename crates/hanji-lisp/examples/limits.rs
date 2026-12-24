use std::fmt;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use hanji_lisp::{
    Configuration, Content, Data, Evaluation, Failure, Function, Group, Language, NotALanguage,
    Offer, Parameter, Purpose, Reading, Reply, Shape, Spent, Takes, Turn,
};

const STEPS_OF_A_SLICE: usize = 10_000;
const RUNS: usize = 20;

const EVALUATIONS_AT_A_LIMIT: [(&str, &str); 11] = [
    ("a loop", "(define (run) (run))"),
    (
        "numbers",
        "(define (count n) (count (+ n 1))) (define (run) (count 0))",
    ),
    (
        "waiting calls",
        "(define (sum n) (if (= n 0) 0 (+ n (sum (- n 1))))) (define (run) (sum 9000) (run))",
    ),
    (
        "map and fold",
        "(define numbers (iota 1000))
         (define (run) (fold + 0 (map (lambda (n) (* n 2)) numbers)) (run))",
    ),
    (
        "sort by a function",
        "(define numbers (iota 1000))
         (define (run) (sort numbers (lambda (one other) (> one other))) (run))",
    ),
    (
        "tables",
        "(define (fill held n) (if (= n 0) held (fill (put held :a n) (- n 1))))
         (define (run) (fill (table :a 1 :b 2 :c 3 :d 4) 100) (run))",
    ),
    (
        "errors that a clause takes",
        "(define (run) (guard (e (#t (error-object-message e))) (error \"no tab\" 3)) (run))",
    ),
    (
        "short texts",
        "(define (run) (string-append \"tab \" (number->string 12)) (run))",
    ),
    (
        "a search in a long text",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"aaaaaaaaaaaaaaab\" 16))
         (define (run) (string-contains text \"aaaaaaaaaaaaaaaa\") (run))",
    ),
    (
        "a long text in capital letters",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"abcdefghijkl\" 18))
         (define (run) (string-upcase text) (run))",
    ),
    (
        "one comparison of long lists",
        "(define one (iota 200000)) (define other (iota 200000))
         (define (run) (equal? (list one one one) (list other other other)) (run))",
    ),
];

const LONGEST_CALLS: [(&str, &str); 8] = [
    (
        "sort",
        "(define numbers (iota 40000)) (define (run) (sort numbers >))",
    ),
    (
        "equal?",
        "(define one (iota 200000)) (define other (iota 200000))
         (define (run) (equal? (list one one) (list other other)))",
    ),
    (
        "append",
        "(define one (iota 200000)) (define (run) (append one one '()))",
    ),
    (
        "string-append",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"abcdefghijklmno\" 18))
         (define (run) (string-append text text text text))",
    ),
    (
        "string-upcase",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"abcdefghijklmno\" 19))
         (define (run) (string-upcase text))",
    ),
    (
        "string-downcase",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"ABCDEFGHIJKLMNO\" 19))
         (define (run) (string-downcase text))",
    ),
    (
        "string-upcase without ASCII",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"éèêëàá한\" 19))
         (define (run) (string-upcase text))",
    ),
    (
        "string-downcase without ASCII",
        "(define (grow text left) (if (= left 0) text (grow (string-append text text) (- left 1))))
         (define text (grow \"ÉÈÊËÀΣ한\" 19))
         (define (run) (string-downcase text))",
    ),
];

enum Fault {
    NotALanguage(NotALanguage),
    NotLoaded(Vec<Failure>),
    NothingToMeasure,
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotALanguage(cause) => write!(formatter, "{cause}"),
            Self::NotLoaded(failures) => failures
                .iter()
                .try_for_each(|failure| writeln!(formatter, "{failure}")),
            Self::NothingToMeasure => formatter.write_str("the program gave no function"),
        }
    }
}

struct Measured {
    end: String,
    spent: Spent,
    slices: Vec<Duration>,
}

fn language() -> Result<Language, NotALanguage> {
    let measure = Offer {
        name: "measure".to_owned(),
        allowed: Group::Loading,
        shape: Shape {
            needed: vec![Parameter::new("function", Takes::Function)],
            ..Shape::default()
        },
        gives: "#t".to_owned(),
        sentence: "Measures a function.".to_owned(),
        example: String::new(),
    };
    Language::with(vec![measure], Vec::new())
}

fn loaded(program: &str) -> Result<(Configuration, Function), Fault> {
    let language = language().map_err(Fault::NotALanguage)?;
    let mut reading = Reading::starting_at(&language, "init.scm");
    reading.give(Content::Bytes(
        format!("{program} (measure run)").into_bytes(),
    ));
    let mut loading = reading.end().map_err(Fault::NotLoaded)?;
    let mut measured = None;
    loop {
        match loading.advance(STEPS_OF_A_SLICE) {
            Turn::Paused => {}
            Turn::Asked(call) => {
                measured = call
                    .arguments
                    .iter()
                    .find_map(|argument| match argument.data {
                        Data::Function(function) => Some(function),
                        Data::Boolean(_)
                        | Data::Integer(_)
                        | Data::Decimal(_)
                        | Data::Symbol(_)
                        | Data::Text(_)
                        | Data::List(_)
                        | Data::Table(_)
                        | Data::Object(_)
                        | Data::Refusal(_)
                        | Data::Other(_) => None,
                    });
                loading.reply(Reply::Value(Data::Boolean(true)));
            }
            Turn::Ended(Err(failure)) => return Err(Fault::NotLoaded(vec![failure])),
            Turn::Ended(Ok(_)) => break,
        }
    }
    loading.end().zip(measured).ok_or(Fault::NothingToMeasure)
}

fn run(configuration: &mut Configuration, (function, purpose): (Function, Purpose)) -> Measured {
    let mut evaluation = Evaluation::of(function, purpose, Vec::new());
    let mut slices = Vec::new();
    loop {
        let began = Instant::now();
        let turn = evaluation.advance(configuration, STEPS_OF_A_SLICE);
        slices.push(began.elapsed());
        if let Turn::Ended(result) = turn {
            let spent = evaluation.spent();
            let began = Instant::now();
            drop(evaluation);
            slices.push(began.elapsed());
            return Measured {
                end: result.map_or_else(|failure| failure.kind.to_string(), |_| "a value".into()),
                spent,
                slices,
            };
        }
    }
}

fn shortest_of(runs: &[Measured]) -> Vec<Duration> {
    let count = runs.iter().map(|run| run.slices.len()).max().unwrap_or(0);
    (0..count)
        .filter_map(|place| runs.iter().filter_map(|run| run.slices.get(place)).min())
        .copied()
        .collect()
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1_000.0
}

fn measure(name: &str, program: &str, purpose: Purpose) -> Result<(), Fault> {
    let (mut configuration, function) = loaded(program)?;
    let runs = (0..RUNS)
        .map(|_| run(&mut configuration, (function, purpose)))
        .collect::<Vec<_>>();
    let slices = shortest_of(&runs);
    let whole = milliseconds(slices.iter().sum());
    let longest = milliseconds(slices.iter().max().copied().unwrap_or_default());
    if let Some(Measured { end, spent, .. }) = runs.first() {
        println!(
            "{name:32}{end:14}{:>10}{:>12}{whole:>10.2}{longest:>10.2}",
            spent.steps, spent.bytes
        );
    }
    Ok(())
}

fn measure_all() -> Result<(), Fault> {
    let columns = format!(
        "{:14}{:>10}{:>12}{:>10}{:>10}",
        "ends with", "steps", "bytes", "whole ms", "slice ms"
    );
    for (title, purpose) in [
        ("A part", Purpose::Building),
        ("A command", Purpose::Running),
    ] {
        println!("{title:32}{columns}");
        for (name, program) in EVALUATIONS_AT_A_LIMIT {
            measure(name, program, purpose)?;
        }
        println!();
    }
    println!("{:32}{columns}", "The longest call in a command");
    for (name, program) in LONGEST_CALLS {
        measure(name, program, Purpose::Running)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match measure_all() {
        Ok(()) => ExitCode::SUCCESS,
        Err(fault) => {
            eprintln!("{fault}");
            ExitCode::FAILURE
        }
    }
}
