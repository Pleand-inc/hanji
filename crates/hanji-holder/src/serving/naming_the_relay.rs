use hanji_protocol::relay::RelayHost;

use super::apps::Topic;
use super::engine::Engine;
use super::holder::Holder;
use crate::log::Event;

impl<E: Engine> Holder<E> {
    pub(super) fn is_told_the_relay(&mut self, named: Option<RelayHost>) {
        if self.keeping.relay() == named.as_ref() {
            return;
        }
        self.keeping.change_relay(named, self.now);
        self.leave_each_relay();
        self.channels.forget_who_was_replaced();
        self.goes_over_the_relay_that_is_named();
        self.tell_of_the_relays();
        self.acts.tell(Topic::Removals);
    }

    pub(super) fn goes_over_the_relay_that_is_named(&mut self) {
        self.acts.way =
            self.acts
                .reach
                .as_ref()
                .zip(self.keeping.relay())
                .and_then(|(reach, relay)| {
                    (reach.way_to)(relay)
                        .inspect_err(|cause| {
                            self.log.write(Event::RequestFailed {
                                result: cause.result(),
                                error: None,
                            });
                        })
                        .ok()
                });
        self.channels.has_to_look();
    }

    fn leave_each_relay(&mut self) {
        for (group, relay) in std::mem::take(&mut self.channels.relays) {
            relay.end();
            self.channels_over_a_relay_are_lost(group, None);
        }
    }
}
