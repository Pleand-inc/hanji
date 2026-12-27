use hanji_trust::Statement;

use crate::others::why_not::WhyNot;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct HeldNumber(pub u32);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromHeld {
    IsOpen,
    Came(Vec<u8>),
    Statements(Vec<Statement>),
    IsCut(Option<WhyNot>),
    IsHandedOver,
    IsEnded(WhyNot),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum News {
    Of(HeldNumber, FromHeld),
    Happened(String),
}
