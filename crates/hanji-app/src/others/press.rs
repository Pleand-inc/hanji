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

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FromThePanel {
    Chose(Chosen),
    ConnectAgain,
    Copied(String),
}
