#[cfg(windows)]
mod absent_on_windows;
#[cfg(unix)]
mod access_lines;
#[cfg(unix)]
mod acts_on_trust;
#[cfg(unix)]
mod apps;
#[cfg(unix)]
mod awake;
mod beginning;
#[cfg(unix)]
mod channels;
#[cfg(unix)]
mod connecting_again;
mod connection;
#[cfg(unix)]
mod deciding;
mod doors;
mod ending;
mod engine;
mod failure;
#[cfg(unix)]
mod handing_the_reach_on;
#[cfg(unix)]
mod handover;
mod hearing;
#[cfg(unix)]
mod hearing_a_relay;
mod holder;
mod kept_engine;
mod leaving;
mod limits;
mod line;
#[cfg_attr(unix, path = "serving/line_until_on_unix.rs")]
#[cfg_attr(windows, path = "serving/line_until_on_windows.rs")]
mod line_until;
#[cfg(unix)]
mod moving_bytes;
#[cfg(unix)]
mod naming_the_relay;
#[cfg(unix)]
mod open_channel;
#[cfg(unix)]
mod opening;
mod output;
mod pending;
mod processes;
mod quick_terminal;
#[cfg(unix)]
mod reach;
mod reacting;
mod reading;
#[cfg(unix)]
mod relaying;
mod reporting;
#[cfg(unix)]
mod reporting_a_start;
mod requests;
mod rest_of_a_screen;
mod saving;
mod sending;
mod sending_a_text;
#[cfg(unix)]
mod setting_up;
mod settings;
mod showing;
mod shown;
#[cfg(unix)]
mod telling;
mod terminals;
mod texts_from_outside;
mod translating;
#[cfg(unix)]
mod trust_in_force;

#[cfg(unix)]
pub use doors::socket_for_acts_in;
pub use doors::socket_for_viewers_in;
pub use engine::Engine;
pub use failure::Failure;
#[cfg(unix)]
pub use handing_the_reach_on::WrittenReach;
#[cfg(unix)]
pub use handover::{Answer, TAKE_OVER, TRIAL, try_the_state};
pub use holder::{Going, Holder};
pub use limits::Limits;
#[cfg(unix)]
pub use reach::{Clocks, NoWay, Reach, WayToARelay};
pub(crate) use reporting::tell_for_an_agent;
#[cfg(unix)]
pub use reporting_a_start::tell_the_holder;
pub use sending_a_text::NotTaken;
pub(crate) use sending_a_text::send_from_outside;
pub use settings::Settings;
pub(crate) use texts_from_outside::paste_that_holds_something;
