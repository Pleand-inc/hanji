use std::io;

use hanji_protocol::trust::ChangeOfTheComputer;
use hanji_system::Ready;

use super::channels::Channels;
use super::engine::Engine;
use super::holder::Holder;
use super::relaying::Relayed;
use crate::carrier::{Happened, NetworkWatch};
use crate::log::Event;

impl<E: Engine> Holder<E> {
    pub fn watches_the_network(&mut self, watch: io::Result<NetworkWatch>) {
        self.channels.network = watch
            .inspect_err(|cause| self.network_is_not_watched(cause))
            .ok();
    }

    fn network_is_not_watched(&mut self, cause: &io::Error) {
        self.log.write(Event::RequestFailed {
            result: "network-not-watched",
            error: Some(cause.into()),
        });
    }

    pub(super) fn hear_the_network(&mut self, ready: &Ready) {
        let Some(mut network) = self
            .channels
            .network
            .take_if(|network| ready.reads(network))
        else {
            return;
        };
        match network.has_changed() {
            Ok(has_changed) => {
                self.channels.network = Some(network);
                if has_changed {
                    self.the_computer_changed(ChangeOfTheComputer::TheNetworkChanged);
                }
            }
            Err(cause) => self.network_is_not_watched(&cause),
        }
    }

    pub(super) fn connects_again(&mut self) {
        self.channels.forget_who_was_replaced();
        self.each_relay(Relayed::connect);
    }

    pub(super) fn the_computer_changed(&mut self, change: ChangeOfTheComputer) {
        match change {
            ChangeOfTheComputer::TheNetworkChanged => self.each_relay(Relayed::the_network_changed),
            ChangeOfTheComputer::ItWoke => self.each_relay(Relayed::the_computer_woke),
        }
    }

    fn each_relay(&mut self, does: fn(&mut Relayed, u64) -> Vec<Happened>) {
        let now = self.acts.milliseconds();
        let Channels { relays, .. } = &mut self.channels;
        let happened = relays
            .iter_mut()
            .map(|(group, relay)| (*group, does(relay, now)))
            .collect::<Vec<_>>();
        for (group, happened) in happened {
            self.take_from_a_relay(group, happened);
        }
    }
}
