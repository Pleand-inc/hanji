pub mod far;
#[cfg(unix)]
pub mod installation;
#[cfg(windows)]
#[path = "holder/installation_on_windows.rs"]
pub mod installation;
pub mod line;
pub mod link;
mod sent;
pub mod shown;
#[cfg(unix)]
mod starting;
#[cfg(windows)]
#[path = "holder/starting_on_windows.rs"]
mod starting;
mod taking_over;
pub mod wire;
