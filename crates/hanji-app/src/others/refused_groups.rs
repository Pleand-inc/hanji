use hanji_holder::carrier::{Cut, Refusal};
use hanji_protocol::trust::StandingOfARelay;
use hanji_trust::{GroupId, GroupKind, Record};

use crate::others::Others;
use crate::others::panel::{Panel, PanelButton, Row};
use crate::others::press::Press;
use crate::others::why_not::{self, WhyNot};

const BYTES_IN_A_PART: usize = 8;
pub(super) const NOT_ADMITTED: WhyNot = WhyNot::RelayRefused(Refusal::GroupNotAdmitted);

fn in_hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0F])
        .filter_map(|digit| char::from_digit(u32::from(digit), 16))
        .collect()
}

fn in_parts(group: GroupId) -> String {
    group
        .bytes()
        .chunks(BYTES_IN_A_PART)
        .map(in_hexadecimal)
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub fn as_the_operator_lists_it(group: GroupId) -> String {
    in_hexadecimal(group.bytes())
}

impl Others {
    pub(super) fn note_whether_the_relay_admits(&mut self, group: GroupId, cut: Option<&Cut>) {
        if matches!(cut, Some(Cut::Refused(Refusal::GroupNotAdmitted))) {
            self.groups_not_admitted.insert(group);
        } else if cut.is_none() {
            self.groups_not_admitted.remove(&group);
        }
    }

    pub(super) fn group_that_the_relay_refuses(&self, kind: GroupKind) -> Option<GroupId> {
        let group = self.trust.record(kind).map(Record::group)?;
        let is_refused = match self.trust.relay(kind) {
            Some(StandingOfARelay::Connected) => false,
            standing => {
                self.groups_not_admitted.contains(&group)
                    || standing.and_then(why_not::of_a_standing) == Some(NOT_ADMITTED)
            }
        };
        is_refused.then_some(group)
    }

    pub(super) fn part_of_the_relay(&self, panel: &mut Panel, kind: GroupKind) {
        if let Some(group) = self.group_that_the_relay_refuses(kind) {
            part_of_a_refused_group(panel, group);
        } else if let Some(why) = self.trust.relay(kind).and_then(why_not::of_a_standing) {
            panel.text(why.text(""));
        }
    }
}

pub(super) fn part_of_a_refused_group(panel: &mut Panel, group: GroupId) {
    panel.row(Row {
        texts: vec![in_parts(group)],
        buttons: vec![PanelButton::other("복사", Press::CopyTheGroup(group))],
        ..Row::of(NOT_ADMITTED.text(""))
    });
}
