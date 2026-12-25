#![cfg(test)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Json {
    Null,
    Text(String),
    List(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

fn is_called(json: &Json, name: &str) -> bool {
    let Json::Object(held) = json else {
        return false;
    };
    ["number", "name"]
        .iter()
        .any(|key| held.get(*key) == Some(&Json::Text(name.to_owned())))
}

impl Json {
    pub fn read(text: &str) -> Self {
        serde_json::from_str(text).unwrap()
    }

    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap()
    }

    pub fn items(&mut self) -> &mut Vec<Json> {
        let Self::List(items) = self else {
            panic!("no list: {self:?}");
        };
        items
    }

    pub fn entries(&mut self) -> &mut BTreeMap<String, Json> {
        let Self::Object(entries) = self else {
            panic!("no object: {self:?}");
        };
        entries
    }

    fn inside(&mut self, step: &str) -> &mut Json {
        match self {
            Self::Object(entries) => entries.get_mut(step).unwrap(),
            Self::List(items) => {
                let called = items.iter().position(|item| is_called(item, step));
                let place = called.unwrap_or_else(|| step.parse().unwrap());
                items.get_mut(place).unwrap()
            }
            Self::Null | Self::Text(_) => panic!("nothing stands inside at `{step}`"),
        }
    }

    pub fn at(&mut self, path: &str) -> &mut Json {
        path.split('/').fold(self, |json, step| json.inside(step))
    }

    pub fn set(&mut self, path: &str, text: &str) {
        let (above, key) = path.rsplit_once('/').unwrap();
        let entries = self.at(above).entries();
        entries.insert(key.to_owned(), Self::read(text));
    }

    pub fn take_out(&mut self, path: &str) {
        let (above, key) = path.rsplit_once('/').unwrap();
        self.at(above).entries().remove(key).unwrap();
    }
}
