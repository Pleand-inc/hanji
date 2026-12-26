use hanji_lisp::{Failure, Place};

use crate::complaint::Complaint;

#[derive(Clone, PartialEq, Debug)]
pub struct LeftOut {
    pub failure: Failure,
    pub nearest: Option<String>,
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
