const MOST_LETTERS_THAT_DIFFER: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum PartName {
    Window,
    TabBar,
    AgentList,
    FindBar,
    Settings,
    FirstStart,
    CommandPalette,
}

impl PartName {
    pub const ALL: [Self; 7] = [
        Self::Window,
        Self::TabBar,
        Self::AgentList,
        Self::FindBar,
        Self::Settings,
        Self::FirstStart,
        Self::CommandPalette,
    ];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Window => ":window",
            Self::TabBar => ":tab-bar",
            Self::AgentList => ":agent-list",
            Self::FindBar => ":find-bar",
            Self::Settings => ":settings",
            Self::FirstStart => ":first-start",
            Self::CommandPalette => ":command-palette",
        }
    }

    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|name| name.word() == word)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayerName {
    Default,
    User,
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

#[must_use]
pub fn nearest_however_far(word: &str, known: &[String]) -> Option<String> {
    let known = known.iter();
    known
        .min_by_key(|name| letters_that_differ(word, name))
        .cloned()
}

#[must_use]
pub fn nearest_to(word: &str, known: &[String]) -> Option<String> {
    let length = word.chars().count();
    let is_near_in_length =
        |name: &&String| name.chars().count().abs_diff(length) <= MOST_LETTERS_THAT_DIFFER;
    known
        .iter()
        .filter(is_near_in_length)
        .map(|name| (letters_that_differ(word, name), name))
        .filter(|(distance, _)| *distance <= MOST_LETTERS_THAT_DIFFER && *distance < length)
        .min()
        .map(|(_, name)| name.clone())
}
