use hanji_lisp::{Described, Group, Hint, Language};
use serde::Serialize;

use crate::configuration::output::{Output, VERSION_OF_THE_JSON};

const AS_JSON: &str = "--json";
const USAGE: &str = "hanji names [--json] [name]";

#[derive(Serialize)]
struct PrintedName {
    name: String,
    arguments: String,
    gives: String,
    allowed: &'static [&'static str],
    sentence: String,
    example: String,
}

#[derive(Serialize)]
struct PrintedNames {
    version: u32,
    names: Vec<PrintedName>,
}

fn evaluations_of(group: Group) -> &'static [&'static str] {
    match group {
        Group::Everywhere => &["loading", "a part", "a command"],
        Group::Loading => &["loading"],
        Group::Building => &["a part"],
        Group::Running => &["a command"],
        Group::LoadingAndRunning => &["loading", "a command"],
        Group::BuildingAndRunning => &["a part", "a command"],
    }
}

fn printed(described: &Described) -> PrintedName {
    PrintedName {
        name: described.name.clone(),
        arguments: described.arguments.clone(),
        gives: described.gives.clone(),
        allowed: evaluations_of(described.allowed),
        sentence: described.sentence.clone(),
        example: described.example.clone(),
    }
}

fn as_lines(name: &PrintedName) -> String {
    let PrintedName {
        name,
        arguments,
        gives,
        allowed,
        sentence,
        example,
    } = name;
    format!(
        "{name}\n  arguments: {arguments}\n  gives: {gives}\n  allowed in: {}\n  {sentence}\n  \
         example: {example}\n",
        allowed.join(", ")
    )
}

fn answer_for(unknown: &str, language: &Language) -> String {
    let answer = match language.hint_for(unknown) {
        Hint::Nearest(nearest) => format!("; the nearest one is `{nearest}`"),
        Hint::InsteadOfAnotherLisp(answer) => format!("; this language has {answer}"),
        Hint::ToldOfAnotherLisp(statement) => format!("; {statement}"),
        Hint::None => String::new(),
    };
    format!("the language does not have the name `{unknown}`{answer}")
}

#[must_use]
pub fn names(arguments: &[String], language: &Language) -> Output {
    let is_as_json = arguments.iter().any(|argument| argument == AS_JSON);
    let mut others = arguments.iter().filter(|argument| *argument != AS_JSON);
    let asked = others.next();
    if let Some(unknown) = others.next() {
        return Output::called_wrongly(&format!("`{unknown}` is one name too many; {USAGE}"));
    }
    let names: Vec<PrintedName> = language
        .names()
        .iter()
        .filter(|described| asked.is_none_or(|name| *name == described.name))
        .map(printed)
        .collect();
    if let Some(unknown) = asked
        && names.is_empty()
    {
        return Output::called_wrongly(&answer_for(unknown, language));
    }
    let mut output = Output::default();
    if is_as_json {
        output.print_as_json(&PrintedNames {
            version: VERSION_OF_THE_JSON,
            names,
        });
    } else {
        for name in &names {
            output.print(&as_lines(name));
        }
    }
    output
}
