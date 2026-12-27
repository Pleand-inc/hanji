use crate::Source;

pub trait Awaited {
    fn source(&self) -> Source;
}

impl Awaited for Source {
    fn source(&self) -> Source {
        self.clone()
    }
}
