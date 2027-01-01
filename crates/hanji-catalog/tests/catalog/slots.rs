#![cfg(test)]

use crate::world::{committed, faults_with};

#[test]
fn each_committed_slot_allows_what_its_components_take() {
    let catalogue = committed();
    let mut held = Vec::new();

    for (entry, piece) in catalogue.pieces() {
        for slot in piece.slots() {
            for number in slot.holds.items() {
                let taken = catalogue.component(number).unwrap().takes().unwrap();
                for meaning in taken {
                    assert!(slot.allows.items().contains(meaning), "{entry} {number}");
                    let own = piece.takes();
                    assert!(own.is_none_or(|own| own.contains(meaning)), "{entry}");
                }
                held.push(format!("{} {number}", slot.told()));
            }
        }
    }

    assert_eq!(
        held,
        [
            "list C-4",
            "mark C-2",
            "rows C-1",
            "head C-10",
            "head C-11",
            "foot C-10",
            "end C-3",
            "control C-7",
            "control C-15",
            "control C-16",
            "head C-11",
            "sample C-18",
            "rows C-8",
            "rows C-17",
            "folders C-12",
            "other C-12",
            "foot C-13",
            "rows C-19",
        ]
    );
}

#[test]
fn a_component_in_a_slot_that_does_not_allow_it_is_named_with_the_slot_and_the_meaning() {
    let faults = faults_with("components/C-1/structure/slots/mark/holds", r#"["C-3"]"#);

    assert_eq!(
        faults,
        [
            "C-1 (Row of the list): the slot `mark` holds C-3, which takes R-5, which the slot \
             does not allow",
            "C-1 (Row of the list): the slot `mark` holds C-3, which takes R-5, which the entry \
             does not take",
        ]
    );
}

#[test]
fn a_component_that_leaves_out_what_its_slot_takes_is_named_with_the_slot_and_the_meaning() {
    let faults = faults_with(
        "components/C-4/behavior/takes",
        r#"["R-4", "R-6", "R-13", "R-14"]"#,
    );

    let wanted = [("head", "C-10"), ("head", "C-11"), ("foot", "C-10")].map(|(slot, held)| {
        format!(
            "C-4 (Agent list): the slot `{slot}` holds {held}, which takes R-5, which the entry \
             does not take"
        )
    });
    assert_eq!(faults, wanted);
}
