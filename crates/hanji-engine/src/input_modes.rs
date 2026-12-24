#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum KeyForm {
    #[default]
    Usual,
    Application,
}

impl KeyForm {
    pub(crate) fn chosen_by(on: bool) -> Self {
        if on { Self::Application } else { Self::Usual }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MouseReports {
    #[default]
    None,
    Presses,
    PressesAndDrags,
    AllMotion,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MouseForm {
    #[default]
    Usual,
    Sgr,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ModifyOtherKeys {
    #[default]
    Level0,
    Level2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InputModes {
    pub cursor_keys: KeyForm,
    pub keypad: KeyForm,
    pub mouse: MouseReports,
    pub mouse_form: MouseForm,
    pub wheel_sends_cursor_keys: bool,
    pub focus_is_reported: bool,
    pub paste_is_marked: bool,
    pub modify_other_keys: ModifyOtherKeys,
}

impl Default for InputModes {
    fn default() -> Self {
        Self {
            cursor_keys: KeyForm::default(),
            keypad: KeyForm::default(),
            mouse: MouseReports::default(),
            mouse_form: MouseForm::default(),
            wheel_sends_cursor_keys: true,
            focus_is_reported: false,
            paste_is_marked: false,
            modify_other_keys: ModifyOtherKeys::default(),
        }
    }
}
