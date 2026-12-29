use std::path::{Path, PathBuf};

use hanji_configuration::pipe::shape::{Area, Size};

use crate::both_windows::WindowOfHanji;

const NAME_OF_THE_APP_PROGRAM: &str = "hanji-app.exe";
const HEIGHT_OF_THE_TWO_LINES: f32 = 40.0;
const BLANK_ABOVE_THE_BUTTON: f32 = 10.0;
const WIDTH_OF_THE_BUTTON: f32 = 88.0;
const HEIGHT_OF_THE_BUTTON: f32 = 32.0;

pub const TITLE_OF_THE_BUTTON: &str = "다시 시도";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MissingApp {
    WasNotStartedYet,
    HasNoFile,
    IsOfAnotherBuild,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlacesOfTheReason {
    pub text: Area,
    pub button: Option<Area>,
}

impl MissingApp {
    #[must_use]
    pub fn reason(self) -> Option<&'static str> {
        match self {
            Self::WasNotStartedYet => None,
            Self::HasNoFile => Some("앱에 필요한 파일이 없어요.\nhanji를 다시 설치해 주세요"),
            Self::IsOfAnotherBuild => {
                Some("hanji가 업데이트됐어요.\nhanji를 종료하고 다시 열어 주세요")
            }
        }
    }
}

impl PlacesOfTheReason {
    #[must_use]
    pub fn in_the_window(which: WindowOfHanji, room: Size) -> Self {
        match which {
            WindowOfHanji::Main => Self {
                text: Area::at_the_origin(room),
                button: None,
            },
            WindowOfHanji::QuickTerminal => Self::above_a_button(room),
        }
    }

    fn above_a_button(room: Size) -> Self {
        let height = HEIGHT_OF_THE_TWO_LINES + BLANK_ABOVE_THE_BUTTON + HEIGHT_OF_THE_BUTTON;
        let text = Area {
            x: 0.0,
            y: (room.height - height).max(0.0) / 2.0,
            width: room.width,
            height: HEIGHT_OF_THE_TWO_LINES,
        };
        Self {
            text,
            button: Some(Area {
                x: (room.width - WIDTH_OF_THE_BUTTON) / 2.0,
                y: text.y + text.height + BLANK_ABOVE_THE_BUTTON,
                width: WIDTH_OF_THE_BUTTON,
                height: HEIGHT_OF_THE_BUTTON,
            }),
        }
    }
}

#[must_use]
pub fn app_beside(own_program: &Path) -> PathBuf {
    own_program.with_file_name(NAME_OF_THE_APP_PROGRAM)
}
