#![cfg(test)]

use std::io::{ErrorKind, Read};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use interprocess::os::windows::named_pipe::{PipeListener, PipeListenerOptions, pipe_mode::Bytes};

use crate::stage::{Stage, wait_until};

const PAUSE: Duration = Duration::from_millis(1);

type OfAnother = PipeListener<Bytes, Bytes>;

fn listening_at(name: &str) -> OfAnother {
    let mut listener = None;
    wait_until("the name of the ended holder", || {
        let options = PipeListenerOptions::new().path(name);
        listener = options.create_duplex::<Bytes>().ok();
        listener.is_some()
    });
    let listener = listener.unwrap();
    listener.set_nonblocking(true).unwrap();
    listener
}

fn bytes_of_each_caller(of_another: &OfAnother, is_over: &Receiver<()>) -> Vec<Vec<u8>> {
    let mut sent = Vec::new();
    while is_over.try_recv() == Err(TryRecvError::Empty) {
        match of_another.accept() {
            Ok(mut caller) => {
                caller.set_nonblocking(false).unwrap();
                let mut bytes = Vec::new();
                caller.read_to_end(&mut bytes).unwrap_or_default();
                sent.push(bytes);
            }
            Err(cause) => {
                assert_eq!(cause.kind(), ErrorKind::WouldBlock);
                thread::sleep(PAUSE);
            }
        }
    }
    sent
}

#[test]
fn a_process_that_listens_at_the_name_of_an_ended_holder_gets_no_byte() {
    let stage = Stage::named("old-name");
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();
    window.closes().unwrap();
    let old_name = stage.name_of_the_pipe();
    let ended_holder = stage.holder();
    stage.ends_the_holder();
    let of_another = listening_at(&old_name);
    let (over, is_over) = channel();
    let listening = thread::spawn(move || bytes_of_each_caller(&of_another, &is_over));

    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    over.send(()).unwrap();
    let sent = listening.join().unwrap();
    assert!(sent.iter().all(Vec::is_empty), "{sent:?}");
    assert_ne!(stage.name_of_the_pipe(), old_name);
    assert_ne!(stage.holder(), ended_holder);
}
