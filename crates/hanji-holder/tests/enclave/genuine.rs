use hanji_holder::enclave::{Enclave, Failure, KeyKind, Question};
use hanji_trust::{Signature, SigningKey};

struct Key {
    wrapped: Vec<u8>,
    public: SigningKey,
}

fn enclave() -> Enclave {
    Enclave::reached_by(std::env::var_os("HANJI_ENCLAVE").unwrap().into())
}

fn new_key(kind: KeyKind) -> Key {
    let wrapped = enclave().make_a_key(kind).unwrap();
    let public = SigningKey::from_bytes(enclave().public_key(&wrapped).unwrap()).unwrap();
    Key { wrapped, public }
}

#[test]
#[ignore = "needs a Secure Enclave and the path of the built program in HANJI_ENCLAVE"]
fn with_a_secure_enclave_the_answer_of_a_device_verifies_with_its_device_key_alone() {
    assert!(enclave().is_there().unwrap());
    let (device, approval) = (new_key(KeyKind::Device), new_key(KeyKind::Approval));
    let signature = Signature::from_bytes(enclave().sign(&device.wrapped, b"a challenge").unwrap());
    assert!(device.public.signed(b"a challenge", &signature));
    assert!(!approval.public.signed(b"a challenge", &signature));
}

#[test]
#[ignore = "needs a Secure Enclave and the path of the built program in HANJI_ENCLAVE"]
fn with_a_secure_enclave_a_damaged_key_is_not_restored() {
    let mut wrapped = new_key(KeyKind::Device).wrapped;
    wrapped.truncate(wrapped.len() / 2);
    let failure = enclave().public_key(&wrapped).unwrap_err();
    assert!(matches!(failure, Failure::NotRestored(_)), "{failure:?}");
}

#[test]
#[ignore = "needs a computer without a Secure Enclave and the path of the built program in HANJI_ENCLAVE"]
fn without_a_secure_enclave_no_key_is_made() {
    assert!(!enclave().is_there().unwrap());
    for kind in [KeyKind::Device, KeyKind::Approval] {
        let failure = enclave().make_a_key(kind).unwrap_err();
        assert_eq!(failure.to_string(), "no secure enclave");
    }
}

#[test]
#[ignore = "needs a person who confirms, a Secure Enclave and the path of the built program in HANJI_ENCLAVE"]
fn with_a_person_who_confirms_an_approval_verifies_with_the_approval_key_alone() {
    let (device, approval) = (new_key(KeyKind::Device), new_key(KeyKind::Approval));
    let question = Question {
        reason: "confirm this test of hanji".to_owned(),
        message: b"an approval".to_vec(),
    };
    let signed = enclave().sign_after_asking(&approval.wrapped, &question);
    let signature = Signature::from_bytes(signed.unwrap());
    assert!(approval.public.signed(b"an approval", &signature));
    assert!(!device.public.signed(b"an approval", &signature));
}

#[test]
#[ignore = "needs a person who cancels, a Secure Enclave and the path of the built program in HANJI_ENCLAVE"]
fn with_a_person_who_cancels_nothing_is_signed() {
    let approval = new_key(KeyKind::Approval);
    let question = Question {
        reason: "cancel this test of hanji".to_owned(),
        message: b"an approval".to_vec(),
    };
    let signed = enclave().sign_after_asking(&approval.wrapped, &question);
    assert!(
        matches!(signed, Err(Failure::NotConfirmed(_))),
        "{signed:?}"
    );
}
