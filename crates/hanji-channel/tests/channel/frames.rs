#![cfg(test)]

use crate::world::{data_in, frames_of, pass, two_computers};
use hanji_channel::{Channel, ChannelEvent, EndReason, MOST_BYTES_OF_A_SEALED_FRAME};
use hanji_trust::Statement;

fn channel() -> (Channel, Channel) {
    two_computers().open(0)
}

fn frame_with(channel: &mut Channel, bytes: &[u8]) -> Vec<u8> {
    channel.write(bytes);
    let mut frames = frames_of(channel, 0);
    assert_eq!(frames.len(), 1);
    frames.remove(0)
}

#[test]
fn a_changed_or_cut_frame_ends_the_channel_and_nothing_of_it_is_acted_on() {
    let changes: [fn(&mut Vec<u8>); 4] = [
        |frame| frame[0] ^= 1,
        |frame| {
            let last = frame.len() - 1;
            frame[last] ^= 128;
        },
        |frame| {
            frame.pop();
        },
        Vec::clear,
    ];
    for change in changes {
        let (mut viewer, mut holder) = channel();
        let mut frame = frame_with(&mut viewer, b"rm -r build\r");
        change(&mut frame);
        assert_eq!(
            holder.receive(&frame, 0),
            [ChannelEvent::Ended(EndReason::FrameNotAuthentic)]
        );
        let next = frame_with(&mut viewer, b"ls\r");
        assert_eq!(holder.receive(&next, 0), []);
        assert_eq!(
            pass(&mut holder, &mut viewer, 0),
            [ChannelEvent::Ended(EndReason::FrameNotAuthentic)]
        );
        assert!(holder.is_over() && viewer.is_over());
    }
}

#[test]
fn a_repeated_frame_reaches_the_program_once_and_ends_the_channel() {
    let (mut viewer, mut holder) = channel();
    let frame = frame_with(&mut viewer, b"ls\r");
    assert_eq!(
        holder.receive(&frame, 0),
        [ChannelEvent::Data(b"ls\r".to_vec())]
    );
    assert_eq!(
        holder.receive(&frame, 0),
        [ChannelEvent::Ended(EndReason::FrameNotAuthentic)]
    );
}

#[test]
fn a_frame_that_comes_before_the_one_sent_first_ends_the_channel() {
    let (mut viewer, mut holder) = channel();
    let first = frame_with(&mut viewer, b"first");
    let second = frame_with(&mut viewer, b"second");
    assert_eq!(
        holder.receive(&second, 0),
        [ChannelEvent::Ended(EndReason::FrameNotAuthentic)]
    );
    assert_eq!(holder.receive(&first, 0), []);
}

#[test]
fn a_frame_of_another_channel_of_the_same_devices_does_not_hold() {
    let computers = two_computers();
    let (mut of_yesterday, _) = computers.open(0);
    let (_, mut of_today) = computers.open(0);
    let frame = frame_with(&mut of_yesterday, b"ls\r");
    assert_eq!(
        of_today.receive(&frame, 0),
        [ChannelEvent::Ended(EndReason::FrameNotAuthentic)]
    );
}

#[test]
fn a_frame_above_the_largest_size_ends_the_channel_with_that_reason() {
    let (mut viewer, mut holder) = channel();
    assert_eq!(
        holder.receive(&vec![0; MOST_BYTES_OF_A_SEALED_FRAME + 1], 0),
        [ChannelEvent::Ended(EndReason::FrameTooLarge)]
    );
    assert_eq!(
        pass(&mut holder, &mut viewer, 0),
        [ChannelEvent::Ended(EndReason::FrameTooLarge)]
    );
}

#[test]
fn a_long_message_passes_in_several_frames_of_at_most_the_largest_size() {
    let (mut viewer, mut holder) = channel();
    let message = (0..=250_u8).cycle().take(300_000).collect::<Vec<_>>();
    viewer.write(&message);
    let mut read = Vec::new();
    let mut lengths = Vec::new();
    for now in (0..10_000).step_by(500) {
        for frame in frames_of(&mut viewer, now) {
            lengths.push(frame.len());
            let bytes = data_in(&holder.receive(&frame, now));
            holder.handled(bytes.len(), now);
            read.extend(bytes);
        }
        pass(&mut holder, &mut viewer, now);
    }
    assert_eq!(read, message);
    assert_eq!(lengths.iter().max(), Some(&MOST_BYTES_OF_A_SEALED_FRAME));
    assert_eq!(lengths.len(), 5);
}

#[test]
fn an_end_tells_its_reason_inside_the_channel() {
    for reason in [
        EndReason::TurnedOff,
        EndReason::TakenOffTheList,
        EndReason::NotAMember,
        EndReason::EndedAtTheComputer,
        EndReason::NewerVersionNeeded,
        EndReason::WindowLeft,
        EndReason::HandedOver,
    ] {
        let (mut viewer, mut holder) = channel();
        holder.end(reason);
        assert_eq!(
            pass(&mut holder, &mut viewer, 0),
            [ChannelEvent::Ended(reason)]
        );
        assert!(holder.is_over() && viewer.is_over());
        assert_eq!(viewer.lost(), []);
    }
}

#[test]
fn an_end_that_takes_the_way_of_a_device_drops_what_waits_and_acts_on_nothing_more() {
    let (mut viewer, mut holder) = channel();
    let input = frame_with(&mut viewer, b"ls\r");
    holder.write(b"output that was not sent");
    holder.end(EndReason::TakenOffTheList);
    assert_eq!(holder.receive(&input, 0), []);
    assert_eq!(
        pass(&mut holder, &mut viewer, 0),
        [ChannelEvent::Ended(EndReason::TakenOffTheList)]
    );
}

#[test]
fn a_viewer_that_leaves_sends_what_was_typed_before_its_end() {
    let (mut viewer, mut holder) = channel();
    viewer.write(b"last words");
    viewer.end(EndReason::WindowLeft);
    viewer.write(b"after the end");
    assert_eq!(
        pass(&mut viewer, &mut holder, 0),
        [
            ChannelEvent::Data(b"last words".to_vec()),
            ChannelEvent::Ended(EndReason::WindowLeft),
        ]
    );
}

#[test]
fn a_connection_that_ends_without_a_word_is_a_cut() {
    let (mut viewer, _) = channel();
    assert_eq!(viewer.lost(), [ChannelEvent::Cut]);
    assert_eq!(viewer.lost(), []);
    assert!(viewer.is_over());
    assert_eq!(
        viewer.acts_next_at(hanji_channel::Allowance::EveryFrame),
        None
    );
}

#[test]
fn statements_travel_in_a_channel_before_the_bytes_that_wait() {
    let computers = two_computers();
    let (mut viewer, mut holder) = computers.open(0);
    let statements = computers.record.to_give();
    holder.write(b"output");
    holder.give(&statements);
    let events = pass(&mut holder, &mut viewer, 0);
    assert_eq!(
        events,
        [
            ChannelEvent::Statements(statements.clone()),
            ChannelEvent::Data(b"output".to_vec()),
        ]
    );
    let identities = statements
        .iter()
        .map(Statement::identity)
        .collect::<Vec<_>>();
    assert_eq!(identities.len(), 2);
}
