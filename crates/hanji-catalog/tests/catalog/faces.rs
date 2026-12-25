#![cfg(test)]

use crate::world::{committed, faults_with};

const FACES: [&str; 9] = [
    "structure.sentences",
    "use",
    "content",
    "states",
    "behavior.sentences",
    "accessibility",
    "userMustKeep",
    "checks.alone",
    "checks.joined",
];

#[test]
fn each_committed_entry_has_one_summary_and_a_sentence_in_each_face() {
    let catalogue = committed();
    let pieces = catalogue.pieces();

    assert_eq!(pieces.len(), 10);
    for (entry, piece) in pieces {
        let structure = piece.structure.value().unwrap();
        let behavior = piece.behavior.value().unwrap();
        let checks = piece.checks.value().unwrap();
        assert!(piece.summary.value().is_some(), "{entry}");
        for face in [
            &structure.sentences,
            &piece.usage,
            &piece.content,
            &piece.states,
            &behavior.sentences,
            &piece.accessibility,
            &piece.user_must_keep,
            &checks.alone,
            &checks.joined,
        ] {
            assert!(!face.items().is_empty(), "{entry}");
        }
    }
}

#[test]
fn a_face_without_a_sentence_is_named_with_its_entry() {
    for face in FACES {
        let path = format!("components/C-1/{}", face.replace('.', "/"));
        let faults = faults_with(&path, "[]");

        assert_eq!(
            faults,
            [format!("C-1 (Row of the list): `{face}` has no sentence")]
        );
    }
}

#[test]
fn a_summary_of_two_sentences_is_named_with_its_entry() {
    let sentence = r#"{ "text": "One tab.", "points": [] }"#;
    let faults = faults_with(
        "components/C-1/summary",
        &format!("[{sentence}, {sentence}]"),
    );

    assert_eq!(
        faults,
        ["C-1 (Row of the list): the value of `summary` does not fit"]
    );
}
