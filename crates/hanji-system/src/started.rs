use crate::Program;

#[derive(Debug)]
pub struct Started {
    pub program: Program,
    pub distribution: Option<String>,
}
