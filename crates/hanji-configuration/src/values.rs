use hanji_lisp::Data;

#[derive(Clone, PartialEq, Debug)]
struct Value {
    name: String,
    first: Data,
    now: Data,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Values {
    held: Vec<Value>,
}

impl Values {
    pub fn declare(&mut self, name: &str, first: &Data) {
        if self.read(name).is_none() {
            self.held.push(Value {
                name: name.to_owned(),
                first: first.clone(),
                now: first.clone(),
            });
        }
    }

    pub fn keep_what_was_set_in(&mut self, before: &Self) {
        for value in &mut self.held {
            let same = before
                .held
                .iter()
                .find(|old| old.name == value.name && old.first == value.first);
            if let Some(old) = same {
                value.now = old.now.clone();
            }
        }
    }

    #[must_use]
    pub fn read(&self, name: &str) -> Option<&Data> {
        self.held
            .iter()
            .find(|value| value.name == name)
            .map(|value| &value.now)
    }

    pub fn set(&mut self, name: &str, new: Data) {
        if let Some(value) = self.held.iter_mut().find(|value| value.name == name) {
            value.now = new;
        }
    }

    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.held.iter().map(|value| value.name.clone()).collect()
    }
}
