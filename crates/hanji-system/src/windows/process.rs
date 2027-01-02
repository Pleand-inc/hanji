use crossbeam_channel::{Receiver, Sender, TryRecvError};

use crate::{Change, End, WayToEnd};

#[derive(Debug)]
pub enum Order {
    Kill,
    TheOutputIsOver { printed: Sender<Vec<u8>> },
}

#[derive(Clone, Debug)]
pub struct Program {
    pub(super) number: i32,
    pub(super) orders: Sender<Order>,
    pub(super) hangs_up: Sender<()>,
    pub(super) end: Receiver<End>,
    pub(super) runs: Receiver<()>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Group {
    program: Program,
}

impl PartialEq for Program {
    fn eq(&self, other: &Self) -> bool {
        self.orders.same_channel(&other.orders)
    }
}

impl Eq for Program {}

impl Group {
    pub fn kill(&self) {
        self.program.kill();
    }

    #[must_use]
    pub fn is_there(&self) -> bool {
        self.program.is_there()
    }

    #[must_use]
    pub fn has_ended(&self) -> bool {
        !self.is_there()
    }
}

impl Program {
    #[must_use]
    pub fn number(&self) -> i32 {
        self.number
    }

    #[must_use]
    pub fn group(&self) -> Group {
        Group {
            program: self.clone(),
        }
    }

    #[must_use]
    pub fn change(&self) -> Option<Change> {
        self.end.try_recv().ok().map(Change::Ended)
    }

    pub fn go_on(&self) {}

    pub fn kill(&self) {
        self.orders.send(Order::Kill).unwrap_or_else(drop);
    }

    pub fn end_with(&self, foreground: Option<&Group>, way: WayToEnd) {
        match way {
            WayToEnd::HangUp => self.hangs_up.try_send(()).unwrap_or_else(drop),
            WayToEnd::Kill => self.kill(),
        }
        if let Some(group) = foreground.filter(|group| group.program != *self) {
            group.program.end_with(None, way);
        }
    }

    #[must_use]
    pub fn is_there(&self) -> bool {
        self.runs.try_recv() == Err(TryRecvError::Empty)
    }
}
