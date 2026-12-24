#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ViewerColors {
    pub text: Option<Rgb>,
    pub background: Option<Rgb>,
}
