use crate::pipe::fault::Fault;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConfigurationOfAWindow {
    ReadsTheFilesAgain,
    IsTheDefault,
    IsThatOfTheFiles,
}

impl ConfigurationOfAWindow {
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Self::ReadsTheFilesAgain => 1,
            Self::IsTheDefault => 2,
            Self::IsThatOfTheFiles => 3,
        }
    }

    pub fn numbered(number: u8) -> Result<Self, Fault> {
        match number {
            1 => Ok(Self::ReadsTheFilesAgain),
            2 => Ok(Self::IsTheDefault),
            3 => Ok(Self::IsThatOfTheFiles),
            other => Err(Fault::NotAValue(other)),
        }
    }
}
