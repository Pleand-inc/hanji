use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::fault::NotWritten;
use hanji_configuration::pipe::told::{
    Allowed, Answer, Appearance, Button, Clipboard, Key, KeyPhase, KeysNotTaken, Letters, Metrics,
    ModifierKey, Mouse, MousePhase, Wheel, WheelUnit, WindowState,
};
use hanji_configuration::pipe::writer::Writer;

#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    Window(WindowState),
    Key(Key),
    ModifierKey(ModifierKey),
    Text(String),
    Composition(String),
    Mouse(Mouse),
    Wheel(Wheel),
    ThePointerLeft,
    ChosenInTheMenus(u32),
    Clipboard {
        question: u32,
        holds: Clipboard,
    },
    Drawn(Answer),
    Metrics(Metrics),
    Opened(Answer),
    ClipboardWritten(Answer),
    WhatIsAllowed(Allowed),
    TheNotificationWasClicked(u32),
    TheNotificationWasGiven(Answer),
    TheMenuEnded {
        number: u32,
        chosen_line: Option<u32>,
    },
    TheFolderPanelEnded {
        number: u32,
        folder: Option<String>,
    },
    TheFontsOfOneWidth(Vec<String>),
    OfTheOtherWindow(ConfigurationOfAWindow),
    TheKeysNotTaken(KeysNotTaken),
}

impl Said {
    #[must_use]
    pub fn ends_a_word(&self) -> bool {
        matches!(
            self,
            Self::Text(_)
                | Self::Key(Key {
                    phase: KeyPhase::Press | KeyPhase::Repeat,
                    ..
                })
                | Self::Mouse(Mouse {
                    phase: MousePhase::Press | MousePhase::PressThatActivates,
                    ..
                })
        )
    }

    fn kind(&self) -> u8 {
        match self {
            Self::Window(_) => 1,
            Self::Key(_) => 2,
            Self::ModifierKey(_) => 3,
            Self::Text(_) => 4,
            Self::Composition(_) => 5,
            Self::Mouse(_) => 6,
            Self::Wheel(_) => 7,
            Self::ThePointerLeft => 8,
            Self::ChosenInTheMenus(_) => 9,
            Self::Clipboard { .. } => 10,
            Self::Drawn(_) => 11,
            Self::Metrics(_) => 12,
            Self::Opened(_) => 15,
            Self::ClipboardWritten(_) => 16,
            Self::TheMenuEnded { .. } => 18,
            Self::TheFolderPanelEnded { .. } => 19,
            Self::WhatIsAllowed(_) => 21,
            Self::TheNotificationWasClicked(_) => 22,
            Self::TheNotificationWasGiven(_) => 23,
            Self::TheFontsOfOneWidth(_) => 24,
            Self::OfTheOtherWindow(_) => 25,
            Self::TheKeysNotTaken(_) => 26,
        }
    }

    pub fn message(&self) -> Result<Vec<u8>, NotWritten> {
        let mut writer = Writer::default();
        match self {
            Self::Window(state) => write_the_state(*state, &mut writer),
            Self::Key(key) => write_the_key(key, &mut writer)?,
            Self::ModifierKey(key) => {
                writer.number_of_2_bytes(key.code);
                writer.number_of_4_bytes(key.modifiers_after_it.0);
            }
            Self::Text(text) | Self::Composition(text) => writer.text(text)?,
            Self::Mouse(mouse) => write_the_mouse(*mouse, &mut writer),
            Self::Wheel(wheel) => write_the_wheel(*wheel, &mut writer),
            Self::ThePointerLeft => {}
            Self::Clipboard { question, holds } => {
                writer.number_of_4_bytes(*question);
                write_what_the_clipboard_holds(holds, &mut writer)?;
            }
            Self::WhatIsAllowed(allowed) => writer.byte(match allowed {
                Allowed::NotDecided => 0,
                Allowed::Nothing => 1,
                Allowed::Notifications => 2,
                Allowed::NotificationsAndMarks => 3,
            }),
            Self::ChosenInTheMenus(number) | Self::TheNotificationWasClicked(number) => {
                writer.number_of_4_bytes(*number);
            }
            Self::Drawn(answer)
            | Self::Opened(answer)
            | Self::ClipboardWritten(answer)
            | Self::TheNotificationWasGiven(answer) => {
                writer.number_of_4_bytes(answer.number);
                writer.flag(answer.is_done);
            }
            Self::Metrics(metrics) => write_the_metrics(metrics, &mut writer)?,
            Self::TheMenuEnded {
                number,
                chosen_line,
            } => {
                writer.number_of_4_bytes(*number);
                writer.flag(chosen_line.is_some());
                if let Some(line) = chosen_line {
                    writer.number_of_4_bytes(*line);
                }
            }
            Self::TheFolderPanelEnded { number, folder } => {
                writer.number_of_4_bytes(*number);
                writer.flag(folder.is_some());
                if let Some(folder) = folder {
                    writer.text(folder)?;
                }
            }
            Self::TheFontsOfOneWidth(families) => {
                writer.list(families, |writer, family| writer.text(family))?;
            }
            Self::OfTheOtherWindow(configuration) => writer.byte(configuration.number()),
            Self::TheKeysNotTaken(keys) => {
                for texts in [&keys.of_other_programs, &keys.without_use] {
                    writer.list(texts, |writer, key| writer.text(key))?;
                }
            }
        }
        writer.message(self.kind())
    }
}

fn write_the_state(state: WindowState, writer: &mut Writer) {
    writer.size(state.size);
    writer.length(state.scale);
    writer.flag(state.is_active);
    writer.flag(state.is_visible);
    writer.flag(state.is_moving);
    writer.flag(state.appearance == Appearance::Dark);
    writer.number_of_4_bytes(state.milliseconds_of_a_double_click);
}

fn write_the_key(key: &Key, writer: &mut Writer) -> Result<(), NotWritten> {
    writer.byte(match key.phase {
        KeyPhase::Press => 1,
        KeyPhase::Repeat => 2,
        KeyPhase::Release => 3,
    });
    writer.number_of_2_bytes(key.code);
    writer.number_of_4_bytes(key.modifiers.0);
    writer.text(&key.text)?;
    write_the_letters(&key.letters, writer)
}

fn write_the_letters(letters: &Letters, writer: &mut Writer) -> Result<(), NotWritten> {
    writer.text(&letters.given)?;
    writer.text(&letters.without_modifiers)?;
    writer.text(&letters.with_shift)?;
    writer.text(&letters.with_command)
}

fn write_the_mouse(mouse: Mouse, writer: &mut Writer) {
    writer.byte(match mouse.phase {
        MousePhase::Press => 1,
        MousePhase::Release => 2,
        MousePhase::Drag => 3,
        MousePhase::Motion => 4,
        MousePhase::PressThatActivates => 5,
    });
    writer.byte(match mouse.button {
        Button::Left => 0,
        Button::Right => 1,
        Button::Middle => 2,
        Button::Other(number) => number,
    });
    writer.byte(mouse.clicks);
    writer.number_of_4_bytes(mouse.modifiers.0);
    writer.point(mouse.point);
    for byte in mouse.milliseconds.to_le_bytes() {
        writer.byte(byte);
    }
}

fn write_the_wheel(wheel: Wheel, writer: &mut Writer) {
    writer.point(wheel.point);
    writer.number_of_4_bytes(wheel.modifiers.0);
    writer.length(wheel.right);
    writer.length(wheel.down);
    writer.flag(wheel.unit == WheelUnit::Points);
}

fn write_what_the_clipboard_holds(
    holds: &Clipboard,
    writer: &mut Writer,
) -> Result<(), NotWritten> {
    match holds {
        Clipboard::NeitherTextNorFiles => writer.byte(0),
        Clipboard::Text(text) => {
            writer.byte(1);
            writer.text(text)?;
        }
        Clipboard::Files(files) => {
            writer.byte(2);
            writer.list(files, |writer, file| writer.text(file))?;
        }
        Clipboard::MoreThanAskedFor => writer.byte(3),
    }
    Ok(())
}

fn write_the_metrics(metrics: &Metrics, writer: &mut Writer) -> Result<(), NotWritten> {
    writer.number_of_4_bytes(metrics.number);
    writer.size(metrics.cell);
    writer.number_of_2_bytes(metrics.width_in_pixels);
    writer.number_of_2_bytes(metrics.height_in_pixels);
    writer.length(metrics.line_of_macos);
    writer.length(metrics.line_of_the_terminal);
    writer.list(&metrics.families_in_use, |writer, family| {
        writer.text(family)
    })
}
