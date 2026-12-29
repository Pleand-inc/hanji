#![cfg(test)]

use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::{FromViewer, Secret};

use crate::samples::{
    REQUEST, changes_of_the_tabs, message, reports, what_an_attached_viewer_sends,
    what_an_attached_viewer_sends_of_terminals, without_its_length,
};

fn has_its_bytes_and_is_read_from_them(
    samples: Vec<(FromViewer, u8, &'static [u8])>,
    purpose: Purpose,
) {
    for (sent, kind, body) in samples {
        let bytes = message(kind, body);
        assert_eq!(sent.to_bytes().unwrap(), bytes, "{sent:?}");
        assert_eq!(
            FromViewer::read(without_its_length(&bytes), purpose),
            Ok(sent)
        );
    }
}

#[test]
fn each_change_of_the_tabs_carries_what_its_request_names() {
    has_its_bytes_and_is_read_from_them(changes_of_the_tabs(), Purpose::Attach);
}

#[test]
fn each_message_on_a_terminal_on_the_colours_and_on_the_quick_terminal_carries_its_fields() {
    has_its_bytes_and_is_read_from_them(
        what_an_attached_viewer_sends_of_terminals(),
        Purpose::Attach,
    );
}

#[test]
fn a_session_the_texts_of_a_tab_a_sent_text_and_each_result_of_a_start_are_reported() {
    has_its_bytes_and_is_read_from_them(reports(), Purpose::Report);
}

#[test]
fn a_message_that_waits_for_an_answer_gives_its_number() {
    let sent = [what_an_attached_viewer_sends(), reports()].concat();
    for (sent, kind, _) in sent {
        let expected = [2, 3, 4, 9, 11, 12, 13, 14, 15]
            .contains(&kind)
            .then_some(REQUEST);
        assert_eq!(sent.request(), expected, "{sent:?}");
    }
}

#[test]
fn a_secret_is_not_printed() {
    let secret = Secret::new("s3cr3t-7f".to_owned());
    assert_eq!(format!("{secret:?}"), "Secret");
    assert_eq!(secret.text(), "s3cr3t-7f");
}
