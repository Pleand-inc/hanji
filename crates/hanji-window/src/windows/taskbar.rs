use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::process;
use std::sync::mpsc::{self, Sender};
use std::thread;

use winsafe::guard::DestroyIconGuard;
use winsafe::prelude::{Handle, shell_ITaskbarList, shell_ITaskbarList3};
use winsafe::{
    CoCreateInstance, CoInitializeEx, GetSystemMetrics, HINSTANCE, HWND, ITaskbarList3, IUnknown,
    IdOicStr, SIZE, WString, co,
};

use crate::disc::{description_of, icon_file_of};

const NAME_OF_THE_MESSAGE_OF_A_MADE_BUTTON: &str = "TaskbarButtonCreated";

#[derive(Debug)]
pub enum Failure {
    NoFile(io::Error),
    NoIcon(co::ERROR),
    Refused(co::HRESULT),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFile(cause) => {
                write!(formatter, "the file of the disc was not written: {cause}")
            }
            Self::NoIcon(cause) => write!(formatter, "Windows read no icon from the file: {cause}"),
            Self::Refused(cause) => write!(formatter, "the taskbar took no disc: {cause}"),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NoFile(cause)
    }
}

impl From<co::ERROR> for Failure {
    fn from(cause: co::ERROR) -> Self {
        Self::NoIcon(cause)
    }
}

impl From<co::HRESULT> for Failure {
    fn from(cause: co::HRESULT) -> Self {
        Self::Refused(cause)
    }
}

#[must_use]
pub fn number_of_the_message_of_a_made_button() -> Option<u32> {
    winsafe::RegisterWindowMessage(NAME_OF_THE_MESSAGE_OF_A_MADE_BUTTON).ok()
}

pub fn icon_of(count: u32) -> Result<DestroyIconGuard, Failure> {
    let file = env::temp_dir().join(format!("hanji-disc-{}-{count}.ico", process::id()));
    fs::write(&file, icon_file_of(count))?;
    let side = GetSystemMetrics(co::SM::CXSMICON);
    let icon = HINSTANCE::NULL.LoadImageIcon(
        IdOicStr::Str(WString::from_str(file.to_string_lossy())),
        SIZE::with(side, side),
        co::LR::LOADFROMFILE,
    );
    fs::remove_file(&file)?;
    Ok(icon?)
}

#[must_use]
pub fn discs_for(window: HWND) -> Sender<u32> {
    let (counts, ordered) = mpsc::channel();
    thread::spawn(move || {
        for count in ordered {
            set_the_disc(&window, count).unwrap_or_else(drop);
        }
    });
    counts
}

fn set_the_disc(window: &HWND, count: u32) -> Result<(), Failure> {
    let _com = CoInitializeEx(co::COINIT::APARTMENTTHREADED)?;
    let taskbar: ITaskbarList3 = CoCreateInstance(
        &co::CLSID::TaskbarList,
        None::<&IUnknown>,
        co::CLSCTX::INPROC_SERVER,
    )?;
    taskbar.HrInit()?;
    if count == 0 {
        return Ok(taskbar.SetOverlayIcon(window, None, "")?);
    }
    let icon = icon_of(count)?;
    Ok(taskbar.SetOverlayIcon(window, Some(&icon), &description_of(count))?)
}
