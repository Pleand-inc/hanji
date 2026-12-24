#![cfg(test)]

use crate::world::{TwoComputers, content_of, data_in, frames_of, handles, two_computers};
use hanji_channel::{Channel, FramesOnTheWay, Pace};
use std::collections::VecDeque;

const SECOND: u64 = 1_000;
const TEN_MINUTES: u64 = 600 * SECOND;
const STEP: usize = 10;
const BETWEEN_TWO_KEYS: u64 = 100;
const VIEWERS: usize = 16;
const BYTES_OF_A_SCREEN: usize = 1_024;
const BYTES_OF_ITS_TIME: usize = 8;
const MOST_UNTAKEN_SCREENS: usize = 2;
const MOST_FRAMES_OF_A_SECOND_AT_THE_RELAY: usize = 200;
const TAKEN: u8 = b't';
const KEY: u8 = b'k';

type Sent = (usize, Vec<u8>);

#[derive(Default)]
struct Relay {
    came_at: VecDeque<u64>,
}

impl Relay {
    fn takes_a_frame(&mut self, now: u64) {
        self.came_at.push_back(now);
        while self.came_at.front().is_some_and(|at| at + SECOND <= now) {
            self.came_at.pop_front();
        }
        assert!(
            self.came_at.len() <= MOST_FRAMES_OF_A_SECOND_AT_THE_RELAY,
            "the relay closes the connection at {now}"
        );
    }
}

struct Connection {
    pace: Pace,
    last_turn: usize,
}

impl Connection {
    fn new() -> Self {
        Self {
            pace: Pace::of_a_new_connection(),
            last_turn: 0,
        }
    }

    fn next_frame(&mut self, channels: &mut [Channel], now: u64) -> Option<Sent> {
        let count = channels.len();
        let after_the_last_one = self.last_turn + 1;
        for further in 0..count {
            let turn = (after_the_last_one + further) % count;
            let frames = FramesOnTheWay {
                of_the_channel: channels[turn].frames_on_the_way(),
                of_every_channel: channels.iter().map(Channel::frames_on_the_way).sum(),
                channels: count,
            };
            let allowance = self.pace.allowance(frames, now)?;
            if let Some(frame) = channels[turn].next_frame(allowance, now).unwrap() {
                self.pace.sent(now);
                self.last_turn = turn;
                return Some((turn, content_of(&frame)));
            }
        }
        None
    }

    fn sends(&mut self, channels: &mut [Channel], now: u64) -> Vec<Sent> {
        std::iter::from_fn(|| self.next_frame(channels, now)).collect()
    }
}

struct Viewer {
    channel: Channel,
    came: Vec<u8>,
    newest_screen: u64,
}

struct Office {
    connection: Connection,
    channels: Vec<Channel>,
    untaken: Vec<usize>,
    viewers: Vec<Viewer>,
}

fn screen_at(now: u64) -> Vec<u8> {
    let mut screen = now.to_le_bytes().to_vec();
    screen.resize(BYTES_OF_A_SCREEN, b' ');
    screen
}

impl Office {
    fn with_viewers(computers: &TwoComputers) -> Self {
        let (viewers, channels) = (0..VIEWERS)
            .map(|_| computers.open(0))
            .map(|(channel, holder)| {
                let viewer = Viewer {
                    channel,
                    came: Vec::new(),
                    newest_screen: 0,
                };
                (viewer, holder)
            })
            .unzip();
        Self {
            connection: Connection::new(),
            channels,
            untaken: vec![0; VIEWERS],
            viewers,
        }
    }

    fn prints(&mut self, now: u64) {
        for (channel, untaken) in self.channels.iter_mut().zip(&mut self.untaken) {
            if *untaken < MOST_UNTAKEN_SCREENS {
                channel.write(&screen_at(now));
                *untaken += 1;
            }
        }
    }

    fn sends(&mut self, now: u64) -> Vec<Sent> {
        self.connection.sends(&mut self.channels, now)
    }

    fn hears(&mut self, (turn, frame): &Sent, now: u64) {
        let channel = &mut self.channels[*turn];
        let events = channel.receive(frame, now);
        for byte in handles(channel, &events, now) {
            match byte {
                TAKEN => self.untaken[*turn] -= 1,
                KEY => {}
                other => panic!("no viewer writes the byte {other}"),
            }
        }
    }

    fn a_viewer_hears(&mut self, (turn, frame): &Sent, now: u64) {
        let viewer = &mut self.viewers[*turn];
        let events = viewer.channel.receive(frame, now);
        viewer
            .came
            .extend(handles(&mut viewer.channel, &events, now));
        while viewer.came.len() >= BYTES_OF_A_SCREEN {
            let screen = viewer.came.drain(..BYTES_OF_A_SCREEN).collect::<Vec<_>>();
            let time = screen[..BYTES_OF_ITS_TIME].try_into().unwrap();
            viewer.newest_screen = u64::from_le_bytes(time);
            viewer.channel.write(&[TAKEN]);
        }
    }

    fn the_viewers_type(&mut self) {
        for viewer in &mut self.viewers {
            viewer.channel.write(&[KEY]);
        }
    }

    fn the_viewers_send(&mut self, now: u64) -> Vec<Sent> {
        let mut sent = Vec::new();
        for (turn, viewer) in self.viewers.iter_mut().enumerate() {
            let frames = frames_of(&mut viewer.channel, now);
            sent.extend(frames.into_iter().map(|frame| (turn, frame)));
        }
        sent
    }

    fn time_passes(&mut self, now: u64) {
        let of_the_viewers = self.viewers.iter_mut().map(|viewer| &mut viewer.channel);
        for channel in self.channels.iter_mut().chain(of_the_viewers) {
            assert_eq!(channel.tick(now), [], "at {now}");
        }
    }

    fn every_viewer_has_a_screen_since(&self, time: u64) -> bool {
        self.viewers
            .iter()
            .all(|viewer| viewer.newest_screen >= time)
    }
}

#[test]
fn sixteen_viewers_of_one_holder_get_the_present_screen_for_ten_minutes() {
    let mut office = Office::with_viewers(&two_computers());
    let mut relay = Relay::default();
    for now in (0..TEN_MINUTES).step_by(STEP) {
        office.time_passes(now);
        office.prints(now);
        for sent in office.sends(now) {
            relay.takes_a_frame(now);
            office.a_viewer_hears(&sent, now);
        }
        for sent in office.the_viewers_send(now) {
            office.hears(&sent, now);
        }
        assert!(
            office.every_viewer_has_a_screen_since(now.saturating_sub(2 * SECOND)),
            "a viewer went on without the present screen at {now}"
        );
    }
}

#[test]
fn what_a_line_held_up_for_five_seconds_and_delivers_at_once_stays_below_the_bound_of_the_relay() {
    let (held_from, held_until, end) = (3 * SECOND, 8 * SECOND, 12 * SECOND);
    let mut office = Office::with_viewers(&two_computers());
    let mut relay = Relay::default();
    let (mut to_the_viewers, mut to_the_holder) = (Vec::new(), Vec::new());
    for now in (0..end).step_by(STEP) {
        office.time_passes(now);
        office.prints(now);
        if now.is_multiple_of(BETWEEN_TWO_KEYS) {
            office.the_viewers_type();
        }
        to_the_viewers.extend(office.sends(now));
        to_the_holder.extend(office.the_viewers_send(now));
        if (held_from..held_until).contains(&now) {
            continue;
        }
        if now == held_until {
            assert!(to_the_viewers.len() >= VIEWERS, "nothing was held up");
        }
        for sent in std::mem::take(&mut to_the_viewers) {
            relay.takes_a_frame(now);
            office.a_viewer_hears(&sent, now);
        }
        for sent in std::mem::take(&mut to_the_holder) {
            office.hears(&sent, now);
        }
    }
    assert!(office.every_viewer_has_a_screen_since(end - 2 * SECOND));
}

const BYTES_OF_A_TEXT: usize = 1_000_000;
const COUNT_OF_TEXTS: usize = 20;
const ONE_WAY: u64 = 2;

fn text(number: usize) -> Vec<u8> {
    (0..)
        .flat_map(|line| format!("text {number}, line {line}\n").into_bytes())
        .take(BYTES_OF_A_TEXT)
        .collect()
}

#[test]
fn texts_of_a_megabyte_that_are_pasted_over_a_fast_line_stay_below_the_bound_and_arrive_whole() {
    let (mut viewer, mut holder) = two_computers().open(0);
    let mut connection = Connection::new();
    let mut relay = Relay::default();
    let texts = (0..COUNT_OF_TEXTS).map(text).collect::<Vec<_>>();
    let mut to_paste = texts.iter();
    let mut to_the_holder = VecDeque::new();
    let mut to_the_viewer = VecDeque::new();
    let mut read = Vec::new();
    let mut now = 0;
    while read.len() < COUNT_OF_TEXTS * BYTES_OF_A_TEXT {
        if viewer.bytes_not_sent() == 0
            && let Some(text) = to_paste.next()
        {
            viewer.write(text);
        }
        for (_, frame) in connection.sends(std::slice::from_mut(&mut viewer), now) {
            relay.takes_a_frame(now);
            to_the_holder.push_back((now + ONE_WAY, frame));
        }
        while let Some((_, frame)) = to_the_holder.pop_front_if(|(at, _)| *at <= now) {
            let events = holder.receive(&frame, now);
            read.extend(handles(&mut holder, &events, now));
        }
        for frame in frames_of(&mut holder, now) {
            to_the_viewer.push_back((now + ONE_WAY, frame));
        }
        while let Some((_, frame)) = to_the_viewer.pop_front_if(|(at, _)| *at <= now) {
            assert_eq!(data_in(&viewer.receive(&frame, now)), b"");
        }
        now += 1;
        assert!(viewer.tick(now).is_empty() && holder.tick(now).is_empty());
        assert!(now < 120 * SECOND, "the pastes do not go on");
    }
    assert!(read == texts.concat(), "the texts did not arrive in order");
}
