use std::fmt;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use hanji_configuration::pipe::order::ShapeOfTheMouse;
use winsafe::prelude::{GuiControl, GuiEventsParent, GuiEventsWindow, GuiWindow};
use winsafe::{HWND, HwndPlace, POINT, PostQuitMessage, SIZE, SysResult, co, gui, msg};

use crate::happening::{Happening, Message, OfTheMouse};

const LARGER_THAN_EACH_PICTURE: SIZE = SIZE {
    cx: 16_000,
    cy: 16_000,
};
const MESSAGES_OF_THE_MOUSE: [co::WM; 8] = [
    co::WM::MOUSEMOVE,
    co::WM::LBUTTONDOWN,
    co::WM::LBUTTONUP,
    co::WM::RBUTTONDOWN,
    co::WM::RBUTTONUP,
    co::WM::MBUTTONDOWN,
    co::WM::MBUTTONUP,
    co::WM::MOUSELEAVE,
];

#[derive(Debug)]
pub enum Failure {
    NotMade(String),
    NotServed(TryRecvError),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotMade(cause) => write!(formatter, "the windows of the shapes ended: {cause}"),
            Self::NotServed(cause) => {
                write!(
                    formatter,
                    "the windows of the shapes were not made: {cause}"
                )
            }
        }
    }
}

pub struct Heard {
    pub happened: OfTheMouse,
    pub by: HWND,
}

pub struct Covers {
    hand: gui::WindowControl,
    text: gui::WindowControl,
    home: gui::WindowMain,
    heard: Receiver<Heard>,
}

pub fn serve_with_covers<Served: 'static>(
    serve: impl FnOnce([Covers; 2]) -> Served + 'static,
) -> Result<Served, Failure> {
    let home = gui::WindowMain::new(gui::WindowMainOpts {
        style: co::WS::CAPTION,
        process_dlg_msgs: false,
        ..Default::default()
    });
    let covers = [(); 2].map(|()| Covers::made_in(&home));
    let (hand_over, handed_over) = mpsc::channel();
    let (tell, told) = mpsc::channel();
    hand_over.send((serve, covers)).unwrap_or_else(drop);
    home.on().wm_close(|| Ok(()));
    home.on().wm_create(move |_| {
        if let Ok((serve, covers)) = handed_over.try_recv() {
            tell.send(serve(covers)).unwrap_or_else(drop);
        }
        PostQuitMessage(0);
        Ok(0)
    });
    home.run_main(Some(co::SW::HIDE))
        .map_err(|cause| Failure::NotMade(cause.to_string()))?;
    told.try_recv().map_err(Failure::NotServed)
}

fn cover_with(
    cursor: co::IDC,
    (home, tell): (&gui::WindowMain, &Sender<Heard>),
) -> gui::WindowControl {
    let cover = gui::WindowControl::new(
        home,
        gui::WindowControlOpts {
            class_style: co::CS::NoValue,
            class_cursor: gui::Cursor::Idc(cursor),
            class_bg_brush: gui::Brush::None,
            style: co::WS::CHILD,
            ..Default::default()
        },
    );
    for message in MESSAGES_OF_THE_MOUSE {
        let own = cover.clone();
        let tell = tell.clone();
        cover.on().wm(message, move |came| {
            hand_on(came, (&own, &tell));
            Ok(0)
        });
    }
    cover
}

fn hand_on(came: msg::Wm, (cover, tell): (&gui::WindowControl, &Sender<Heard>)) {
    let message = Message {
        number: came.msg_id.raw(),
        first: came.wparam,
        second: came.lparam,
    };
    if let Some(Happening::Mouse(happened)) = message.happening()
        && let Ok(window) = cover.hwnd().GetParent()
        && let Ok(by) = window.GetDlgItem(cover.ctrl_id())
    {
        tell.send(Heard { happened, by }).unwrap_or_else(drop);
        have_it_take_what_was_heard(&window);
    }
}

fn have_it_take_what_was_heard(window: &HWND) {
    window.GetWindowTextLength().map_or_default(drop);
}

impl Covers {
    fn made_in(home: &gui::WindowMain) -> Self {
        let (tell, heard) = mpsc::channel();
        Self {
            hand: cover_with(co::IDC::HAND, (home, &tell)),
            text: cover_with(co::IDC::IBEAM, (home, &tell)),
            home: home.clone(),
            heard,
        }
    }

    pub fn moved_into(self, window: &HWND) -> SysResult<Self> {
        for cover in [&self.hand, &self.text] {
            cover.hwnd().SetParent(window)?;
            cover.hwnd().SetWindowPos(
                HwndPlace::None,
                POINT::default(),
                LARGER_THAN_EACH_PICTURE,
                co::SWP::NOZORDER | co::SWP::NOACTIVATE,
            )?;
        }
        Ok(self)
    }

    pub fn go_back(&self) {
        self.show(ShapeOfTheMouse::Arrow);
        for cover in [&self.hand, &self.text] {
            cover
                .hwnd()
                .SetParent(self.home.hwnd())
                .map_or_default(drop);
        }
    }

    pub fn show(&self, wanted: ShapeOfTheMouse) {
        for (shape, cover) in [
            (ShapeOfTheMouse::Hand, &self.hand),
            (ShapeOfTheMouse::Text, &self.text),
        ] {
            let cover = cover.hwnd();
            let is_wanted = shape == wanted;
            if cover.style().has(co::WS::VISIBLE) != is_wanted {
                cover.ShowWindow(if is_wanted {
                    co::SW::SHOWNA
                } else {
                    co::SW::HIDE
                });
            }
        }
    }

    #[must_use]
    pub fn next_heard(&self) -> Option<Heard> {
        self.heard.try_recv().ok()
    }
}
