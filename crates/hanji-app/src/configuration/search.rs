use hanji_lisp::Data;

use crate::configuration::view::{or_false, table};

const MOST_MATCHES_THAT_ARE_COUNTED: usize = 10_000;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Search {
    pub text: String,
    pub count: Option<usize>,
    pub place: Option<usize>,
    pub has_more: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AwkwardSearch {
    pub name: &'static str,
    pub search: Search,
}

fn number(count: usize) -> Data {
    Data::Integer(i64::try_from(count).unwrap_or(i64::MAX))
}

impl Search {
    #[must_use]
    pub fn data(&self) -> Data {
        table(vec![
            (":text", Data::Text(self.text.clone())),
            (":count", or_false(self.count.map(number))),
            (":place", or_false(self.place.map(number))),
            (":more", Data::Boolean(self.has_more)),
        ])
    }
}

#[must_use]
pub fn awkward_searches_for_a_word() -> Vec<AwkwardSearch> {
    let for_a_word = Search {
        text: "error".to_owned(),
        ..Search::default()
    };
    vec![
        AwkwardSearch {
            name: "the text `error` and a count that is not known yet",
            search: for_a_word.clone(),
        },
        AwkwardSearch {
            name: "the text `error` and no match",
            search: Search {
                count: Some(0),
                ..for_a_word.clone()
            },
        },
        AwkwardSearch {
            name: "the text `error` and the second of three matches",
            search: Search {
                count: Some(3),
                place: Some(2),
                ..for_a_word.clone()
            },
        },
        AwkwardSearch {
            name: "the text `error` and more matches than are counted",
            search: Search {
                count: Some(MOST_MATCHES_THAT_ARE_COUNTED),
                place: Some(1),
                has_more: true,
                ..for_a_word
            },
        },
    ]
}
