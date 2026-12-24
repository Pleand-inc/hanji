#![cfg(test)]

use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{GroupId, GroupKind, Record, Widening};

use crate::app::App;
use crate::device::{Device, Person, approve};
use crate::relay_of_a_test::Guest;
use crate::visit::{Asked, asks};
use crate::world::{World, seconds};

pub struct Visited {
    pub world: World,
    pub app: App,
    pub person: Person,
    pub group: GroupId,
    pub relay: Guest,
}

pub struct InAnOrganisation {
    pub world: World,
    pub app: App,
    pub person: Person,
    pub administrator: Device,
    pub record: Record,
}

impl Visited {
    pub fn by_the_personal_group_of(name: &str, devices: &[&Device]) -> Self {
        Self::in_the_world_of_an_app(World::named(name), devices)
    }

    pub fn in_the_world_of_an_app(world: World, devices: &[&Device]) -> Self {
        let mut app = world.app();
        let person = app.sets_up();
        let group = app.founds(&person, GroupKind::Personal);
        for device in devices {
            let approval = (group, approve(device.card()));
            assert_eq!(app.states(&person, approval), AnswerToAnAct::Accepted);
        }
        app.turns_it_on(&person);
        let relay = world.relay.takes(group, person.id());
        Self {
            world,
            app,
            person,
            group,
            relay,
        }
    }

    pub fn is_asked_by(&mut self, device: &Device) -> Asked {
        let way = (self.group, &self.person.card);
        asks(device, way, &mut self.relay)
    }
}

impl InAnOrganisation {
    pub fn with(name: &str, colleagues: &[&Device]) -> Self {
        let world = World::named(name);
        let mut app = world.app();
        let person = app.sets_up();
        let administrator = Device::named("관리자 맥", 100);
        let mut record = administrator.founds(GroupKind::Organisation, seconds());
        for card in colleagues
            .iter()
            .map(|colleague| colleague.card())
            .chain([&person.card])
        {
            let approval = (approve(card), seconds());
            record.take(vec![
                administrator.states_elsewhere(record.group(), approval),
            ]);
        }
        let joining = Widening::Join(record.to_bytes());
        assert_eq!(app.widens(&person, joining), AnswerToAnAct::Accepted);
        Self {
            world,
            app,
            person,
            administrator,
            record,
        }
    }
}
