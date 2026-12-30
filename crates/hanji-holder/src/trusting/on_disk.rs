use hanji_trust::bytes::{Unreadable, array_at_the_start, byte_at_the_start, nothing_is_left};
use hanji_trust::{Files, GroupKind, Keys, Record, Trust};

use super::removals::Removals;

const FORM: u8 = 2;
const FORM_BEFORE_A_MARK_HAD_A_NAME: u8 = 1;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OnDisk {
    pub files: Files,
    pub removals: Removals,
}

fn part(bytes: &[u8]) -> Result<Vec<u8>, Unreadable> {
    let Ok(length) = u32::try_from(bytes.len()) else {
        return Err(Unreadable::TooLong);
    };
    Ok([&length.to_be_bytes(), bytes].concat())
}

fn part_at_the_start(bytes: &[u8]) -> Result<(&[u8], &[u8]), Unreadable> {
    let (length, rest) = array_at_the_start(bytes)?;
    usize::try_from(u32::from_be_bytes(length))
        .ok()
        .and_then(|length| rest.split_at_checked(length))
        .ok_or(Unreadable::CutShort)
}

fn unless_it_is_empty(bytes: &[u8]) -> Option<Vec<u8>> {
    (!bytes.is_empty()).then(|| bytes.to_vec())
}

fn names_the_device(record: &[u8], (kind, own): (GroupKind, &Keys)) -> bool {
    Record::read(record)
        .is_ok_and(|record| record.kind() == kind && record.card_of(own.identity()).is_some())
}

impl OnDisk {
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (form, rest) = byte_at_the_start(bytes)?;
        let removals_in: fn(&[u8]) -> Result<Removals, Unreadable> = match form {
            FORM => Removals::read,
            FORM_BEFORE_A_MARK_HAD_A_NAME => Removals::read_from_before_a_mark_had_a_name,
            other => return Err(Unreadable::NotAValue(other)),
        };
        let (personal, rest) = part_at_the_start(rest)?;
        let (organization, rest) = part_at_the_start(rest)?;
        let (list, rest) = part_at_the_start(rest)?;
        let (removals, rest) = part_at_the_start(rest)?;
        nothing_is_left(rest)?;
        Ok(Self {
            files: Files {
                personal: unless_it_is_empty(personal),
                organization: unless_it_is_empty(organization),
                list: list.to_vec(),
            },
            removals: removals_in(removals)?,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, Unreadable> {
        Ok([
            vec![FORM],
            part(self.files.personal.as_deref().unwrap_or_default())?,
            part(self.files.organization.as_deref().unwrap_or_default())?,
            part(&self.files.list)?,
            part(&self.removals.to_bytes()?)?,
        ]
        .concat())
    }

    #[must_use]
    pub fn trust_of(mut self, own: Keys) -> (Trust, Removals) {
        self.files
            .personal
            .take_if(|record| !names_the_device(record, (GroupKind::Personal, &own)));
        self.files
            .organization
            .take_if(|record| !names_the_device(record, (GroupKind::Organization, &own)));
        let trust =
            Trust::restored(own, &self.files).unwrap_or_else(|_| Trust::of_a_new_device(own));
        self.removals.follow(&trust);
        (trust, self.removals)
    }
}
