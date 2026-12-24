use std::fmt;

use hanji_engine_reference::comparison::compare;
use hanji_engine_reference::failure::Failure;
use hanji_engine_reference::generator::stream_driven_by;
use hanji_engine_reference::report::Report;

const BYTES_OF_A_PART: usize = 256;

#[derive(Debug)]
pub enum Fault {
    NotCompared(Failure),
    AnotherScreen(Report),
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotCompared(cause) => write!(out, "the stream was not compared: {cause}"),
            Self::AnotherScreen(report) => write!(out, "{report}"),
        }
    }
}

pub fn compare_a_stream(bytes: &[u8]) -> Result<(), Fault> {
    let report = compare(&stream_driven_by(bytes), BYTES_OF_A_PART).map_err(Fault::NotCompared)?;
    if report.has_no_fault() {
        Ok(())
    } else {
        Err(Fault::AnotherScreen(report))
    }
}

#[cfg(test)]
mod tests {
    use super::compare_a_stream;

    #[test]
    fn a_stream_without_a_difference_passes() {
        assert!(compare_a_stream(b"").is_ok());
    }
}
