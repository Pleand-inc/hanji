use std::path::{Path, PathBuf};
use std::process::Command;

use crate::update::failure::Failure;
use crate::update::version::Version;

pub const KIND_OF_THE_FILE: &str = ".exe";
const WITHOUT_A_PAGE: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

pub fn left_beside(_installed: &Path) -> Option<PathBuf> {
    None
}

pub fn lines_on_the_holder(_version: Version, _in_use: Version) -> Vec<String> {
    vec!["탭을 맡은 프로그램은 Windows에서 로그아웃했다가 다시 로그인하면 바뀌어요".to_owned()]
}

pub fn install(installer: &Path, _place: (Version, &Path)) -> Result<(), Failure> {
    let status = Command::new(installer).args(WITHOUT_A_PAGE).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(Failure::NotExchanged(status.to_string()))
    }
}
