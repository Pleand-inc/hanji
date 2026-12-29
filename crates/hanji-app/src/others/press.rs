use hanji_trust::{DeviceId, GroupId, GroupKind, StatementId};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chosen {
    ThisComputer,
    Another(DeviceId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    Close,
    GoBack,
    Choose(Chosen),
    ConnectAgain,
    TurnOn,
    TurnOff,
    FoundThePersonalGroup,
    NameAnOrganisation,
    FoundTheOrganisation,
    Add(GroupKind),
    MarkAsAnAdministrator(bool),
    Approve,
    DoNotAdd,
    TypeACode,
    EnterTheCode,
    Join,
    DoNotJoin,
    StartTheSetUp,
    SetUpAnew,
    Show(GroupKind, DeviceId),
    AskWhetherToLetIn(DeviceId),
    LetIn(DeviceId),
    TakeOff(DeviceId),
    EndTheChannelOf(DeviceId),
    MakeAnAdministrator(DeviceId),
    Renew,
    StartTheRemoval(GroupKind, DeviceId),
    Keep(StatementId, bool),
    Remove,
    CopyTheGroup(GroupId),
}

impl Press {
    #[must_use]
    pub const fn needs_a_relay(self) -> bool {
        match self {
            Self::Choose(Chosen::Another(_))
            | Self::ConnectAgain
            | Self::TurnOn
            | Self::Add(_)
            | Self::TypeACode
            | Self::EnterTheCode => true,
            Self::Choose(Chosen::ThisComputer)
            | Self::Close
            | Self::GoBack
            | Self::TurnOff
            | Self::FoundThePersonalGroup
            | Self::NameAnOrganisation
            | Self::FoundTheOrganisation
            | Self::MarkAsAnAdministrator(_)
            | Self::Approve
            | Self::DoNotAdd
            | Self::Join
            | Self::DoNotJoin
            | Self::StartTheSetUp
            | Self::SetUpAnew
            | Self::Show(..)
            | Self::AskWhetherToLetIn(_)
            | Self::LetIn(_)
            | Self::TakeOff(_)
            | Self::EndTheChannelOf(_)
            | Self::MakeAnAdministrator(_)
            | Self::Renew
            | Self::StartTheRemoval(..)
            | Self::Keep(..)
            | Self::Remove
            | Self::CopyTheGroup(_) => false,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromThePanel {
    Chose(Chosen),
    ConnectAgain,
    Copied(String),
}
