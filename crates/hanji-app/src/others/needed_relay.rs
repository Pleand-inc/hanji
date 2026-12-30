use hanji_protocol::trust::OpenRemoval;
use hanji_trust::{GroupKind, Record};

use crate::others::Others;
use crate::others::panel::Panel;
use crate::others::why_not::WhyNot;

impl Others {
    pub(super) fn why_no_relay_is_used(&self) -> Option<WhyNot> {
        if self.relay().is_none() {
            Some(WhyNot::RelayNotNamed)
        } else if self.holder_is_too_old_for_a_relay() {
            Some(WhyNot::OwnHolderIsOlder)
        } else {
            None
        }
    }

    fn was_signed_here(&self, removal: &OpenRemoval) -> bool {
        let own = self.trust.own_device();
        [GroupKind::Personal, GroupKind::Organization]
            .into_iter()
            .filter_map(|kind| self.trust.record(kind))
            .flat_map(Record::statements)
            .any(|statement| {
                *statement.identity().bytes() == removal.statement.0
                    && Some(statement.signer()) == own
            })
    }

    fn wants_a_relay(&self) -> bool {
        let mut removals = self.trust.removals.iter().flatten();
        self.trust.is_open == Some(true)
            || removals.any(|removal| !removal.is_at_the_relay && self.was_signed_here(removal))
    }

    pub(super) fn part_of_the_named_relay(&self, panel: &mut Panel) {
        match (self.relay(), self.why_no_relay_is_used()) {
            (Some(relay), None) => panel.quiet_text(format!("중계 서버 {}", relay.as_written())),
            (Some(_), Some(why)) => panel.text(why.text("")),
            (None, Some(why)) if self.wants_a_relay() => panel.text(why.text("")),
            (None, _) => {}
        }
    }

    pub(super) fn the_organization_was_changed(&mut self) {
        if self.relay().is_none() {
            self.group_with_an_untold_change = self
                .trust
                .record(GroupKind::Organization)
                .map(Record::group);
        }
    }

    pub(super) fn has_an_untold_change(&self) -> bool {
        self.group_with_an_untold_change.is_some_and(|group| {
            self.trust
                .record(GroupKind::Organization)
                .is_some_and(|record| record.group() == group)
        })
    }
}
