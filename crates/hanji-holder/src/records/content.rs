use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::records::failure::Failure;
use crate::records::form::Records;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kept {
    Tabs,
    Trust,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Standing {
    Saved,
    NotSaved,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Content {
    Tabs(Records),
    Trust(Vec<u8>),
}

impl Content {
    pub(crate) fn kept(&self) -> Kept {
        match self {
            Self::Tabs(_) => Kept::Tabs,
            Self::Trust(_) => Kept::Trust,
        }
    }

    pub(crate) fn tabs(&self) -> Records {
        match self {
            Self::Tabs(records) => records.clone(),
            Self::Trust(_) => Records::default(),
        }
    }

    pub(crate) fn trust(&self) -> Vec<u8> {
        match self {
            Self::Tabs(_) => Vec::new(),
            Self::Trust(trust) => trust.clone(),
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
pub(crate) struct Offered {
    pub(crate) not_after: Instant,
    pub(crate) in_force: Content,
}

#[derive(PartialEq, Eq, Debug)]
pub(crate) struct Save {
    pub(crate) content: Content,
    pub(crate) offered: Option<Offered>,
}

#[derive(Debug)]
pub(crate) struct Outcome {
    pub(crate) kept: Kept,
    pub(crate) result: Result<(), Failure>,
    pub(crate) set_aside: Option<String>,
}
