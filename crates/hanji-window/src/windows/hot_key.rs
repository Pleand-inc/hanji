use winsafe::{HWND, SysResult, co};

const NUMBER_OF_THE_KEY: i32 = 1;

#[derive(Clone, Copy)]
pub struct HotKey {
    modifiers: co::MOD,
    virtual_key: co::VK,
}

#[must_use]
pub fn key_of_the_quick_terminal() -> HotKey {
    HotKey {
        modifiers: co::MOD::CONTROL | co::MOD::ALT,
        virtual_key: co::VK::RETURN,
    }
}

impl HotKey {
    pub fn take_for(self, window: &HWND) -> SysResult<()> {
        let once_while_it_is_held = self.modifiers | co::MOD::NOREPEAT;
        window.RegisterHotKey(NUMBER_OF_THE_KEY, once_while_it_is_held, self.virtual_key)
    }
}
