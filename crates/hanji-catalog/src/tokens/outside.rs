use hanji_configuration::color::color_in;
use hanji_configuration::shipped::{Shipped, SourceFile};
use hanji_lisp::{Data, Read, ReadForm, read_forms};

use crate::default_configuration::FILE_OF_THE_TOKENS;
use crate::examples::NotBuilt;
use crate::tokens::fault::{Stray, TokenFault};

const FILE_OF_THE_OPTIONS: &str = "options.scm";
const FILE_OF_THE_EXAMPLES: &str = "examples.scm";
const FILES_THAT_BUILD_NODES: [&str; 7] = [
    "components.scm",
    "agent-list.scm",
    "tab-bar.scm",
    "find-bar.scm",
    "settings-part.scm",
    "first-start.scm",
    "window.scm",
];
const FUNCTIONS_OF_ARITHMETIC: [&str; 14] = [
    "+",
    "-",
    "*",
    "/",
    "quotient",
    "remainder",
    "modulo",
    "abs",
    "min",
    "max",
    "floor",
    "ceiling",
    "round",
    "truncate",
];
const PROPERTY_WITH_A_NUMBER: &str = ":grow";
const SIDES_OF_AN_EXAMPLE: [&str; 2] = [":width", ":height"];

type Found = (Stray, ReadForm);

fn symbol_before(forms: &[ReadForm], place: usize) -> &str {
    let before = place.checked_sub(1).and_then(|before| forms.get(before));
    before.and_then(ReadForm::symbol).unwrap_or_default()
}

fn is_a_number(form: &ReadForm) -> bool {
    matches!(form.read, Read::Atom(Data::Integer(_) | Data::Decimal(_)))
}

fn colors_in(form: &ReadForm) -> Vec<Found> {
    if let Read::Atom(data) = &form.read
        && let Data::Text(text) = data
        && color_in(data).is_ok()
    {
        return vec![(Stray::Color(text.clone()), form.clone())];
    }
    form.forms().iter().flat_map(colors_in).collect()
}

fn numbers_in(form: &ReadForm, may_follow: &[&str]) -> Vec<Found> {
    let mut found = Vec::new();
    let forms = form.forms();
    for (place, inside) in forms.iter().enumerate() {
        if !is_a_number(inside) {
            found.extend(numbers_in(inside, may_follow));
        } else if !may_follow.contains(&symbol_before(forms, place)) {
            found.push((Stray::Number, inside.clone()));
        }
    }
    found
}

fn numbers_in_an_example(form: &ReadForm) -> Vec<Found> {
    let forms = form.forms();
    match forms.first().and_then(ReadForm::symbol) {
        Some("define-window-example") => Vec::new(),
        Some("define-example") => {
            let mut found = Vec::new();
            for (place, inside) in forms.iter().enumerate() {
                if !is_a_number(inside) {
                    found.extend(numbers_in(inside, &[]));
                } else if !SIDES_OF_AN_EXAMPLE.contains(&symbol_before(forms, place)) {
                    found.push((Stray::Number, inside.clone()));
                }
            }
            found
        }
        Some(_) | None => numbers_in(form, &[]),
    }
}

fn computed_in(form: &ReadForm) -> Vec<Found> {
    let word = form.symbol().unwrap_or_default();
    if FUNCTIONS_OF_ARITHMETIC.contains(&word) {
        return vec![(Stray::Arithmetic(word.to_owned()), form.clone())];
    }
    form.forms().iter().flat_map(computed_in).collect()
}

fn strays_in(file: &SourceFile, form: &ReadForm) -> Vec<Found> {
    let name = file.name.as_str();
    let mut found = Vec::new();
    if name != FILE_OF_THE_OPTIONS {
        found.extend(colors_in(form));
    }
    if FILES_THAT_BUILD_NODES.contains(&name) {
        found.extend(numbers_in(form, &[PROPERTY_WITH_A_NUMBER]));
        found.extend(computed_in(form));
    }
    if name == FILE_OF_THE_EXAMPLES {
        found.extend(numbers_in_an_example(form));
    }
    found
}

pub fn faults_of(shipped: &Shipped) -> Result<Vec<TokenFault>, NotBuilt> {
    let mut faults = Vec::new();
    let files = shipped.files.iter();
    for file in files.filter(|file| file.name != FILE_OF_THE_TOKENS) {
        let forms = read_forms(&file.name, &file.text).map_err(NotBuilt::NotRead)?;
        let strays = forms.iter().flat_map(|form| strays_in(file, form));
        faults.extend(strays.map(|(stray, form)| TokenFault::OutsideTheFile {
            stray,
            place: form.place,
        }));
    }
    Ok(faults)
}
