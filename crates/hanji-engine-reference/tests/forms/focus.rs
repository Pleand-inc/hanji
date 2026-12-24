#![cfg(test)]

use libghostty_vt::focus::Event;

const FORMS_THAT_THE_TESTS_OF_THE_APP_EXPECT: [(Event, &[u8]); 2] =
    [(Event::Gained, b"\x1B[I"), (Event::Lost, b"\x1B[O")];

#[test]
fn a_change_of_the_focus_has_the_form_that_the_tests_of_the_app_expect() {
    for (event, expected) in FORMS_THAT_THE_TESTS_OF_THE_APP_EXPECT {
        let mut bytes = [0; 8];
        let count = event.encode(&mut bytes).unwrap();
        assert_eq!(&bytes[..count], expected, "{event:?}");
    }
}
