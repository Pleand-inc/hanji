use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::windows::fs::MetadataExt;

use hanji_system::name_of_this_computer;
use interprocess::os::windows::named_pipe::{PipeListenerOptions, pipe_mode::Bytes};

use crate::rights::{the_user_and_the_system, who_may_use_the_pipe};
use crate::world::World;

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

fn opened(pipe: &str) -> io::Result<File> {
    File::options().read(true).write(true).open(pipe)
}

#[test]
fn the_pipe_is_for_the_user_and_the_system_and_no_socket_file_is_made() {
    let world = World::named("rights-of-the-pipe");
    let pipe = opened(&world.name_of_the_pipe()).unwrap();
    assert_eq!(who_may_use_the_pipe(&pipe), the_user_and_the_system());
    for entry in fs::read_dir(&world.folder).unwrap() {
        let entry = entry.unwrap();
        let attributes = entry.metadata().unwrap().file_attributes();
        assert_eq!(attributes & FILE_ATTRIBUTE_REPARSE_POINT, 0, "{entry:?}");
    }
}

#[test]
fn a_client_of_another_computer_is_refused() {
    let world = World::named("other-computer");
    let pipe = world.name_of_the_pipe();
    let over_the_network = pipe.replacen(r"\\.\", &format!(r"\\{}\", name_of_this_computer()), 1);
    assert_ne!(pipe, over_the_network);
    opened(&over_the_network).unwrap_err();
    opened(&pipe).unwrap();
}

#[test]
fn each_start_has_a_new_name_after_an_end_and_after_a_kill() {
    let mut world = World::named("names-of-the-pipe");
    let mut names = BTreeSet::from([world.name_of_the_pipe()]);
    world.end();
    world.start();
    names.insert(world.name_of_the_pipe());
    world.kill();
    world.start();
    names.insert(world.name_of_the_pipe());
    assert_eq!(names.len(), 3);
    world.viewer();
}

#[test]
fn nobody_calls_at_a_pipe_of_the_name_that_an_ended_holder_had() {
    let mut world = World::named("old-name");
    let old_name = world.name_of_the_pipe();
    world.kill();
    let of_another = PipeListenerOptions::new()
        .path(old_name.as_str())
        .create_duplex::<Bytes>()
        .unwrap();
    of_another.set_nonblocking(true).unwrap();
    world.start();
    assert_ne!(world.name_of_the_pipe(), old_name);
    world.viewer();
    let caller = of_another.accept().map(drop);
    assert_eq!(caller.unwrap_err().kind(), ErrorKind::WouldBlock);
}
