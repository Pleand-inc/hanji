use std::path;
use std::sync::mpsc::{self, Receiver, Sender};

use hanji_configuration::pipe::order::{FolderPanel, LineToChoose};
use windows_window::quit;
use winsafe::prelude::{shell_IFileDialog, shell_IModalWindow, shell_IShellItem};
use winsafe::{
    BmpPtrStr, CoCreateInstance, EndMenu, EnumThreadWindows, GetCurrentThreadId, HMENU, HWND,
    HrResult, IBindCtx, IFileOpenDialog, IShellItem, IUnknown, IdMenu, POINT,
    SHCreateItemFromParsingName, SysResult, co,
};

use crate::choosing::{
    Errand, Menu, ToOpen, line_of_the_item, number_of_the_item_at, text_of_an_item,
    what_waits_after,
};
use crate::said::Said;

const CLASS_OF_A_DIALOG: &str = "#32770";
const CANCELLED: isize = 2;

pub struct Asking {
    errands: Sender<Errand>,
    shown: Receiver<Option<u32>>,
    shown_now: Option<u32>,
    to_close: Option<u32>,
}

pub struct Chooser {
    window: HWND,
    errands: Receiver<Errand>,
    shown: Sender<Option<u32>>,
    to_the_app: Sender<Vec<u8>>,
}

#[must_use]
pub fn chooser_over(window: HWND, to_the_app: Sender<Vec<u8>>) -> (Asking, Chooser) {
    let (ask, errands) = mpsc::channel();
    let (show, shown) = mpsc::channel();
    let asking = Asking {
        errands: ask,
        shown,
        shown_now: None,
        to_close: None,
    };
    let chooser = Chooser {
        window,
        errands,
        shown: show,
        to_the_app,
    };
    (asking, chooser)
}

pub fn quit_also_under_a_menu() {
    EndMenu().unwrap_or_else(drop);
    quit();
}

fn end_the_dialogs_of_this_thread() -> SysResult<()> {
    EnumThreadWindows(GetCurrentThreadId(), |window| {
        if window
            .GetClassName()
            .is_ok_and(|name| name == CLASS_OF_A_DIALOG)
        {
            window.EndDialog(CANCELLED).unwrap_or_else(drop);
        }
        true
    })
}

impl Asking {
    pub fn open(&self, what: ToOpen) {
        self.errands.send(Errand::Open(what)).unwrap_or_else(drop);
    }

    pub fn close(&mut self, number: u32) {
        self.errands
            .send(Errand::Close { number })
            .unwrap_or_else(drop);
        self.to_close = Some(number);
        self.close_what_is_shown();
    }

    pub fn close_what_is_shown(&mut self) {
        self.shown_now = self.shown.try_iter().last().unwrap_or(self.shown_now);
        if self.shown_now.is_some() && self.shown_now == self.to_close {
            EndMenu().unwrap_or_else(drop);
            end_the_dialogs_of_this_thread().unwrap_or_else(drop);
        }
    }
}

impl Chooser {
    pub fn open_what_waits(&self) {
        while let Some(what) = what_waits_after(self.errands.try_iter()) {
            self.shown.send(Some(what.number())).unwrap_or_else(drop);
            let said = match what {
                ToOpen::Menu(menu) => Said::TheMenuEnded {
                    number: menu.number,
                    chosen_line: self.line_chosen_from(&menu).ok().flatten(),
                },
                ToOpen::FolderPanel(panel) => Said::TheFolderPanelEnded {
                    number: panel.number,
                    folder: self.folder_chosen_in(&panel).ok().flatten(),
                },
            };
            self.shown.send(None).unwrap_or_else(drop);
            if let Ok(message) = said.message() {
                self.to_the_app.send(message).unwrap_or_else(drop);
            }
        }
    }

    fn line_chosen_from(&self, menu: &Menu) -> SysResult<Option<u32>> {
        let mut on_the_screen = HMENU::CreatePopupMenu()?;
        fill(&on_the_screen, &menu.lines)?;
        let (x, y) = menu.corner;
        let corner = self.window.ClientToScreen(POINT { x, y })?;
        let chosen = on_the_screen.TrackPopupMenu(
            co::TPM::RETURNCMD | co::TPM::RIGHTBUTTON,
            corner,
            &self.window,
        );
        on_the_screen.DestroyMenu()?;
        Ok(chosen?.and_then(line_of_the_item))
    }

    fn folder_chosen_in(&self, panel: &FolderPanel) -> HrResult<Option<String>> {
        let dialog = CoCreateInstance::<IFileOpenDialog>(
            &co::CLSID::FileOpenDialog,
            None::<&IUnknown>,
            co::CLSCTX::INPROC_SERVER,
        )?;
        dialog
            .SetOptions(dialog.GetOptions()? | co::FOS::PICKFOLDERS | co::FOS::FORCEFILESYSTEM)?;
        dialog.SetTitle(&panel.text)?;
        dialog.SetOkButtonLabel(&panel.button)?;
        if let Some(folder) = folder_at(&panel.begins_at) {
            dialog.SetFolder(&folder)?;
        }
        if !dialog.Show(&self.window)? {
            return Ok(None);
        }
        dialog
            .GetResult()?
            .GetDisplayName(co::SIGDN::FILESYSPATH)
            .map(Some)
    }
}

fn fill(menu: &HMENU, lines: &[LineToChoose]) -> SysResult<()> {
    for (index, line) in lines.iter().enumerate() {
        match (line, number_of_the_item_at(index)) {
            (LineToChoose::Item(text), Some(number)) => menu.AppendMenu(
                co::MF::STRING,
                IdMenu::Id(number),
                BmpPtrStr::from_str(&text_of_an_item(text)),
            )?,
            (LineToChoose::Title(text), _) => menu.AppendMenu(
                co::MF::STRING | co::MF::GRAYED,
                IdMenu::None,
                BmpPtrStr::from_str(&text_of_an_item(text)),
            )?,
            (LineToChoose::Separator, _) => {
                menu.AppendMenu(co::MF::SEPARATOR, IdMenu::None, BmpPtrStr::None)?;
            }
            (LineToChoose::Item(_), None) => {}
        }
    }
    Ok(())
}

fn folder_at(path: &str) -> Option<IShellItem> {
    let path = path::absolute(path).ok()?;
    SHCreateItemFromParsingName(path.to_str()?, None::<&IBindCtx>).ok()
}
