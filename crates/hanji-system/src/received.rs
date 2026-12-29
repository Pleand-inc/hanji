use crate::Endpoint;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Received {
    Bytes(usize),
    NothingYet,
    TheEnd,
}

#[derive(Debug)]
pub enum Caller {
    LetIn(Endpoint),
    TurnedAway,
    Nobody,
}
