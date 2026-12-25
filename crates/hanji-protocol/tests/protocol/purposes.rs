#![cfg(test)]

use hanji_protocol::closing::Reason;
use hanji_protocol::fault::Fault;
use hanji_protocol::kind::KindFromViewer;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::FromViewer;

use crate::samples::{message, reports, what_an_attached_viewer_sends, without_its_length};

fn is_of_another_purpose(samples: Vec<(FromViewer, u8, &'static [u8])>, purpose: Purpose) {
    for (sent, kind, body) in samples {
        let bytes = message(kind, body);
        let fault = FromViewer::read(without_its_length(&bytes), purpose).unwrap_err();
        assert_eq!(fault, Fault::OfAnotherPurpose(sent.kind()));
        assert_eq!(fault.reason(), Reason::MessageMalformed);
    }
}

#[test]
fn each_purpose_takes_its_kinds_alone() {
    let reported = [
        KindFromViewer::Session,
        KindFromViewer::Tell,
        KindFromViewer::SendText,
        KindFromViewer::StartReport,
    ];
    for kind in KindFromViewer::ALL {
        let is_reported = reported.contains(&kind);
        assert_eq!(Purpose::Attach.takes(kind), !is_reported, "{kind:?}");
        assert_eq!(Purpose::Report.takes(kind), is_reported, "{kind:?}");
        assert!(!Purpose::TakeOver.takes(kind), "{kind:?}");
    }
}

#[test]
fn a_message_of_the_other_purpose_is_malformed() {
    is_of_another_purpose(reports(), Purpose::Attach);
    is_of_another_purpose(what_an_attached_viewer_sends(), Purpose::Report);
}

#[test]
fn a_message_after_the_request_for_a_handover_is_malformed() {
    is_of_another_purpose(reports(), Purpose::TakeOver);
    is_of_another_purpose(what_an_attached_viewer_sends(), Purpose::TakeOver);
}
