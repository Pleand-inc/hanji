use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::thread;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, TryRecvError, bounded};

use super::queues::{Arriving, Leaving, queue, read_to_the_end, write_what_comes};
use super::waiting::Source;
use crate::{Awaited, Received};

const TIME_BETWEEN_TWO_LOOKS_AT_WHETHER_IT_IS_HELD: Duration = Duration::from_secs(1);
const LONGEST_TIME_FOR_A_PIECE: Duration = Duration::from_mins(1);
const LONGEST_TIME_TO_SEND_THE_REST: Duration = Duration::from_secs(5);

#[derive(Debug)]
struct InThreads {
    arriving: Arriving,
    leaving: Leaving,
    _held: Sender<()>,
}

#[derive(Debug)]
enum Way {
    Waiting(TcpStream),
    NotWaiting(InThreads),
}

#[derive(Debug)]
pub struct Wire {
    way: Way,
}

struct WhileItIsHeld {
    stream: TcpStream,
    held: Receiver<()>,
}

fn says_that_nothing_came(cause: &io::Error) -> bool {
    [ErrorKind::TimedOut, ErrorKind::WouldBlock].contains(&cause.kind())
}

impl Read for WhileItIsHeld {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        while self.held.try_recv() == Err(TryRecvError::Empty) {
            match self.stream.peek(&mut [0]) {
                Err(cause) if says_that_nothing_came(&cause) => {}
                Err(cause) => return Err(cause),
                Ok(_) => return self.stream.read(bytes),
            }
        }
        Ok(0)
    }
}

impl WhileItIsHeld {
    fn read_until_it_is_let_go(mut self, takes: impl FnMut(Vec<u8>) -> bool) {
        read_to_the_end(&mut self, takes);
        self.held.recv().unwrap_or_else(drop);
        thread::sleep(LONGEST_TIME_TO_SEND_THE_REST);
        self.stream.shutdown(Shutdown::Both).unwrap_or_else(drop);
    }
}

impl InThreads {
    fn over(stream: &TcpStream) -> io::Result<Self> {
        stream.set_read_timeout(Some(TIME_BETWEEN_TWO_LOOKS_AT_WHETHER_IT_IS_HELD))?;
        stream.set_write_timeout(Some(LONGEST_TIME_FOR_A_PIECE))?;
        let (came, pieces) = queue();
        let (room, goes) = queue();
        let (held, whether_it_is_held) = bounded(0);
        let from = WhileItIsHeld {
            stream: stream.try_clone()?,
            held: whether_it_is_held,
        };
        let to = stream.try_clone()?;
        thread::Builder::new()
            .name("wire-reader".to_owned())
            .spawn(move || from.read_until_it_is_let_go(move |piece| came.send(piece).is_ok()))?;
        thread::Builder::new()
            .name("wire-writer".to_owned())
            .spawn(move || {
                write_what_comes(&goes, &to);
                to.shutdown(Shutdown::Write).unwrap_or_else(drop);
            })?;
        Ok(Self {
            arriving: Arriving::from(pieces),
            leaving: Leaving { room },
            _held: held,
        })
    }

    fn receive(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        match self.arriving.receive(bytes) {
            Received::Bytes(count) => Ok(count),
            Received::NothingYet => Err(ErrorKind::WouldBlock.into()),
            Received::TheEnd => Ok(0),
        }
    }

    fn send(&self, bytes: &[u8]) -> io::Result<usize> {
        match self.leaving.send(bytes) {
            Ok(0) if !bytes.is_empty() => Err(ErrorKind::WouldBlock.into()),
            Ok(count) => Ok(count),
            Err(cause) => Err(cause.into()),
        }
    }
}

impl Wire {
    #[must_use]
    pub const fn over(stream: TcpStream) -> Self {
        Self {
            way: Way::Waiting(stream),
        }
    }

    pub fn limit_each_wait(&self, longest: Duration) -> io::Result<()> {
        match &self.way {
            Way::Waiting(stream) => {
                stream.set_read_timeout(Some(longest))?;
                stream.set_write_timeout(Some(longest))
            }
            Way::NotWaiting(_) => Ok(()),
        }
    }

    pub fn waits_no_more(&mut self) -> io::Result<()> {
        if let Way::Waiting(stream) = &self.way {
            let in_threads = InThreads::over(stream)?;
            self.way = Way::NotWaiting(in_threads);
        }
        Ok(())
    }
}

impl Read for Wire {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        match &mut self.way {
            Way::Waiting(stream) => stream.read(bytes),
            Way::NotWaiting(in_threads) => in_threads.receive(bytes),
        }
    }
}

impl Write for Wire {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match &mut self.way {
            Way::Waiting(stream) => stream.write(bytes),
            Way::NotWaiting(in_threads) => in_threads.send(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match &mut self.way {
            Way::Waiting(stream) => stream.flush(),
            Way::NotWaiting(_) => Ok(()),
        }
    }
}

impl Awaited for Wire {
    fn source(&self) -> Source {
        match &self.way {
            Way::Waiting(_) => Source::of_nothing(),
            Way::NotWaiting(in_threads) => {
                Source::of_both(&in_threads.arriving, &in_threads.leaving)
            }
        }
    }
}
