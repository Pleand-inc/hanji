#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use hanji_holder::programs::{Reason, Wanted};

use crate::holder::{Holder, NUMBERED_PROMPTS, Plan, command, lines_of, write_program};

#[test]
fn a_drawer_shell_starts_in_its_folder_and_goes_where_its_startup_file_goes() {
    let mut holder = Holder::new(&Plan::named("drawer-folder"));
    holder.write_in_the_home(
        ".zshrc",
        &format!("print \"read in $PWD\"\ncd /tmp\n{NUMBERED_PROMPTS}"),
    );
    let terminal = holder.run(Wanted::DrawerShell);
    holder.until_it_shows(terminal, "prompt 1 in /tmp");
    assert!(holder.text(terminal).contains("read in /usr/share"));
}

#[test]
fn a_program_runs_in_the_folder_that_was_asked_for() {
    let mut holder = Holder::new(&Plan::named("folder"));
    let work = holder.home.join("work");
    fs::create_dir(&work).unwrap();
    for (asked, folder) in [
        ("/usr/share", "/usr/share"),
        ("~/work", work.to_str().unwrap()),
    ] {
        let request = holder.request(command(&["/bin/pwd"]), asked);
        let terminal = request.terminal;
        holder.start(request);
        holder.until_it_ended(terminal);
        assert_eq!(holder.text(terminal).trim(), folder);
    }
}

#[test]
fn a_command_runs_in_its_folder_after_a_startup_file_that_left_it() {
    let mut holder = Holder::new(&Plan::named("startup-that-leaves"));
    holder.write_in_the_home(".zshrc", "cd /tmp\n");
    let terminal = holder.begin(lines_of("echo \"named $PWD\"; /bin/pwd -P"));
    holder.until_it_ended(terminal);
    let text = holder.text(terminal);
    assert!(text.contains("named /usr/share"));
    assert!(text.contains("\n/usr/share"));
}

#[test]
fn a_folder_that_cannot_be_used_refuses_the_start_and_nothing_runs() {
    let mut holder = Holder::new(&Plan::named("no-folder"));
    let marker = holder.folder.join("marker");
    let closed = holder.folder.join("closed");
    fs::create_dir(&closed).unwrap();
    fs::create_dir(holder.folder.join("other")).unwrap();
    fs::write(holder.folder.join("file"), "").unwrap();
    let agent = holder.folder.join("agent");
    write_program(
        &agent,
        &format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
    );
    holder.write_in_the_home(".zshrc", &format!("touch '{}'\n", marker.display()));
    fs::set_permissions(&closed, Permissions::from_mode(0o000)).unwrap();
    let folders = [
        holder.folder.join("deleted").display().to_string(),
        holder.folder.join("file").display().to_string(),
        closed.display().to_string(),
        "work/home".to_owned(),
        "~/../other".to_owned(),
    ];
    for folder in &folders {
        for wanted in [command(&[agent.to_str().unwrap()]), Wanted::DrawerShell] {
            let request = holder.request(wanted, folder);
            let terminal = request.terminal;
            holder.start(request);
            assert_eq!(
                holder.until_it_failed(terminal),
                Reason::FolderMissing,
                "{folder}"
            );
        }
    }
    holder.until_nothing_is_open();
    fs::set_permissions(&closed, Permissions::from_mode(0o700)).unwrap();
    assert!(!marker.exists());
}
