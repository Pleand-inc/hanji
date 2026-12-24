use std::str;

use hanji_app::configuration::offers;
use hanji_lisp::{Content, Failure, Kind, Language, MOST_BYTES_IN_A_FILE, Reading, formatted};

use crate::fault::{Fault, demand, demand_not_internal};
use crate::pieces::pieces_of;

const FILE: &str = "init.scm";
const MOST_FAILURES_TOLD: usize = 100;

pub fn read_a_file(bytes: &[u8]) -> Result<(), Fault> {
    if bytes.len() > MOST_BYTES_IN_A_FILE {
        return Ok(());
    }
    let language = offers::language().map_err(Fault::NoLanguage)?;
    let told = failures_of(&language, bytes)?;
    let Ok(text) = str::from_utf8(bytes) else {
        return demand(
            kinds_of(&told).contains(&Kind::Read),
            "bytes that are no text are not read",
        );
    };
    let once = match formatted(FILE, text) {
        Ok(once) => once,
        Err(failure) => {
            let is_told_by_both =
                kinds_of(&told).contains(&failure.kind) || is_past_the_most_told(&failure, &told);
            demand_not_internal(*failure)?;
            return demand(is_told_by_both, "a text that is not formatted is not read");
        }
    };
    demand(
        pieces_of(text) == pieces_of(&once),
        "a formatted text has the forms and the comments of before",
    )?;
    let twice = formatted(FILE, &once).map_err(Fault::NotReadAgain)?;
    demand(
        once == twice,
        "a formatted text stays as it is when it is formatted again",
    )?;
    if once.len() > MOST_BYTES_IN_A_FILE {
        return Ok(());
    }
    demand(
        kinds_of(&told) == kinds_of(&failures_of(&language, once.as_bytes())?),
        "a formatted text has the failures of before",
    )
}

fn kinds_of(failures: &[Failure]) -> Vec<Kind> {
    failures.iter().map(|failure| failure.kind).collect()
}

fn is_past_the_most_told(failure: &Failure, told: &[Failure]) -> bool {
    let start = |failure: &Failure| (failure.place.line, failure.place.column);
    told.len() == MOST_FAILURES_TOLD && told.iter().all(|one| start(one) <= start(failure))
}

fn failures_of(language: &Language, bytes: &[u8]) -> Result<Vec<Failure>, Fault> {
    let mut reading = Reading::starting_at(language, FILE);
    reading.give(Content::Bytes(bytes.to_vec()));
    while reading.wanted().is_some() {
        reading.give(Content::Missing);
    }
    let failures = reading.end().err().unwrap_or_default();
    for failure in &failures {
        demand_not_internal(failure.clone())?;
    }
    Ok(failures)
}

#[cfg(test)]
mod tests {
    use super::{FILE, MOST_FAILURES_TOLD, failures_of, is_past_the_most_told, read_a_file};
    use hanji_app::configuration::offers;
    use hanji_lisp::formatted;
    use std::fs;
    use std::path::Path;

    #[test]
    fn each_file_of_the_default_configuration_passes() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../configuration");
        for entry in fs::read_dir(folder).unwrap() {
            let file = entry.unwrap().path();
            if let Err(fault) = read_a_file(&fs::read(&file).unwrap()) {
                panic!("{}: {fault}", file.display());
            }
        }
    }

    #[test]
    fn a_text_of_each_notation_passes() {
        let text = "\n\n\n(define   (f a . rest) ; the rest\n\n\n\n `(a ,a ,@rest \"b  \\x41; \n c\" -0.5 #t))\n;; end   ";
        if let Err(fault) = read_a_file(text.as_bytes()) {
            panic!("{fault}");
        }
    }

    #[test]
    fn bytes_that_are_refused_pass() {
        let refused: [&[u8]; 5] = [
            b"(\xFF)",
            b"(car",
            b"#(1)",
            b"(unknown)",
            b"(load \"init.scm\")",
        ];
        for bytes in refused {
            if let Err(fault) = read_a_file(bytes) {
                panic!("{}: {fault}", String::from_utf8_lossy(bytes));
            }
        }
    }

    #[test]
    fn an_error_of_reading_after_the_most_failures_that_are_told_passes() {
        let text = format!("{}(car", "(unknown)\n".repeat(MOST_FAILURES_TOLD));
        if let Err(fault) = read_a_file(text.as_bytes()) {
            panic!("{fault}");
        }
    }

    #[test]
    fn a_failure_is_past_the_most_told_when_all_of_them_stand_before_it() {
        let language = offers::language().unwrap();
        let told =
            |count: usize| failures_of(&language, "(unknown)\n".repeat(count).as_bytes()).unwrap();
        let on_line = |line: usize| {
            let text = format!("{}(car", "\n".repeat(line - 1));
            *formatted(FILE, &text).unwrap_err()
        };
        assert!(is_past_the_most_told(&on_line(101), &told(100)));
        assert!(!is_past_the_most_told(&on_line(100), &told(100)));
        assert!(!is_past_the_most_told(&on_line(101), &told(99)));
    }
}
