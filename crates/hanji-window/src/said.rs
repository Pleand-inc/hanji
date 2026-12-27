use hanji_configuration::pipe::fault::NotWritten;
use hanji_configuration::pipe::told::{
    Answer, Appearance, Button, Key, KeyPhase, Letters, Metrics, ModifierKey, Mouse, MousePhase,
    Wheel, WheelUnit, WindowState,
};
use hanji_configuration::pipe::writer::Writer;

#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    Window(WindowState),
    Key(Key),
    ModifierKey(ModifierKey),
    Text(String),
    Mouse(Mouse),
    Wheel(Wheel),
    ThePointerLeft,
    Drawn(Answer),
    Metrics(Metrics),
}

impl Said {
    fn kind(&self) -> u8 {
        match self {
            Self::Window(_) => 1,
            Self::Key(_) => 2,
            Self::ModifierKey(_) => 3,
            Self::Text(_) => 4,
            Self::Mouse(_) => 6,
            Self::Wheel(_) => 7,
            Self::ThePointerLeft => 8,
            Self::Drawn(_) => 11,
            Self::Metrics(_) => 12,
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
            Self::Text(text) => writer.text(text)?,
            Self::Mouse(mouse) => write_the_mouse(*mouse, &mut writer),
            Self::Wheel(wheel) => write_the_wheel(*wheel, &mut writer),
            Self::ThePointerLeft => {}
            Self::Drawn(answer) => {
                writer.number_of_4_bytes(answer.number);
                writer.flag(answer.is_done);
            }
            Self::Metrics(metrics) => write_the_metrics(metrics, &mut writer)?,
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
