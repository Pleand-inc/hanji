#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Purpose {
    Loading,
    Building,
    Running,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Everywhere,
    Loading,
    Building,
    Running,
    LoadingAndRunning,
    BuildingAndRunning,
}

#[must_use]
pub fn allowed(purpose: Purpose, group: Group) -> bool {
    match group {
        Group::Everywhere => true,
        Group::Loading => is_loading(purpose),
        Group::Building => is_building(purpose),
        Group::Running => is_running(purpose),
        Group::LoadingAndRunning => !is_building(purpose),
        Group::BuildingAndRunning => !is_loading(purpose),
    }
}

fn is_loading(purpose: Purpose) -> bool {
    match purpose {
        Purpose::Loading => true,
        Purpose::Building | Purpose::Running => false,
    }
}

fn is_building(purpose: Purpose) -> bool {
    match purpose {
        Purpose::Building => true,
        Purpose::Loading | Purpose::Running => false,
    }
}

fn is_running(purpose: Purpose) -> bool {
    match purpose {
        Purpose::Running => true,
        Purpose::Loading | Purpose::Building => false,
    }
}
