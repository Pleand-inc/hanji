use std::time::Instant;

use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::viewer::FromViewer;
use hanji_system::Interests;
use hanji_trust::DeviceId;

use crate::holder::far::Far;
use crate::holder::link::{Happened, Link};
use crate::others::news::HeldNumber;
use crate::others::press::Chosen;

#[derive(Debug)]
pub struct FarHolder {
    pub number: HeldNumber,
    pub device: DeviceId,
    pub far: Far,
}

#[derive(Debug)]
pub enum ShownHolder {
    OfThisComputer(Box<Link>),
    OfAnother(Box<FarHolder>),
}

impl ShownHolder {
    #[must_use]
    pub fn chosen(&self) -> Chosen {
        match self {
            Self::OfThisComputer(_) => Chosen::ThisComputer,
            Self::OfAnother(other) => Chosen::Another(other.device),
        }
    }

    #[must_use]
    pub fn number(&self) -> Option<HeldNumber> {
        match self {
            Self::OfThisComputer(_) => None,
            Self::OfAnother(other) => Some(other.number),
        }
    }

    pub fn far(&mut self) -> Option<&mut FarHolder> {
        match self {
            Self::OfThisComputer(_) => None,
            Self::OfAnother(other) => Some(other),
        }
    }

    #[must_use]
    pub fn version_agreed_with_this_computer(&self) -> Option<u16> {
        match self {
            Self::OfThisComputer(link) => link.agreed_version(),
            Self::OfAnother(_) => None,
        }
    }

    pub fn try_to_attach(&mut self, now: Instant) {
        if let Self::OfThisComputer(link) = self {
            link.try_to_attach(now);
        }
    }

    #[must_use]
    pub fn is_attached(&self) -> bool {
        match self {
            Self::OfThisComputer(link) => link.is_attached(),
            Self::OfAnother(other) => other.far.is_attached(),
        }
    }

    #[must_use]
    pub fn knows_the_quick_terminal(&self) -> bool {
        match self {
            Self::OfThisComputer(link) => link.knows_the_quick_terminal(),
            Self::OfAnother(_) => false,
        }
    }

    #[must_use]
    pub fn brings_a_newer_holder(&self) -> bool {
        match self {
            Self::OfThisComputer(link) => link.brings_a_newer_holder(),
            Self::OfAnother(_) => false,
        }
    }

    #[must_use]
    pub fn takes_input(&self) -> bool {
        match self {
            Self::OfThisComputer(link) => link.takes_input(),
            Self::OfAnother(other) => other.far.takes_input(),
        }
    }

    pub fn next_request(&mut self) -> RequestNumber {
        match self {
            Self::OfThisComputer(link) => link.next_request(),
            Self::OfAnother(other) => other.far.next_request(),
        }
    }

    pub fn send(&mut self, message: FromViewer) {
        match self {
            Self::OfThisComputer(link) => link.send(message),
            Self::OfAnother(other) => other.far.send(message),
        }
    }

    #[must_use]
    pub fn sends_later(&self, request: RequestNumber) -> bool {
        match self {
            Self::OfThisComputer(link) => link.sends_later(request),
            Self::OfAnother(other) => other.far.sends_later(request),
        }
    }

    pub fn send_what_waits(&mut self) {
        match self {
            Self::OfThisComputer(link) => link.send_what_waits(),
            Self::OfAnother(other) => other.far.send_what_waits(),
        }
    }

    pub fn leave_once_it_has_sent(self, by: Instant) {
        match self {
            Self::OfThisComputer(link) => link.leave_once_it_has_sent(by),
            Self::OfAnother(_) => {}
        }
    }

    pub fn advance(&mut self, now: Instant) -> Vec<Happened> {
        match self {
            Self::OfThisComputer(link) => link.advance(now),
            Self::OfAnother(_) => Vec::new(),
        }
    }

    pub fn interests(&self) -> Interests {
        match self {
            Self::OfThisComputer(link) => link.interests(),
            Self::OfAnother(_) => Interests::default(),
        }
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        match self {
            Self::OfThisComputer(link) => link.next_change(),
            Self::OfAnother(_) => None,
        }
    }
}
