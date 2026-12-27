#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
    pub cell_width: u16,
    pub cell_height: u16,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Output {
    pub bytes: Vec<u8>,
    pub is_the_last: bool,
}
