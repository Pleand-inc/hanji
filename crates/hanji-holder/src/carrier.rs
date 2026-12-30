mod attempt;
mod carrying;
mod clock;
mod connection;
mod cut;
mod line;
#[cfg(unix)]
#[path = "carrier/network_on_unix.rs"]
mod network;
#[cfg(windows)]
#[path = "carrier/network_on_windows.rs"]
mod network;
mod place;
mod proof;
mod trust;
mod waits;

pub use attempt::MILLISECONDS_OF_AN_ATTEMPT;
pub use carrying::{Carrier, Happened};
pub use clock::{LONGEST_TIME_BETWEEN_TWO_LOOKS, Sleeps, now};
pub use connection::{MILLISECONDS_OF_SILENCE, MILLISECONDS_UNTIL_A_PING, NotSent};
pub use cut::{Cut, Refusal};
pub use network::NetworkWatch;
pub use place::{HEADER_OF_A_REFUSAL, Place, Relay, Room};
pub use proof::{
    FromTheRelay, answer_to_a_challenge, every_statement_was_given, request_for_a_room,
};
pub use trust::trust_of_the_system;
pub use waits::{MILLISECONDS_THAT_SET_THE_WAIT_BACK, Waits};
