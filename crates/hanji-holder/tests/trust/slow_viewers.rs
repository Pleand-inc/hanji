#![cfg(test)]

use std::collections::VecDeque;
use std::fs;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hanji_channel::{Allowance, Channel, ChannelEvent, Envelope, MOST_BYTES_ON_THE_WAY, Message};
use hanji_holder::carrier::now;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{RequestNumber, Room, Size, TerminalNumber};
use hanji_protocol::viewer::{FromViewer, Show, Shown, Taken};
use hanji_trust::DeviceId;

use crate::device::Device;
use crate::relay_of_a_test::Guest;
use crate::shared_terminal::typed;
use crate::visit::{Visit, first_message};
use crate::visited::Visited;
use crate::window::{ROOM, Window, shows};
use crate::world::{PATIENCE, World};

const LARGE: Room = Room {
    size: Size {
        columns: 300,
        rows: 100,
    },
    ..ROOM
};
const BYTES_A_SECOND: u64 = 10 * 1_024;
const SHORT_LOOK: Duration = Duration::from_millis(20);
const LONGEST_WAY_OF_A_KEY: Duration = Duration::from_secs(5);
const LONGEST_WAIT_FOR_THE_PRESENT_SCREEN: Duration = Duration::from_secs(30);
const MOST_TIMES_ITS_SPEED: u32 = 2;

struct SlowViewer {
    device: DeviceId,
    channel: Channel,
    waiting: VecDeque<u8>,
    read: Vec<u8>,
    messages: Vec<FromHolder>,
    looked_at: Instant,
}

impl SlowViewer {
    fn over(visit: Visit) -> Self {
        let mut viewer = Self {
            device: visit.device,
            channel: visit.channel,
            waiting: VecDeque::new(),
            read: Vec::new(),
            messages: Vec::new(),
            looked_at: Instant::now(),
        };
        viewer.channel.write(&first_message());
        viewer
    }

    fn looks_at(&mut self, terminal: TerminalNumber, room: Room) {
        let show = FromViewer::Show(Show {
            request: RequestNumber(1),
            terminals: vec![Shown {
                terminal,
                room,
                since: None,
            }],
        });
        self.channel.write(&show.to_bytes().unwrap());
    }

    fn hears(&mut self, relay: &mut Guest) {
        while let Some(content) = relay.content_to(self.device, SHORT_LOOK) {
            let Message::Frame(frame) = Message::read(&content).unwrap() else {
                panic!("the holder does not know the channel");
            };
            for event in self.channel.receive(&frame.content, now()) {
                match event {
                    ChannelEvent::Data(bytes) => self.waiting.extend(bytes),
                    ChannelEvent::Statements(_) => {}
                    ChannelEvent::OpenTheNext | ChannelEvent::Ended(_) | ChannelEvent::Cut => {
                        panic!("{event:?} in the channel of a slow viewer")
                    }
                }
            }
            assert!(self.waiting.len() <= MOST_BYTES_ON_THE_WAY);
            if self.looked_at.elapsed() > SHORT_LOOK {
                return;
            }
        }
    }

    fn handles_what_the_time_allows(&mut self) {
        let passed = self.looked_at.elapsed();
        self.looked_at = Instant::now();
        let allowed = passed.as_millis() * u128::from(BYTES_A_SECOND) / 1_000;
        let allowed = usize::try_from(allowed).unwrap();
        let count = allowed.min(self.waiting.len());
        self.read.extend(self.waiting.drain(..count));
        self.channel.handled(count, now());
        while let Some((message, rest)) = message_at_the_start(&self.read).unwrap() {
            let (message, rest) = (FromHolder::read(message).unwrap(), rest.to_vec());
            self.read = rest;
            self.takes(message);
        }
    }

    fn takes(&mut self, message: FromHolder) {
        if let FromHolder::Screen(screen) = &message
            && !screen.more_follows
        {
            let taken = FromViewer::Taken(Taken {
                terminal: screen.terminal,
                sequence: screen.sequence,
            });
            self.channel.write(&taken.to_bytes().unwrap());
        }
        self.messages.push(message);
    }

    fn goes_on(&mut self, relay: &mut Guest) {
        while let Some(frame) = self
            .channel
            .next_frame(Allowance::EveryFrame, now())
            .unwrap()
        {
            relay.says(&Envelope::FromAMember(self.device, frame));
        }
        self.hears(relay);
        self.handles_what_the_time_allows();
    }

    fn time_that_the_output_on_the_way_takes(&self) -> Duration {
        let bytes = u64::try_from(self.waiting.len()).unwrap();
        Duration::from_millis(bytes * 1_000 / BYTES_A_SECOND)
    }

    fn has_shown(&self, terminal: TerminalNumber, text: &str) -> bool {
        self.messages.iter().any(|message| {
            matches!(message, FromHolder::Screen(screen) if shows(screen, (terminal, text)))
        })
    }
}

#[test]
fn control_c_on_a_slow_line_passes_the_output_and_the_present_screen_comes_within_30_seconds() {
    let laptop = Device::named("집 맥북", 230);
    let mut visited = Visited::by_the_personal_group_of("slow-control-c", &[&laptop]);
    fs::write(visited.world.base.join(".zshrc"), "").unwrap();
    let interrupted = visited.world.base.join("interrupted");
    let mut window = Window::attached_to(&visited.world);
    let agent = window.opens_lines(&format!(
        "trap 'echo yes > \"{}\"; echo the last line; exec cat' INT
         n=0; line=\"prints without a pause $(printf %0270d 0)\"
         while :; do echo \"$n $line\"; n=$((n+1)); done",
        interrupted.display()
    ));
    let mut slow = SlowViewer::over(visited.is_asked_by(&laptop).opened());
    slow.looks_at(agent, LARGE);
    let began = Instant::now();
    while slow.time_that_the_output_on_the_way_takes() < 2 * LONGEST_WAY_OF_A_KEY
        || !slow.has_shown(agent, "prints without a pause")
    {
        assert!(began.elapsed() < PATIENCE);
        slow.goes_on(&mut visited.relay);
    }
    assert!(!interrupted.exists());
    slow.channel.write(&typed(agent, "\u{3}"));
    let pressed = Instant::now();
    while !interrupted.exists() {
        assert!(pressed.elapsed() < LONGEST_WAY_OF_A_KEY);
        slow.goes_on(&mut visited.relay);
    }
    while !slow.has_shown(agent, "the last line") {
        assert!(pressed.elapsed() < LONGEST_WAIT_FOR_THE_PRESENT_SCREEN);
        slow.goes_on(&mut visited.relay);
    }
}

fn window_that_shows_50_mib_at_a_key(world: &World) -> (Window, TerminalNumber) {
    let mut window = Window::attached_to(world);
    let agent = window.opens_lines(
        "stty -echo; echo ready; read line; yes a line of much output | head -c 52428800; \
         echo; echo the last line; exec cat",
    );
    window.shows(agent);
    window.until_it_shows(agent, "ready");
    (window, agent)
}

fn waits_for_the_last_line(mut window: Window, agent: TerminalNumber) -> JoinHandle<()> {
    window.types(agent, "\n");
    thread::spawn(move || window.until_it_shows(agent, "the last line"))
}

#[test]
fn a_slow_viewer_of_50_mib_holds_up_nobody_and_shows_the_present_screen_after_them() {
    let laptop = Device::named("집 맥북", 231);
    let mut visited = Visited::by_the_personal_group_of("slow-line", &[&laptop]);
    fs::write(visited.world.base.join(".zshrc"), "").unwrap();
    let without_the_slow_viewer = World::named("no-slow-line");
    fs::write(without_the_slow_viewer.base.join(".zshrc"), "").unwrap();
    let (window, agent) = window_that_shows_50_mib_at_a_key(&visited.world);
    let (other_window, other_agent) = window_that_shows_50_mib_at_a_key(&without_the_slow_viewer);
    let mut slow = SlowViewer::over(visited.is_asked_by(&laptop).opened());
    slow.looks_at(agent, ROOM);
    let began = Instant::now();
    while !slow.has_shown(agent, "ready") {
        assert!(began.elapsed() < PATIENCE);
        slow.goes_on(&mut visited.relay);
    }
    let printed = Instant::now();
    let beside_the_slow_viewer = waits_for_the_last_line(window, agent);
    let without_a_slow_viewer = waits_for_the_last_line(other_window, other_agent);
    let mut its_speed = None;
    while !beside_the_slow_viewer.is_finished() {
        slow.goes_on(&mut visited.relay);
        if without_a_slow_viewer.is_finished() {
            let its_speed = *its_speed.get_or_insert_with(|| printed.elapsed());
            assert!(printed.elapsed() < MOST_TIMES_ITS_SPEED * its_speed);
        }
    }
    beside_the_slow_viewer.join().unwrap();
    let ended = Instant::now();
    while !slow.has_shown(agent, "the last line") {
        assert!(ended.elapsed() < LONGEST_WAIT_FOR_THE_PRESENT_SCREEN);
        slow.goes_on(&mut visited.relay);
    }
    without_a_slow_viewer.join().unwrap();
}
