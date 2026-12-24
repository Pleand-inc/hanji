#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_protocol::numbers::{Numbering, TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use hanji_protocol::viewer::{FromViewer, Looking, ReadHistory};

use crate::desk::{Desk, Line, OverAChannel, OverTheSocket, opening};
use crate::device::Device;
use crate::visited::Visited;
use crate::world::World;

const TEN_SECONDS: Duration = Duration::from_secs(10);
const REST_OF_THE_45_SECONDS: Duration = Duration::from_secs(35);
const LINES_OF_AN_AGENT: &str = "printf '\\033]7501;state=working\\033\\\\'; read line
     printf '\\033]7501;state=done\\033\\\\'; exec cat";

struct LooksFromElsewhere {
    world: World,
    here: Desk<OverTheSocket>,
    elsewhere: Desk<OverAChannel>,
    tab: Tab,
}

fn is_answered<L: Line>(desk: &mut Desk<L>) {
    desk.asks(|request| {
        FromViewer::ReadHistory(ReadHistory {
            request,
            terminal: TerminalNumber(u64::MAX),
            numbering: Numbering(0),
            first_row: 0,
            count: 1,
        })
    });
}

fn looks_at<L: Line>(desk: &mut Desk<L>, tab: Option<TabNumber>) {
    desk.sends(&FromViewer::Looking(Looking {
        tab,
        is_in_front: true,
    }));
    is_answered(desk);
}

fn is_seen<L: Line>(desk: &Desk<L>, tab: TabNumber) -> bool {
    desk.tab(tab).last_report_was_seen
}

impl LooksFromElsewhere {
    fn of(name: &str, laptop: &Device) -> Self {
        let mut world = World::planned(name);
        fs::write(world.base.join(".zshrc"), "").unwrap();
        world.start();
        let mut visited = Visited::in_the_world_of_an_app(world, &[laptop]);
        let visit = visited.is_asked_by(laptop).opened();
        let mut elsewhere = Desk::elsewhere(visit, visited.relay);
        let tab = elsewhere.opens(opening(LINES_OF_AN_AGENT));
        looks_at(&mut elsewhere, Some(tab.number));
        let here = Desk::at_the_computer(&visited.world);
        Self {
            world: visited.world,
            here,
            elsewhere,
            tab,
        }
    }

    fn loses_its_net_and_its_agent_is_done_10_seconds_later(&mut self) {
        self.world.time_passes(TEN_SECONDS);
        is_answered(&mut self.elsewhere);
        self.world.time_passes(TEN_SECONDS);
        self.here.types(self.tab.agent, "\n");
        let tab = self.tab.number;
        self.here
            .until("a report that is seen", |desk| is_seen(desk, tab));
    }

    fn is_found_cut_45_seconds_after_its_last_frame(&mut self) {
        self.world.time_passes(REST_OF_THE_45_SECONDS);
        self.world
            .waits_for_the_access_log("a channel that is cut", |line| {
                line.event == "channel-ended" && line.reason == "cut"
            });
        is_answered(&mut self.here);
    }
}

#[test]
fn a_report_that_came_after_the_last_frame_of_a_lost_device_was_not_seen_by_it() {
    let laptop = Device::named("집 맥북", 240);
    let mut looks = LooksFromElsewhere::of("looks-of-a-lost-device", &laptop);
    looks.loses_its_net_and_its_agent_is_done_10_seconds_later();
    looks.is_found_cut_45_seconds_after_its_last_frame();
    assert!(!is_seen(&looks.here, looks.tab.number));
}

#[test]
fn a_report_that_somebody_else_saw_stays_seen_when_a_device_is_lost() {
    let laptop = Device::named("집 맥북", 241);
    let mut looks = LooksFromElsewhere::of("looks-of-two", &laptop);
    looks_at(&mut looks.here, Some(looks.tab.number));
    looks.loses_its_net_and_its_agent_is_done_10_seconds_later();
    looks_at(&mut looks.here, None);
    looks.is_found_cut_45_seconds_after_its_last_frame();
    assert!(is_seen(&looks.here, looks.tab.number));
}
