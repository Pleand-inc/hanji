#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListName {
    Services,
    Screens,
    Scenarios,
    Patterns,
    Components,
    SharedRules,
    Tokens,
    JoiningRules,
}

impl ListName {
    pub const ALL: [Self; 8] = [
        Self::Services,
        Self::Screens,
        Self::Scenarios,
        Self::Patterns,
        Self::Components,
        Self::SharedRules,
        Self::Tokens,
        Self::JoiningRules,
    ];

    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Services => "services",
            Self::Screens => "screens",
            Self::Scenarios => "scenarios",
            Self::Patterns => "patterns",
            Self::Components => "components",
            Self::SharedRules => "sharedRules",
            Self::Tokens => "tokens",
            Self::JoiningRules => "joiningRules",
        }
    }

    #[must_use]
    pub fn letter(self) -> &'static str {
        match self {
            Self::Services => "G",
            Self::Screens => "V",
            Self::Scenarios => "S",
            Self::Patterns => "P",
            Self::Components => "C",
            Self::SharedRules => "R",
            Self::Tokens => "T",
            Self::JoiningRules => "J",
        }
    }

    #[must_use]
    pub fn of_the_number(number: &str) -> Option<Self> {
        let (letter, count) = number.split_once('-')?;
        let list = Self::ALL.into_iter().find(|list| list.letter() == letter)?;
        let is_a_number = if list == Self::Tokens {
            !count.is_empty()
        } else {
            is_a_count(count)
        };
        is_a_number.then_some(list)
    }
}

fn is_a_count(count: &str) -> bool {
    !count.is_empty() && !count.starts_with('0') && count.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_inside_a_number(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || letter == '-'
}

#[must_use]
pub fn numbers_in(text: &str) -> Vec<String> {
    let mut numbers = Vec::new();
    for word in text.split(|letter| !is_inside_a_number(letter)) {
        let number = word.trim_end_matches('-');
        let is_new = !numbers.iter().any(|known| known == number);
        if is_new && ListName::of_the_number(number).is_some() {
            numbers.push(number.to_owned());
        }
    }
    numbers
}
