pub const SECONDS_OF_A_PLACE: u64 = 7_776_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    WhileClosed,
    WithoutProof,
    WithProof,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InThePersonalGroup {
    Stranger,
    Member,
    Removed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InTheOrganisation {
    Stranger,
    PlaceEnded,
    NotLetIn,
    LetIn,
}

#[must_use]
pub fn may_open(
    asked: Asked,
    personal: InThePersonalGroup,
    organisation: InTheOrganisation,
) -> bool {
    match asked {
        Asked::WhileClosed | Asked::WithoutProof => false,
        Asked::WithProof => match personal {
            InThePersonalGroup::Member => true,
            InThePersonalGroup::Removed => false,
            InThePersonalGroup::Stranger => match organisation {
                InTheOrganisation::LetIn => true,
                InTheOrganisation::Stranger
                | InTheOrganisation::PlaceEnded
                | InTheOrganisation::NotLetIn => false,
            },
        },
    }
}

#[must_use]
pub fn approval_counts(
    signer_may_approve: bool,
    signer_is_removed: bool,
    every_removal_keeps_it: bool,
) -> bool {
    signer_may_approve && (!signer_is_removed || every_removal_keeps_it)
}

#[must_use]
pub fn place_holds(signed_at: u64, now: u64) -> bool {
    now <= signed_at || now - signed_at < SECONDS_OF_A_PLACE
}
