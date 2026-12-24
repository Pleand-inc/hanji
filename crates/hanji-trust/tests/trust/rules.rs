#![cfg(test)]

use hanji_trust::{
    Asked, InTheOrganisation, InThePersonalGroup, SECONDS_OF_A_PLACE, approval_counts, may_open,
    place_holds,
};

const ASKED: [Asked; 3] = [Asked::WhileClosed, Asked::WithoutProof, Asked::WithProof];
const PERSONAL: [InThePersonalGroup; 3] = [
    InThePersonalGroup::Stranger,
    InThePersonalGroup::Member,
    InThePersonalGroup::Removed,
];
const ORGANISATION: [InTheOrganisation; 4] = [
    InTheOrganisation::Stranger,
    InTheOrganisation::PlaceEnded,
    InTheOrganisation::NotLetIn,
    InTheOrganisation::LetIn,
];

#[test]
fn a_computer_opens_to_a_proven_member_of_the_personal_group_or_one_of_the_organisation_on_its_list()
 {
    for asked in ASKED {
        for personal in PERSONAL {
            for organisation in ORGANISATION {
                let expected = asked == Asked::WithProof
                    && personal != InThePersonalGroup::Removed
                    && (personal == InThePersonalGroup::Member
                        || organisation == InTheOrganisation::LetIn);
                assert_eq!(
                    may_open(asked, personal, organisation),
                    expected,
                    "{asked:?} {personal:?} {organisation:?}"
                );
            }
        }
    }
}

#[test]
fn an_approval_counts_when_its_signer_may_approve_and_no_removal_drops_it() {
    assert!(approval_counts(true, false, false));
    assert!(approval_counts(true, false, true));
    assert!(approval_counts(true, true, true));
    assert!(!approval_counts(true, true, false));
    for signer_is_removed in [false, true] {
        for every_removal_keeps_it in [false, true] {
            assert!(!approval_counts(
                false,
                signer_is_removed,
                every_removal_keeps_it
            ));
        }
    }
}

#[test]
fn a_place_holds_for_less_than_ninety_days_and_for_any_two_times() {
    let edges = [
        0,
        1,
        SECONDS_OF_A_PLACE - 1,
        SECONDS_OF_A_PLACE,
        SECONDS_OF_A_PLACE + 1,
        u64::MAX - SECONDS_OF_A_PLACE,
        u64::MAX - 1,
        u64::MAX,
    ];
    assert_eq!(SECONDS_OF_A_PLACE, 90 * 24 * 60 * 60);
    for signed_at in edges {
        for now in edges {
            let passed = i128::from(now) - i128::from(signed_at);
            assert_eq!(
                place_holds(signed_at, now),
                passed < i128::from(SECONDS_OF_A_PLACE),
                "from {signed_at} to {now}"
            );
        }
    }
}
