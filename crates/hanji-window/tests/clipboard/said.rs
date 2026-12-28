#![cfg(test)]

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::{Answer, Clipboard, Told};
use hanji_window::said::Said;

const NUMBER: u32 = 70_000;

fn told_by(said: &Said) -> Told {
    let mut incoming = Incoming::default();
    incoming.add(&said.message().unwrap());
    Told::read(&incoming.message().unwrap().unwrap()).unwrap()
}

#[test]
fn the_app_reads_what_the_clipboard_holds() {
    let files = [r"C:\work\a.txt", r"C:\work\b.txt"].map(str::to_owned);
    for holds in [
        Clipboard::NeitherTextNorFiles,
        Clipboard::Text("echo 한\r\n".to_owned()),
        Clipboard::Files(files.to_vec()),
        Clipboard::MoreThanAskedFor,
    ] {
        let said = Said::Clipboard {
            question: NUMBER,
            holds: holds.clone(),
        };
        let told = Told::Clipboard {
            question: NUMBER,
            holds,
        };
        assert_eq!(told_by(&said), told);
    }
}

#[test]
fn the_app_reads_whether_the_clipboard_was_written() {
    for is_done in [true, false] {
        let answer = Answer {
            number: NUMBER,
            is_done,
        };
        let said = Said::ClipboardWritten(answer);
        assert_eq!(told_by(&said), Told::ClipboardWritten(answer));
    }
}
