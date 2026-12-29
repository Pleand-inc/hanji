use std::env::consts::EXE_SUFFIX;
use std::path::Path;

use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::picture::{TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Button, Mouse, MousePhase};
use hanji_configuration::terminal::colors::Colors;

const NAME_OF_THE_HOLDER: &str = "hanji-holder";
const END_OF_THE_FIRST_SENTENCE: &str = ". ";
const TRY_AGAIN: &str = "다시 시도";
const CONNECTS: &str = "터미널과 연결하고 있어요";

const POINTS_OF_THE_TEXT: f32 = 14.0;
const WIDEST_BLOCK: f32 = 360.0;
const BLANK_AROUND_THE_BLOCK: f32 = 24.0;
const BLANK_BETWEEN_THE_LINES: f32 = 4.0;
const BLANK_ABOVE_THE_BUTTON: f32 = 16.0;
const WIDTH_OF_THE_BUTTON: f32 = 88.0;
const HEIGHT_OF_THE_BUTTON: f32 = 32.0;
const BLANK_IN_THE_BUTTON: f32 = 15.0;
const RADIUS_OF_THE_BUTTON: f32 = 6.0;

pub const NUMBER_OF_THE_REASON: u32 = 1;
pub const NUMBER_OF_THE_BUTTON: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    HolderNotStarted,
    HolderSwitchedOff,
    VersionNotCommon,
    TooManyViewers,
    ProgramMissing,
}

impl Reason {
    #[must_use]
    pub fn without_a_connection(folder_of_the_programs: &Path) -> Self {
        let holder = format!("{NAME_OF_THE_HOLDER}{EXE_SUFFIX}");
        if folder_of_the_programs.join(holder).is_file() {
            Self::HolderNotStarted
        } else {
            Self::ProgramMissing
        }
    }

    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::HolderNotStarted => "터미널을 시작하지 못했어요. 다시 시도해 주세요",
            Self::HolderSwitchedOff => {
                "hanji가 꺼져 있어요. 시스템 설정의 로그인 항목에서 hanji를 켜 주세요"
            }
            Self::VersionNotCommon => {
                "앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요"
            }
            Self::TooManyViewers => {
                "한 번에 16곳에서 볼 수 있어요. 다른 창을 닫고 다시 시도해 주세요"
            }
            Self::ProgramMissing => "앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Places {
    lines: [Area; 2],
    button: Area,
}

impl Places {
    #[must_use]
    pub fn within(area: Area, height_of_a_line_of_one_point: f32) -> Self {
        let line = height_of_a_line_of_one_point * POINTS_OF_THE_TEXT;
        let height =
            2.0 * line + BLANK_BETWEEN_THE_LINES + BLANK_ABOVE_THE_BUTTON + HEIGHT_OF_THE_BUTTON;
        let width = (area.width - 2.0 * BLANK_AROUND_THE_BLOCK).clamp(0.0, WIDEST_BLOCK);
        let first = Area {
            x: area.x + (area.width - width) / 2.0,
            y: area.y + (area.height - height).max(0.0) / 2.0,
            width,
            height: line,
        };
        let second = Area {
            y: first.y + line + BLANK_BETWEEN_THE_LINES,
            ..first
        };
        Self {
            lines: [first, second],
            button: Area {
                x: first.x,
                y: second.y + line + BLANK_ABOVE_THE_BUTTON,
                width: WIDTH_OF_THE_BUTTON,
                height: HEIGHT_OF_THE_BUTTON,
            },
        }
    }

    #[must_use]
    pub fn point_in_the_button(&self) -> Point {
        Point {
            x: self.button.x + self.button.width / 2.0,
            y: self.button.y + self.button.height / 2.0,
        }
    }

    fn of_the_text(&self) -> Area {
        let [first, second] = self.lines;
        Area {
            height: second.y + second.height - first.y,
            ..first
        }
    }

    fn of_the_letters_in_the_button(&self) -> Area {
        Area {
            x: self.button.x + BLANK_IN_THE_BUTTON,
            width: self.button.width - BLANK_IN_THE_BUTTON,
            ..self.button
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Waits,
    IsPressed,
    Tries,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WithoutAHolder {
    text: &'static str,
    state: State,
}

impl WithoutAHolder {
    #[must_use]
    pub fn during_the_first_try() -> Self {
        Self {
            text: CONNECTS,
            state: State::Tries,
        }
    }

    #[must_use]
    pub fn because_of(reason: Reason) -> Self {
        Self::that_says(reason.text())
    }

    #[must_use]
    pub fn that_says(text: &'static str) -> Self {
        Self {
            text,
            state: State::Waits,
        }
    }

    pub fn begins_a_try_with(&mut self, mouse: Mouse, places: &Places) -> bool {
        let is_over_the_button = mouse.button == Button::Left && places.button.holds(mouse.point);
        match (self.state, mouse.phase) {
            (State::Waits, MousePhase::Press) if is_over_the_button => {
                self.state = State::IsPressed;
                false
            }
            (State::IsPressed, MousePhase::Release) if is_over_the_button => {
                self.state = State::Waits;
                self.begins_a_try()
            }
            (State::IsPressed, MousePhase::Release) => {
                self.state = State::Waits;
                false
            }
            (
                State::Waits | State::IsPressed | State::Tries,
                MousePhase::Press
                | MousePhase::Release
                | MousePhase::Drag
                | MousePhase::Motion
                | MousePhase::PressThatActivates,
            ) => false,
        }
    }

    pub fn begins_a_try(&mut self) -> bool {
        let begins = self.state != State::Tries;
        self.state = State::Tries;
        begins
    }

    #[must_use]
    pub fn shapes(&self, places: &Places, colors: &Colors) -> Vec<Shape> {
        let text = colors.text.opaque();
        let (first, second) = sentences_of(self.text);
        let [place_of_the_first, place_of_the_second] = places.lines;
        let button = match self.state {
            State::Waits | State::IsPressed => text,
            State::Tries => colors.text.halfway_to(colors.background).opaque(),
        };
        vec![
            line_of_text(place_of_the_first, text, first),
            line_of_text(place_of_the_second, text, second),
            Shape::Fill {
                area: places.button,
                radius: RADIUS_OF_THE_BUTTON,
                color: button,
            },
            line_of_text(
                places.of_the_letters_in_the_button(),
                colors.background.opaque(),
                TRY_AGAIN.to_owned(),
            ),
        ]
    }

    #[must_use]
    pub fn elements(&self, places: &Places) -> Vec<Element> {
        vec![
            Element {
                number: NUMBER_OF_THE_REASON,
                list: None,
                area: places.of_the_text(),
                label: self.text.to_owned(),
                has_a_menu: false,
                kind: ElementKind::Text,
            },
            Element {
                number: NUMBER_OF_THE_BUTTON,
                list: None,
                area: places.button,
                label: TRY_AGAIN.to_owned(),
                has_a_menu: false,
                kind: match self.state {
                    State::Waits | State::IsPressed => ElementKind::Button,
                    State::Tries => ElementKind::Text,
                },
            },
        ]
    }
}

fn sentences_of(text: &str) -> (String, String) {
    match text.split_once(END_OF_THE_FIRST_SENTENCE) {
        Some((first, second)) => (format!("{first}."), second.to_owned()),
        None => (text.to_owned(), String::new()),
    }
}

fn line_of_text(area: Area, color: Color, text: String) -> Shape {
    Shape::Text {
        area,
        look: TextLook {
            is_in_the_font_of_the_terminal: false,
            is_bold: false,
            size: POINTS_OF_THE_TEXT,
        },
        align: TextAlign::Start,
        color,
        text,
    }
}
