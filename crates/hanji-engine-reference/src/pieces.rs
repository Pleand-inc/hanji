use hanji_engine::terminal::Size;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Piece {
    Output(Vec<u8>),
    Size(Size),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Stream {
    pub size: Size,
    pub pieces: Vec<Piece>,
}

impl Stream {
    #[must_use]
    pub fn of_output(size: Size, output: &[u8]) -> Self {
        Self {
            size,
            pieces: vec![Piece::Output(output.to_vec())],
        }
    }

    #[must_use]
    pub fn changes_the_size(&self) -> bool {
        self.pieces
            .iter()
            .any(|piece| matches!(piece, Piece::Size(_)))
    }
}
