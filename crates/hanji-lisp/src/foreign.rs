#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Instead(&'static str),
    Told(&'static str),
}

const VALUES_THAT_CHANGE: Answer = Answer::Told(
    "no value changes; declare a value with `define-value` and change it with `set-value!`",
);
const NO_MACROS: Answer = Answer::Instead("a function, because the language has no macros");
const NOT_THERE: Answer =
    Answer::Told("the language does not have it and has nothing in its place");

const ANSWERS: [(&[&str], Answer); 13] = [
    (
        &["set!", "set-car!", "set-cdr!", "string-set!", "vector-set!"],
        VALUES_THAT_CHANGE,
    ),
    (
        &["nil"],
        Answer::Instead("`#f` for false, `'()` for the empty list"),
    ),
    (&["t"], Answer::Instead("`#t`")),
    (
        &["defun", "defn", "defvar", "setq"],
        Answer::Instead("`define`"),
    ),
    (&["fn"], Answer::Instead("`lambda`")),
    (&["define-syntax", "defmacro", "let-syntax"], NO_MACROS),
    (
        &["do", "while", "dolist", "loop"],
        Answer::Instead("`let` with a name, `map` or `for-each`"),
    ),
    (
        &["vector", "make-vector", "hash-map", "make-hash-table"],
        Answer::Instead("`list` or `table`"),
    ),
    (
        &[
            "call/cc",
            "call-with-current-continuation",
            "dynamic-wind",
            "condition-case",
        ],
        Answer::Instead("`guard`"),
    ),
    (&["require", "import", "include"], Answer::Instead("`load`")),
    (
        &["display", "print", "format", "message"],
        Answer::Instead("`log-message` with `string-append`"),
    ),
    (&["eval"], NOT_THERE),
    (&["string->symbol"], NOT_THERE),
];

pub fn answer_to(word: &str) -> Option<Answer> {
    ANSWERS
        .iter()
        .find(|(words, _)| words.contains(&word))
        .map(|(_, answer)| *answer)
}

fn letters_that_differ(one: &str, another: &str) -> usize {
    let another: Vec<char> = another.chars().collect();
    let mut distances: Vec<usize> = (0..=another.len()).collect();
    for (row, letter) in one.chars().enumerate() {
        let mut before = row;
        let mut left = row + 1;
        let mut next = vec![left];
        for (other, above) in another.iter().zip(distances.iter().skip(1)) {
            let replaced = before + usize::from(*other != letter);
            left = replaced.min(above + 1).min(left + 1);
            before = *above;
            next.push(left);
        }
        distances = next;
    }
    distances.last().copied().unwrap_or_default()
}

const MOST_LETTERS_THAT_DIFFER: usize = 2;

pub fn nearest_to(word: &str, known: impl Iterator<Item = String>) -> Option<String> {
    let length = word.chars().count();
    known
        .filter(|name| name.chars().count().abs_diff(length) <= MOST_LETTERS_THAT_DIFFER)
        .map(|name| (letters_that_differ(word, &name), name))
        .filter(|(distance, _)| *distance <= MOST_LETTERS_THAT_DIFFER && *distance < length)
        .min()
        .map(|(_, name)| name)
}
