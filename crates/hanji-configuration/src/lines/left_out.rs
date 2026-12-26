use hanji_lisp::{Failure, Place};

use crate::complaint::Complaint;

pub const MOST_LISTED: usize = 100;

#[derive(Clone, PartialEq, Debug)]
pub struct LeftOut {
    pub failure: Failure,
    pub nearest: Option<String>,
}

#[must_use]
pub fn told_of_those_not_listed(count: usize) -> Option<String> {
    let others = count.saturating_sub(MOST_LISTED);
    (others > 0).then(|| format!("lines left out that are not listed here: {others}"))
}

impl LeftOut {
    #[must_use]
    pub fn at(place: &Place, complaint: Complaint) -> Box<Self> {
        Box::new(Self {
            failure: complaint.failure(|_| place.clone()),
            nearest: None,
        })
    }

    #[must_use]
    pub fn with_the_nearest(self, nearest: Option<String>) -> Box<Self> {
        Box::new(Self { nearest, ..self })
    }
}
