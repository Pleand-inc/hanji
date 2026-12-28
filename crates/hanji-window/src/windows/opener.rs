use std::io;
use std::os::windows::process::CommandExt;
use std::path;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use hanji_configuration::pipe::told::Answer;
use winsafe::{CoInitializeEx, SHELLEXECUTEINFO, ShellExecuteEx, SysResult, co};

use crate::said::Said;

const EXPLORER: &str = "explorer.exe";
const CLASS_OF_PLAIN_TEXT: &str = ".txt";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Errand {
    Open { number: u32, address: String },
    Show(String),
    OpenAsPlainText(String),
}

#[must_use]
pub fn opener_for(to_the_app: Sender<Vec<u8>>) -> Sender<Errand> {
    let (errands, coming) = mpsc::channel();
    thread::spawn(move || serve(&coming, &to_the_app));
    errands
}

fn serve(errands: &Receiver<Errand>, to_the_app: &Sender<Vec<u8>>) {
    let com = CoInitializeEx(co::COINIT::APARTMENTTHREADED | co::COINIT::DISABLE_OLE1DDE);
    for errand in errands {
        match errand {
            Errand::Open { number, address } => {
                let is_done = have_windows_open(&address, None).is_ok();
                if let Ok(message) = Said::Opened(Answer { number, is_done }).message() {
                    to_the_app.send(message).unwrap_or_else(drop);
                }
            }
            Errand::Show(path) => select_in_the_explorer(&path).unwrap_or_else(drop),
            Errand::OpenAsPlainText(path) => {
                have_windows_open(&path, Some(CLASS_OF_PLAIN_TEXT)).unwrap_or_else(drop);
            }
        }
    }
    drop(com);
}

fn have_windows_open(what: &str, class: Option<&str>) -> SysResult<()> {
    ShellExecuteEx(&SHELLEXECUTEINFO {
        mask: co::SEE_MASK::NOASYNC | co::SEE_MASK::FLAG_NO_UI,
        file: what,
        class,
        show: co::SW::SHOWNORMAL,
        ..Default::default()
    })
}

fn select_in_the_explorer(path: &str) -> io::Result<()> {
    let as_windows_writes_it = path::absolute(path)?;
    Command::new(EXPLORER)
        .raw_arg(format!("/select,\"{}\"", as_windows_writes_it.display()))
        .spawn()
        .map(drop)
}
