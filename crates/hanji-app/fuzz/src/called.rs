use hanji_app::configuration::offers;
use hanji_lisp::{Described, Language, Offer, Parameter};
use hanji_lisp_rules::{Purpose, allowed};

use crate::wanted::Wanted;

const NAMES_OF_THE_FORMS: [&str; 20] = [
    "define",
    "lambda",
    "if",
    "cond",
    "case",
    "else",
    "when",
    "unless",
    "and",
    "or",
    "let",
    "let*",
    "letrec",
    "begin",
    "quote",
    "quasiquote",
    "unquote",
    "unquote-splicing",
    "guard",
    "load",
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    One(Wanted),
    Perhaps(Wanted),
    Several(Vec<Wanted>),
    Properties(Vec<(String, Wanted)>),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Called {
    pub name: String,
    pub parts: Vec<Part>,
    gives: String,
}

#[derive(Debug)]
pub struct Table {
    called: Vec<Called>,
}

impl Table {
    pub fn of(language: &Language, purpose: Purpose) -> Self {
        let offers = offers::all();
        let is_offered = |name: &str| offers.iter().any(|offer| offer.name == name);
        let natives = language
            .names()
            .iter()
            .filter(|described| !is_offered(&described.name))
            .map(called_of_the_language);
        let of_the_app = offers
            .iter()
            .filter(|offer| allowed(purpose, offer.allowed))
            .map(called_of_the_app);
        Self {
            called: natives
                .chain(of_the_app)
                .filter(|called| !NAMES_OF_THE_FORMS.contains(&called.name.as_str()))
                .collect(),
        }
    }

    pub fn that_give(&self, wanted: &Wanted) -> Vec<&Called> {
        self.called
            .iter()
            .filter(|called| wanted.is_given_by(&called.gives))
            .collect()
    }
}

fn called_of_the_language(described: &Described) -> Called {
    let mut parts = Vec::new();
    for word in described.arguments.split_whitespace() {
        let name = word.trim_matches(['[', ']']);
        let wanted = Wanted::named(name).unwrap_or_else(Wanted::anything);
        if word == "..." {
            repeat_the_last(&mut parts);
        } else if name == word {
            parts.push(Part::One(wanted));
        } else {
            parts.push(Part::Perhaps(wanted));
        }
    }
    Called {
        name: described.name.clone(),
        parts,
        gives: described.gives.clone(),
    }
}

fn repeat_the_last(parts: &mut Vec<Part>) {
    let Some(Part::One(last)) = parts.pop() else {
        return;
    };
    let property = Wanted::property();
    let repeated = if parts
        .pop_if(|part| *part == Part::One(property.clone()))
        .is_some()
    {
        vec![property, last]
    } else {
        vec![last]
    };
    parts.push(Part::Several(repeated));
}

fn called_of_the_app(offer: &Offer) -> Called {
    let shape = &offer.shape;
    let properties = shape
        .properties
        .iter()
        .map(|property| (property.name.clone(), wanted_as(property)))
        .collect::<Vec<_>>();
    let mut parts = Vec::new();
    if !properties.is_empty() {
        parts.push(Part::Properties(properties));
    }
    parts.extend(shape.needed.iter().map(|one| Part::One(wanted_as(one))));
    parts.extend(
        shape
            .optional
            .iter()
            .map(|one| Part::Perhaps(wanted_as(one))),
    );
    parts.extend(
        shape
            .rest
            .iter()
            .map(|one| Part::Several(vec![wanted_as(one)])),
    );
    Called {
        name: offer.name.clone(),
        parts,
        gives: offer.gives.clone(),
    }
}

fn wanted_as(parameter: &Parameter) -> Wanted {
    let wanted = if parameter.name == "child" {
        Wanted::node()
    } else {
        Wanted::by(&parameter.takes)
    };
    if parameter.or_false {
        wanted.or_false()
    } else {
        wanted
    }
}

#[cfg(test)]
mod tests {
    use super::{Called, NAMES_OF_THE_FORMS, Part, Table};
    use crate::wanted::Wanted;
    use hanji_app::configuration::offers;
    use hanji_lisp_rules::Purpose;

    fn table_for(purpose: Purpose) -> Table {
        Table::of(&offers::language().unwrap(), purpose)
    }

    fn called(table: &Table, name: &str) -> Called {
        let found = table.called.iter().find(|called| called.name == name);
        found.cloned().unwrap()
    }

    #[test]
    fn a_table_holds_the_language_and_what_its_purpose_allows() {
        for (purpose, held, left_out) in [
            (Purpose::Loading, "bind-key", "send-text"),
            (Purpose::Building, "row", "bind-key"),
            (Purpose::Running, "send-text", "row"),
        ] {
            let table = table_for(purpose);
            let holds = |name: &str| table.called.iter().any(|called| called.name == name);
            assert!(holds("car") && holds(held), "{purpose:?}");
            assert!(!holds(left_out) && !holds("if"), "{purpose:?}");
        }
    }

    #[test]
    fn each_word_of_the_arguments_of_the_language_is_known() {
        let offers = offers::all();
        for described in offers::language().unwrap().names() {
            let is_offered = offers.iter().any(|offer| offer.name == described.name);
            if is_offered || NAMES_OF_THE_FORMS.contains(&described.name.as_str()) {
                continue;
            }
            for word in described.arguments.split_whitespace() {
                let name = word.trim_matches(['[', ']']);
                assert!(
                    word == "..." || Wanted::named(name).is_some(),
                    "{} takes {word}",
                    described.name
                );
            }
        }
    }

    #[test]
    fn the_arguments_of_a_function_are_the_kinds_that_it_takes() {
        let table = table_for(Purpose::Running);
        assert_eq!(
            called(&table, "table").parts,
            [Part::Several(vec![Wanted::property(), Wanted::anything()])]
        );
        assert_eq!(
            called(&table, "iota").parts,
            [
                Part::One(Wanted::number()),
                Part::Perhaps(Wanted::number()),
                Part::Perhaps(Wanted::number())
            ]
        );
        assert_eq!(
            called(&table, "map").parts,
            [
                Part::One(Wanted::function()),
                Part::Several(vec![Wanted::list()])
            ]
        );
    }
}
