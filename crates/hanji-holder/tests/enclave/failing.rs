use hanji_holder::enclave::{Enclave, Failure, KeyKind};

use crate::world::{Pretended, Told};

fn failure_with(status: &'static str) -> Failure {
    let pretended = Pretended::that_does(&Told {
        seconds: 0,
        status,
        words: "what macOS said\n",
        answer: b"a part of an answer".to_vec(),
    });
    pretended.enclave().make_a_key(KeyKind::Device).unwrap_err()
}

#[test]
fn each_status_is_a_failure_of_its_own_with_what_the_program_said() {
    for (status, expected) in [
        ("10", "the request was not understood: what macOS said"),
        ("11", "no secure enclave"),
        ("12", "the key was not made: what macOS said"),
        ("13", "the key was not restored: what macOS said"),
        ("14", "nobody confirmed the question: what macOS said"),
        ("15", "the enclave did not sign: what macOS said"),
        ("16", "the answer was not written: what macOS said"),
    ] {
        assert_eq!(failure_with(status).to_string(), expected);
    }
}

#[test]
fn a_program_that_ends_in_another_way_gave_no_answer() {
    for status in [
        "1",
        "17",
        #[cfg(unix)]
        "killed",
    ] {
        let failure = failure_with(status);
        assert!(
            matches!(failure, Failure::EndedWithoutAnAnswer(_)),
            "{failure:?}"
        );
    }
}

#[test]
fn a_program_that_is_not_there_is_not_started() {
    let enclave = Enclave::reached_by("/nowhere/hanji-enclave".into());
    assert!(matches!(enclave.is_there(), Err(Failure::NotStarted(_))));
}
