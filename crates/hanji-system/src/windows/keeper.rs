use std::io::Write;
use std::time::Duration;

use conpty_oxide::blocking::Child;
use crossbeam_channel::{Receiver, Sender, bounded, select, unbounded};

use super::process::{Order, Program};
use crate::{End, Waker};

const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(20);
const NO_STATUS_WAS_TOLD: i32 = -1;

#[derive(Debug)]
pub struct Keeper {
    child: Child,
    pub program: Program,
    orders: Receiver<Order>,
    pub hung_up: Receiver<()>,
    ends: Sender<End>,
    runs: Sender<()>,
    at_its_end: Waker,
}

impl Keeper {
    pub fn of(child: Child, at_its_end: Waker) -> Self {
        let (to_the_keeper, orders) = unbounded();
        let (hangs_up, hung_up) = bounded(1);
        let (ends, end) = bounded(1);
        let (runs, still_runs) = bounded(1);
        Self {
            program: Program {
                number: child.id().cast_signed(),
                orders: to_the_keeper,
                hangs_up,
                end,
                runs: still_runs,
            },
            child,
            orders,
            hung_up,
            ends,
            runs,
            at_its_end,
        }
    }

    fn kill(&mut self) {
        self.child.kill().unwrap_or_else(drop);
    }

    fn until_the_output_is_over(&mut self) -> Option<Sender<Vec<u8>>> {
        loop {
            match self.orders.recv().ok()? {
                Order::Kill => self.kill(),
                Order::TheOutputIsOver { printed } => return Some(printed),
            }
        }
    }

    fn until_the_program_ended(&mut self) -> End {
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => return End::Status(status.code().cast_signed()),
                Ok(None) => {}
                Err(_) => return End::Status(NO_STATUS_WAS_TOLD),
            }
            if let Ok(Order::Kill) = self.orders.recv_timeout(BETWEEN_TWO_LOOKS) {
                self.kill();
            }
        }
    }

    pub fn keep(mut self) {
        let printed = self.until_the_output_is_over();
        let end = self.until_the_program_ended();
        drop(self.runs);
        self.ends.try_send(end).unwrap_or_else(drop);
        self.at_its_end.wake().unwrap_or_else(drop);
        drop(printed);
    }
}

pub fn write_until_the_hang_up(
    typed: &Receiver<Vec<u8>>,
    hung_up: &Receiver<()>,
    mut input: impl Write,
) {
    loop {
        select! {
            recv(hung_up) -> _ => return,
            recv(typed) -> piece => {
                if !piece.is_ok_and(|piece| input.write_all(&piece).is_ok()) {
                    return;
                }
            }
        }
    }
}
