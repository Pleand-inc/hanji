use crate::look::Look;
use crate::look_table::LookNumber;

#[derive(Debug, Default)]
pub struct Pen {
    look: Look,
    number: Option<LookNumber>,
    number_of_an_emptied_cell: Option<LookNumber>,
}

impl Pen {
    pub fn with(look: Look) -> Self {
        Self {
            look,
            ..Self::default()
        }
    }

    pub fn look(&self) -> Look {
        self.look
    }

    pub fn number(&self) -> Option<LookNumber> {
        self.number
    }

    pub fn number_of_an_emptied_cell(&self) -> Option<LookNumber> {
        self.number_of_an_emptied_cell
    }

    pub fn keep_the_number(&mut self, number: LookNumber) {
        self.number = Some(number);
    }

    pub fn keep_the_number_of_an_emptied_cell(&mut self, number: LookNumber) {
        self.number_of_an_emptied_cell = Some(number);
    }

    pub fn forget_the_numbers(&mut self) {
        self.number = None;
        self.number_of_an_emptied_cell = None;
    }
}
