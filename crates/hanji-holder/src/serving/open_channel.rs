use std::fmt;
use std::os::unix::net::UnixStream;
use std::time::Instant;

use hanji_channel::{Allowance, Call, Channel, ChannelEvent, EndReason, Failure};
use hanji_trust::{DeviceId, GroupId, Statement};

use super::line::Line;
use super::waiting::{Interests, Ready};
use crate::tabs::ConnectionNumber;

const MOST_OUTPUT_THAT_WAITS: usize = 64 * 1_024;

pub struct OpenChannel {
    channel: Channel,
    line: Line,
    viewer: ConnectionNumber,
    not_handled: usize,
    heard_last: Instant,
    has_ended: bool,
}

impl fmt::Debug for OpenChannel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenChannel")
            .field("call", self.channel.call())
            .field("viewer", &self.viewer)
            .field("has_ended", &self.has_ended)
            .finish_non_exhaustive()
    }
}

impl OpenChannel {
    pub fn of_a_viewer(
        channel: Channel,
        (stream, viewer): (UnixStream, ConnectionNumber),
        now: Instant,
    ) -> Self {
        Self {
            channel,
            line: Line::over(stream),
            viewer,
            not_handled: 0,
            heard_last: now,
            has_ended: false,
        }
    }

    pub const fn call(&self) -> &Call {
        self.channel.call()
    }

    pub const fn device(&self) -> DeviceId {
        self.call().asking
    }

    pub const fn group(&self) -> GroupId {
        self.call().group
    }

    pub const fn viewer(&self) -> ConnectionNumber {
        self.viewer
    }

    pub const fn is_open(&self) -> bool {
        !self.has_ended
    }

    fn takes_output(&self) -> bool {
        self.is_open()
            && !self.line.is_over()
            && self.channel.bytes_not_sent() < MOST_OUTPUT_THAT_WAITS
    }

    pub fn gather(&self, interests: &mut Interests) {
        if self.takes_output() {
            interests.wait_to_read(&self.line);
        }
        if self.line.has_unsent() && !self.line.is_over() {
            interests.wait_to_write(&self.line);
        }
    }

    pub fn has_output(&self, ready: &Ready) -> bool {
        ready.reads(&self.line)
    }

    pub fn take_the_output(&mut self) {
        if self.takes_output() {
            self.line.receive();
            self.channel.write(&self.line.hand_out_what_came());
        }
    }

    pub fn was_left_by_the_loop(&self) -> bool {
        self.is_open() && self.line.is_over()
    }

    pub fn take_input(&mut self, bytes: Vec<u8>) {
        self.not_handled = self.not_handled.saturating_add(bytes.len());
        self.line.put(bytes);
    }

    pub fn pass_the_input_on(&mut self, (now, milliseconds): (Instant, u64)) {
        if self.line.send(now) && self.not_handled > 0 {
            self.channel.handled(self.not_handled, milliseconds);
            self.not_handled = 0;
        }
    }

    pub fn give(&mut self, statements: &[Statement]) {
        self.channel.give(statements);
    }

    pub fn end(&mut self, reason: EndReason) {
        self.channel.end(reason);
        self.has_ended = true;
    }

    pub fn has_ended(&mut self) {
        self.has_ended = true;
    }

    pub fn is_done(&self) -> bool {
        self.channel.is_over() && (self.line.is_over() || !self.line.has_unsent())
    }

    pub fn is_lost(&mut self) -> Vec<ChannelEvent> {
        self.channel.lost()
    }

    pub const fn heard_last(&self) -> Instant {
        self.heard_last
    }

    pub fn receive(
        &mut self,
        content: &[u8],
        (now, milliseconds): (Instant, u64),
    ) -> Vec<ChannelEvent> {
        self.heard_last = now;
        self.channel.receive(content, milliseconds)
    }

    pub fn tick(&mut self, now: u64) -> Vec<ChannelEvent> {
        self.channel.tick(now)
    }

    pub fn frames_on_the_way(&self) -> usize {
        self.channel.frames_on_the_way()
    }

    pub fn has_something_to_send(&self) -> bool {
        !self.channel.is_over()
    }

    pub fn acts_next_at(&self, allowance: Allowance) -> Option<u64> {
        self.channel.acts_next_at(allowance)
    }

    pub fn next_frame(
        &mut self,
        allowance: Allowance,
        now: u64,
    ) -> Result<Option<Vec<u8>>, Failure> {
        self.channel.next_frame(allowance, now)
    }
}
