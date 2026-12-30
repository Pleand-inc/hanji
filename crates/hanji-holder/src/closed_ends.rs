use std::io::{self, ErrorKind};

pub(crate) fn unless_the_other_end_has_closed(limited: io::Result<()>) -> io::Result<()> {
    match limited {
        Err(cause) if cause.kind() == ErrorKind::InvalidInput => Ok(()),
        limited => limited,
    }
}

#[cfg(unix)]
pub(crate) fn unless_nobody_is_connected(shut: io::Result<()>) -> io::Result<()> {
    match shut {
        Err(cause) if cause.kind() == ErrorKind::NotConnected => Ok(()),
        shut => shut,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::io::{Read, Write};
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    use super::{unless_nobody_is_connected, unless_the_other_end_has_closed};

    const LIMIT: Option<Duration> = Some(Duration::from_secs(1));

    #[test]
    fn a_limit_on_a_stream_whose_other_end_has_closed_leaves_what_was_sent_to_be_read() {
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(b"sent").unwrap();
        drop(theirs);
        unless_the_other_end_has_closed(ours.set_read_timeout(LIMIT)).unwrap();
        let mut came = Vec::new();
        ours.read_to_end(&mut came).unwrap();
        assert_eq!(came, b"sent");
    }

    #[test]
    fn the_end_of_writing_on_a_stream_whose_other_end_has_closed_is_no_failure() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        drop(theirs);
        unless_nobody_is_connected(ours.shutdown(Shutdown::Write)).unwrap();
    }
}
