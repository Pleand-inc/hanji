pub mod news;
pub mod panel;
pub mod press;
pub mod texts;
pub mod why_not;

use std::time::Instant;

use hanji_configuration::pipe::told::Key;
use hanji_protocol::relay::RelayHost;
use hanji_system::Interests;
use hanji_trust::DeviceId;

use crate::notices::LastingState;
use crate::others::news::{HeldNumber, News};
use crate::others::panel::{OfTheWindow, Panel};
use crate::others::press::{FromThePanel, Press};
use crate::others::why_not::WhyNot;

#[derive(Debug)]
pub enum Others {}

impl Others {
    pub fn begin_with_the_relay(&mut self, _relay: Option<RelayHost>) {
        match *self {}
    }

    pub fn a_configuration_names(&mut self, _relay: Option<RelayHost>) {
        match *self {}
    }

    pub fn the_holder_speaks(&mut self, _version: u16) {
        match *self {}
    }

    #[must_use]
    pub fn name_of(&self, _device: DeviceId) -> String {
        match *self {}
    }

    pub fn advance(&mut self, _now: Instant) -> Vec<News> {
        match *self {}
    }

    #[must_use]
    pub fn lasting(&self) -> Vec<(LastingState, Option<String>)> {
        match *self {}
    }

    pub fn interests(&self) -> Interests {
        match *self {}
    }

    #[must_use]
    pub fn next_change(&self, _now: Instant) -> Option<Instant> {
        match *self {}
    }

    #[must_use]
    pub fn panel(&self, _window: OfTheWindow) -> Option<Panel> {
        match *self {}
    }

    pub fn open_the_list(&mut self) {
        match *self {}
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        match *self {}
    }

    #[must_use]
    pub fn scrolled(&self) -> f32 {
        match *self {}
    }

    pub fn scroll(&mut self, _down_and_furthest: (f32, f32)) {
        match *self {}
    }

    #[must_use]
    pub fn has_a_field(&self) -> bool {
        match *self {}
    }

    pub fn insert(&mut self, _text: &str) {
        match *self {}
    }

    pub fn compose(&mut self, _text: &str) {
        match *self {}
    }

    pub fn press_a_key(&mut self, _key: &Key) -> Option<FromThePanel> {
        match *self {}
    }

    pub fn press(&mut self, _press: Press) -> Option<FromThePanel> {
        match *self {}
    }

    pub fn close(&mut self) {
        match *self {}
    }

    pub fn call(&mut self, _device: DeviceId) -> Result<HeldNumber, WhyNot> {
        match *self {}
    }

    #[must_use]
    pub fn holds(&self, _number: HeldNumber) -> bool {
        match *self {}
    }

    pub fn keep(&mut self, _number: HeldNumber) {
        match *self {}
    }

    pub fn leave(&mut self, _number: HeldNumber) {
        match *self {}
    }

    pub fn try_at_once(&mut self) {
        match *self {}
    }

    #[must_use]
    pub fn lacks_an_acknowledgement(&self, _number: HeldNumber) -> bool {
        match *self {}
    }

    pub fn write(&mut self, _number: HeldNumber, _bytes: &[u8]) {
        match *self {}
    }

    #[must_use]
    pub fn has_to_go_over(&self, _number: HeldNumber) -> bool {
        match *self {}
    }

    pub fn go_over(&mut self, _number: HeldNumber) {
        match *self {}
    }

    pub fn send_the_frames(&mut self) {
        match *self {}
    }
}
