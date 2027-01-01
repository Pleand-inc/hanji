#![cfg(test)]

use std::path::Path;

use hanji_app::configuration::tools::Tool;
use hanji_configuration::shipped::Shipped;
use serde::Deserialize;

use crate::world::language;

const FORMS: &str = "define lambda if cond else case when unless and or let let* letrec begin \
                     quote quasiquote unquote unquote-splicing guard";

const ON_VALUES: [&str; 7] = [
    "+ - * / quotient remainder modulo abs min max floor ceiling round truncate = < > <= >= \
     zero? positive? negative? even? odd? number? integer? number->string string->number",
    "not boolean? eq? eqv? equal?",
    "cons car cdr cadr cddr caddr list append reverse length list-ref list-tail memq member \
     assq assoc null? pair? list? map for-each filter fold fold-right find any every iota sort",
    "string? string-length substring string-append string=? string<? string-upcase \
     string-downcase string-contains string-prefix? string-suffix? string-join string-split \
     string-trim symbol? symbol->string",
    "table table? get put has? keys",
    "procedure? apply error raise error-object? error-object-message error-object-irritants \
     error-kind",
    "refused? refusal-reason",
];

const OF_THE_APP: [(&str, [bool; 3]); 6] = [
    (
        "load define-command define-part define-value define-example define-window-example \
         bind-key unbind-key set-options! add-hook",
        [true, false, false],
    ),
    (
        "row column scroll text turning-sign percent at-most tab-bar agent-list agent-terminal \
         drawer terminal-sample",
        [false, true, false],
    ),
    ("claude-command claude-resume-command", [true, false, true]),
    ("value key-of", [false, true, true]),
    (
        "view set-value! open-tab close-tab move-tab name-tab open-drawer close-drawer send-text \
         select-tab focus copy paste scroll-by scroll-to set-font-size! edit-name close-window \
         reload-configuration show-menu used-folders choose-folder open-find \
         open-command-palette open-settings close-settings choose-font save-option start-in edit-configuration \
         open-tab-in-configuration toggle-quick-terminal",
        [false, false, true],
    ),
    ("log-message", [true, true, true]),
];

#[derive(Deserialize)]
struct Listed {
    names: Vec<ListedName>,
}

#[derive(Deserialize)]
struct ListedName {
    name: String,
}

pub fn names_of_the_app_and_where_they_are_allowed() -> Vec<(&'static str, [bool; 3])> {
    OF_THE_APP
        .into_iter()
        .flat_map(|(names, allowed)| names.split_whitespace().map(move |name| (name, allowed)))
        .collect()
}

#[test]
fn the_listed_names_are_those_of_the_spec() {
    let output = Tool::Names.run(
        (&["--json".to_owned()], &mut "".as_bytes()),
        (Path::new("/no-home"), &language(), &Shipped::default()),
    );

    let Listed { names } = serde_json::from_slice(&output.out).unwrap();
    let mut listed: Vec<&str> = names.iter().map(|listed| listed.name.as_str()).collect();
    let mut of_the_spec: Vec<&str> = [FORMS]
        .into_iter()
        .chain(ON_VALUES)
        .chain(OF_THE_APP.map(|(names, _)| names))
        .flat_map(str::split_whitespace)
        .collect();
    listed.sort_unstable();
    of_the_spec.sort_unstable();
    assert_eq!(listed, of_the_spec);
}
