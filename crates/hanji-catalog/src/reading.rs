use std::slice;

use crate::catalogue::{
    About, Head, JoiningRule, Numbers, Piece, Scenario, Screen, Sentence, Sentences, Service,
    SharedRule, Slot, Step, Structure, Token,
};
use crate::criteria::is_a_criterion;
use crate::entry::{Entry, Field, Named, ReadEntry};
use crate::entry_fault::EntryFault;
use crate::held::{Held, Others};
use crate::lists::{ListName, numbers_in};

const START_OF_A_COLOR_OF_TEXT: &str = "color-text-";

pub fn has_a_letter(text: &str) -> bool {
    text.contains(char::is_alphabetic)
}

impl ReadEntry {
    fn empty(entry: Entry) -> Self {
        Self {
            entry,
            standing: None,
            about: None,
            faults: Vec::new(),
            fields: Vec::new(),
            sentences: Vec::new(),
        }
    }

    fn of(place: (ListName, usize), head: &Head) -> Self {
        let mut read = Self::empty(Entry::of(place, head));
        read.standing = head.standing.value().copied();
        read.key("number", &head.number);
        read.key("name", &head.name);
        read.key("koreanName", &head.korean_name);
        read.key("standing", &head.standing);
        read.check_the_number();
        read.check_the_names(head);
        read
    }

    fn check_the_number(&mut self) {
        let number = self.entry.number.as_deref();
        if number.is_some_and(|number| ListName::of_the_number(number) != Some(self.entry.list)) {
            self.faults.push(EntryFault::NumberUnfit);
        }
    }

    fn check_the_names(&mut self, head: &Head) {
        if let Some(name) = head.name.value()
            && !head.has_an_english_name()
        {
            self.faults.push(EntryFault::NameUnfit(name.clone()));
        }
        if let Some(name) = head.korean_name.value()
            && head.name_in_hangul().is_none()
        {
            self.faults.push(EntryFault::KoreanNameUnfit(name.clone()));
        }
    }

    fn key<T>(&mut self, key: &str, held: &Held<T>) {
        match held {
            Held::Fits(_) => {}
            Held::Unfit(_) => self.faults.push(EntryFault::ValueUnfit(key.to_owned())),
            Held::Missing => self.faults.push(EntryFault::KeyMissing(key.to_owned())),
        }
    }

    fn misplaced<T>(&mut self, key: &str, held: &Held<T>) {
        match held {
            Held::Fits(_) | Held::Unfit(_) => {
                self.faults.push(EntryFault::KeyUnknown(key.to_owned()));
            }
            Held::Missing => {}
        }
    }

    fn others(&mut self, start: &str, others: &Others) {
        let unknown = others.keys();
        let faults = unknown.map(|key| EntryFault::KeyUnknown(format!("{start}{key}")));
        self.faults.extend(faults);
    }

    fn said(&mut self, key: &str, sentence: &Sentence) {
        self.key(&format!("{key}.text"), &sentence.text);
        self.key(&format!("{key}.points"), &sentence.points);
        self.others(&format!("{key}."), &sentence.others);
        let text = sentence.text.value();
        if text.is_some_and(|text| !has_a_letter(text)) {
            self.faults
                .push(EntryFault::TextWithoutALetter(key.to_owned()));
        }
        self.sentences.push(sentence.clone());
    }

    fn sentence(&mut self, key: &str, held: &Held<Sentence>) {
        self.key(key, held);
        if let Some(sentence) = held.value() {
            self.said(key, sentence);
        }
    }

    fn face(&mut self, key: &str, held: &Sentences) {
        self.key(key, held);
        if held.value().is_some_and(Vec::is_empty) {
            self.faults
                .push(EntryFault::FaceWithoutASentence(key.to_owned()));
        }
        for (place, sentence) in held.items().iter().enumerate() {
            self.said(&format!("{key}[{place}]"), sentence);
        }
    }

    fn names(&mut self, (key, names): (&str, Named), numbers: &[String]) {
        self.fields.push(Field {
            key: key.to_owned(),
            names,
            numbers: numbers.to_vec(),
        });
    }

    fn numbers(&mut self, (key, names): (&str, Named), held: &Numbers) {
        self.key(key, held);
        self.names((key, names), held.items());
    }

    fn number(&mut self, (key, names): (&str, Named), held: &Held<String>) {
        self.key(key, held);
        let numbers = held.value().map_or_default(slice::from_ref);
        self.names((key, names), numbers);
    }
}

impl Service {
    pub(crate) fn read(&self, place: usize) -> ReadEntry {
        let mut read = ReadEntry::of((ListName::Services, place), &self.head);
        read.sentence("who", &self.who);
        read.sentence("what", &self.what);
        read.numbers(("screens", Named::Screens), &self.screens);
        read.others("", &self.others);
        read
    }
}

impl Screen {
    pub(crate) fn read(&self, place: usize) -> ReadEntry {
        let mut read = ReadEntry::of((ListName::Screens, place), &self.head);
        read.sentence("where", &self.place);
        read.numbers(("patterns", Named::Patterns), &self.patterns);
        read.others("", &self.others);
        read
    }
}

impl Step {
    fn read_into(&self, read: &mut ReadEntry, start: &str) {
        read.number(
            (&format!("{start}.target"), Named::Components),
            &self.target,
        );
        read.number((&format!("{start}.input"), Named::Meanings), &self.input);
        read.others(&format!("{start}."), &self.others);
    }
}

impl Scenario {
    pub(crate) fn read(&self, place: usize) -> ReadEntry {
        let mut read = ReadEntry::of((ListName::Scenarios, place), &self.head);
        read.sentence("wants", &self.wants);
        read.key("steps", &self.steps);
        for (place, step) in self.steps.items().iter().enumerate() {
            step.read_into(&mut read, &format!("steps[{place}]"));
        }
        read.numbers(("patterns", Named::Patterns), &self.patterns);
        read.others("", &self.others);
        read
    }
}

impl Slot {
    fn read_into(&self, read: &mut ReadEntry, start: &str) {
        read.key(&format!("{start}.name"), &self.name);
        read.numbers((&format!("{start}.holds"), Named::Components), &self.holds);
        read.numbers((&format!("{start}.allows"), Named::Meanings), &self.allows);
        read.others(&format!("{start}."), &self.others);
    }
}

impl Structure {
    fn read_into(&self, read: &mut ReadEntry) {
        read.face("structure.sentences", &self.sentences);
        read.numbers(("structure.tokens", Named::Tokens), &self.tokens);
        read.key("structure.slots", &self.slots);
        for (place, slot) in self.slots.items().iter().enumerate() {
            slot.read_into(read, &format!("structure.slots[{place}]"));
        }
        read.others("structure.", &self.others);
    }
}

impl Piece {
    pub(crate) fn read(&self, (list, place): (ListName, usize)) -> ReadEntry {
        let mut read = ReadEntry::of((list, place), &self.head);
        read.key("function", &self.function);
        read.key("examples", &self.examples);
        read.sentence("summary", &self.summary);
        read.key("structure", &self.structure);
        if let Some(structure) = self.structure.value() {
            structure.read_into(&mut read);
        }
        read.face("use", &self.usage);
        read.face("content", &self.content);
        read.face("states", &self.states);
        self.read_the_behavior_into(&mut read);
        read.face("accessibility", &self.accessibility);
        read.face("userMustKeep", &self.user_must_keep);
        self.read_the_checks_into(&mut read);
        read.others("", &self.others);
        read
    }

    fn read_the_behavior_into(&self, read: &mut ReadEntry) {
        read.key("behavior", &self.behavior);
        let Some(behavior) = self.behavior.value() else {
            return;
        };
        read.face("behavior.sentences", &behavior.sentences);
        if read.entry.list == ListName::Components {
            read.numbers(("behavior.takes", Named::Meanings), &behavior.takes);
        } else {
            read.misplaced("behavior.takes", &behavior.takes);
        }
        read.others("behavior.", &behavior.others);
    }

    fn read_the_checks_into(&self, read: &mut ReadEntry) {
        read.key("checks", &self.checks);
        let Some(checks) = self.checks.value() else {
            return;
        };
        read.face("checks.alone", &checks.alone);
        read.face("checks.joined", &checks.joined);
        read.others("checks.", &checks.others);
    }
}

impl SharedRule {
    pub(crate) fn read(&self, place: usize) -> ReadEntry {
        let mut read = ReadEntry::of((ListName::SharedRules, place), &self.head);
        read.about = self.about.value().copied();
        read.key("about", &self.about);
        read.sentence("text", &self.text);
        if read.about == Some(About::Accessibility) {
            read.key("criterion", &self.criterion);
            let criterion = self.criterion.value();
            let unknown = criterion.filter(|criterion| !is_a_criterion(criterion));
            read.faults
                .extend(unknown.cloned().map(EntryFault::CriterionUnfit));
        } else {
            read.misplaced("criterion", &self.criterion);
        }
        read.others("", &self.others);
        read
    }
}

impl Token {
    pub(crate) fn read(&self, place: usize) -> ReadEntry {
        let name = self.name.value();
        let mut read = ReadEntry::empty(Entry::of_a_token(place, self));
        read.key("name", &self.name);
        read.check_the_number();
        read.key("use", &self.usage);
        if self.usage.value().is_some_and(|usage| !has_a_letter(usage)) {
            read.faults
                .push(EntryFault::TextWithoutALetter("use".to_owned()));
        }
        let numbers = self.usage.value().map(|usage| numbers_in(usage));
        let numbers = numbers.into_iter().flatten();
        read.faults.extend(numbers.map(EntryFault::NumberInTheUse));
        if name.is_some_and(|name| name.starts_with(START_OF_A_COLOR_OF_TEXT)) {
            read.key("standsOn", &self.stands_on);
        } else {
            read.misplaced("standsOn", &self.stands_on);
        }
        read.others("", &self.others);
        read
    }
}

impl JoiningRule {
    pub(crate) fn read(&self, place: usize) -> ReadEntry {
        let mut read = ReadEntry::of((ListName::JoiningRules, place), &self.head);
        read.sentence("text", &self.text);
        read.numbers(("joins", Named::PatternsAndComponents), &self.joins);
        read.others("", &self.others);
        read
    }
}
