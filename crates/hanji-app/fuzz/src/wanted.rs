use hanji_lisp::Takes;

const NUMBERS: [&str; 10] = [
    "1",
    "0",
    "-1",
    "3",
    "100",
    "0.5",
    "-0.0",
    "1000000",
    "9223372036854775807",
    "-9223372036854775808",
];
const STRINGS: [&str; 9] = [
    "\"a\"",
    "\"\"",
    "\"~/work\"",
    "\"cmd+shift+9\"",
    "\"#808080\"",
    "\"한\\n\u{1F600}\"",
    "(doubled \"0123456789abcdef\" 8)",
    "(doubled \"0123456789abcdef\" 12)",
    "(doubled \"0123456789abcdef\" 13)",
];
const LISTS: [&str; 7] = [
    "'(1 2 3)",
    "'()",
    "'(\"a\" \"b\")",
    "'((a 1) (b 2))",
    "'(a (b (c)))",
    "(iota 1000)",
    "(nested 10000)",
];
const LISTS_OF_PAIRS: [&str; 3] = ["'((a 1) (b 2))", "'()", "'((1 . 2) (\"a\" . b))"];
const PAIRS: [&str; 3] = ["'(1 . 2)", "'(1 2)", "(cons a b)"];
const TABLES: [&str; 3] = [
    "(table :a 1)",
    "(table)",
    "(table :tabs '() :a (table :name \"a\"))",
];
const SYMBOLS: [&str; 5] = ["'held", "'a", "'command-0", ":a", "'missing"];
const PROPERTIES: [&str; 3] = [":a", ":name", ":tabs"];
const FUNCTIONS: [&str; 10] = [
    "(lambda (a) a)",
    "f",
    "(lambda (a b) (+ a b))",
    "(lambda a a)",
    "(lambda () 1)",
    "(lambda (a) (raise a))",
    "car",
    "list",
    "<",
    "equal?",
];
const BOOLEANS: [&str; 2] = ["#t", "#f"];
const FAILURES: [&str; 2] = [
    "(guard (e (#t e)) (error \"no tab\" 3))",
    "(guard (e (#t e)) (car '()))",
];
const REFUSALS: [&str; 1] = ["(guard (e (#t e)) (close-tab 1))"];
const NODES: [&str; 3] = ["(text \"a\")", "(row)", "(column (text \"a\") (drawer))"];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Wanted {
    pub constants: Vec<String>,
    results: &'static [&'static str],
}

fn wanted(constants: &[&str], results: &'static [&'static str]) -> Wanted {
    Wanted {
        constants: constants
            .iter()
            .map(|constant| (*constant).to_owned())
            .collect(),
        results,
    }
}

impl Wanted {
    pub fn anything() -> Self {
        let constants = [
            BOOLEANS.as_slice(),
            &NUMBERS,
            &STRINGS,
            &LISTS,
            &PAIRS,
            &TABLES,
            &SYMBOLS,
            &FUNCTIONS,
            &FAILURES,
        ]
        .concat();
        wanted(&constants, &[""])
    }

    pub fn node() -> Self {
        wanted(&NODES, &["a node"])
    }

    pub fn number() -> Self {
        wanted(&NUMBERS, &["a number", "a whole number", "an integer"])
    }

    pub fn string() -> Self {
        wanted(&STRINGS, &["a string"])
    }

    pub fn list() -> Self {
        wanted(&LISTS, &["a list"])
    }

    pub fn property() -> Self {
        wanted(&PROPERTIES, &[])
    }

    pub fn function() -> Self {
        wanted(&FUNCTIONS, &["a function"])
    }

    fn symbol() -> Self {
        wanted(&SYMBOLS, &["a symbol"])
    }

    fn table() -> Self {
        wanted(&TABLES, &["a table", "the table"])
    }

    pub fn by(takes: &Takes) -> Self {
        match takes {
            Takes::Anything | Takes::Data { .. } => Self::anything(),
            Takes::Boolean => wanted(&BOOLEANS, &["#t"]),
            Takes::Integer { least, most } => Self::number_of([
                1.clamp(*least, *most).to_string(),
                least.to_string(),
                most.to_string(),
                least.saturating_sub(1).to_string(),
                most.saturating_add(1).to_string(),
            ]),
            Takes::Number { least, most } => Self::number_of([
                format!("{:?}", least.midpoint(*most)),
                format!("{least:?}"),
                format!("{most:?}"),
                format!("{:?}", least - 0.5),
                format!("{:?}", most + 0.5),
            ]),
            Takes::Text { .. } => Self::string(),
            Takes::Texts => wanted(
                &["'(\"claude\" \"--resume\")", "'()", "'(\"a\" 1)"],
                &["a list of strings"],
            ),
            Takes::Symbol => Self::symbol(),
            Takes::OneOf(words) => Self {
                constants: words.clone(),
                results: &[],
            },
            Takes::Table => Self::table(),
            Takes::Function => Self::function(),
            Takes::Object(_) => Self::node(),
        }
    }

    fn number_of(constants: [String; 5]) -> Self {
        Self {
            constants: constants.to_vec(),
            ..Self::number()
        }
    }

    pub fn named(word: &str) -> Option<Self> {
        match word {
            "value" | "first" | "rest" | "value-when-missing" => Some(Self::anything()),
            "number" | "divisor" | "count" | "place" | "start" | "end" | "step" => {
                Some(Self::number())
            }
            "string" | "text" | "part" | "separator" | "message" => Some(Self::string()),
            "list" => Some(Self::list()),
            "list-of-pairs" => Some(wanted(&LISTS_OF_PAIRS, &["a list"])),
            "pair" => Some(wanted(&PAIRS, &["a pair"])),
            "function" | "test" | "before?" => Some(Self::function()),
            "table" => Some(Self::table()),
            "symbol" => Some(Self::symbol()),
            ":name" => Some(Self::property()),
            "error" => Some(wanted(&FAILURES, &["an error"])),
            "refusal" => Some(wanted(&REFUSALS, &["a refusal"])),
            _ => None,
        }
    }

    pub fn or_false(mut self) -> Self {
        self.constants.push("#f".to_owned());
        self
    }

    pub fn is_given_by(&self, gives: &str) -> bool {
        self.results.iter().any(|result| gives.starts_with(result))
    }
}

#[cfg(test)]
mod tests {
    use super::Wanted;
    use hanji_lisp::Takes;

    #[test]
    fn a_number_is_wanted_at_its_bounds_and_past_them() {
        let place = Wanted::by(&Takes::Integer { least: 1, most: 9 });
        assert_eq!(place.constants, ["1", "1", "9", "0", "10"]);
        let size = Wanted::by(&Takes::Number {
            least: 6.0,
            most: 72.0,
        });
        assert_eq!(size.constants, ["39.0", "6.0", "72.0", "5.5", "72.5"]);
    }

    #[test]
    fn a_wanted_value_is_given_by_a_function_of_its_kind() {
        assert!(Wanted::number().is_given_by("a whole number"));
        assert!(!Wanted::number().is_given_by("a string"));
        assert!(Wanted::anything().is_given_by("a string"));
        assert!(!Wanted::property().is_given_by("a symbol"));
    }
}
