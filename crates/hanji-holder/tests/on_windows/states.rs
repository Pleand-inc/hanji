#![cfg(test)]

use std::process::Command;
use std::time::Duration;

use hanji_protocol::terminal::Status;

use crate::viewer::room;
use crate::world::{World, wait_until};

const SAYS_THAT_IT_WORKS: &str = "echo \x1b]7501;state=working\x1b\\ & pause";
const HOLDER_OF_THE_TEST: &str = "HANJI_HOLDER_OF_THE_TEST";
const COUNTS_THE_CONSOLE_HOSTS_OF_THE_HOLDER: &str = "@(Get-CimInstance Win32_Process -Filter \
    \"Name = 'OpenConsole.exe' and ParentProcessId = $env:HANJI_HOLDER_OF_THE_TEST\").Count";
const LONGEST_END_OF_A_CONSOLE_HOST: Duration = Duration::from_secs(15);
const ASKS_WHICH_STATES_COUNT: &str = "$e=[char]27; \
    [Console]::Write($e+']7501;?'+$e+'\\'+$e+'[c'); \
    Start-Sleep -Milliseconds 2000; \
    $s=''; \
    while([Console]::KeyAvailable){$s+=[Console]::ReadKey($true).KeyChar}; \
    $s=$s.Replace([string]$e,'^'); \
    [Console]::WriteLine('answered:'+($s -match '7501;\\?:states=')); \
    [Console]::WriteLine($s); \
    Start-Sleep 30";

#[test]
fn a_state_that_a_program_of_a_tab_tells_is_told_to_a_viewer() {
    let world = World::named("state");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/c", SAYS_THAT_IT_WORKS]);
    viewer.until_it_reports(terminal, Status::Working);
}

#[test]
fn a_program_that_asks_which_states_count_gets_the_answer() {
    let world = World::named("question");
    let mut viewer = world.viewer();
    let command = ["powershell.exe", "-NoProfile", "-Command"];
    let terminal = viewer.opens(&[&command[..], &[ASKS_WHICH_STATES_COUNT]].concat());
    viewer.until_it_shows(terminal, "answered:");
    viewer.until_it_has_the_line(terminal, "answered:True");
}

fn console_hosts_of_the_holder_of(world: &World) -> usize {
    let told = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-Command",
            COUNTS_THE_CONSOLE_HOSTS_OF_THE_HOLDER,
        ])
        .env(HOLDER_OF_THE_TEST, world.number_of_the_holder().to_string())
        .output()
        .unwrap();
    assert!(told.status.success(), "{told:?}");
    String::from_utf8_lossy(&told.stdout)
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn the_console_host_of_a_tab_ends_when_the_program_of_the_tab_ended() {
    let world = World::named("host-ends");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/c", "pause"]);
    viewer.until_it_shows(terminal, ". . .");
    assert_eq!(console_hosts_of_the_holder_of(&world), 1);
    viewer.types(terminal, " ");
    viewer.until_it_ended(terminal);
    wait_until(
        "the end of the console host",
        LONGEST_END_OF_A_CONSOLE_HOST,
        || console_hosts_of_the_holder_of(&world) == 0,
    );
}

#[test]
fn a_holder_that_lacks_a_file_of_the_console_host_still_holds_the_program_of_a_tab() {
    let lacking: [(&str, &[&str]); 3] = [
        ("lacks-both", &[]),
        ("lacks-the-host", &["conpty.dll"]),
        ("lacks-the-library", &["OpenConsole.exe"]),
    ];
    for holder in lacking {
        let world = World::whose_holder_stands_with(holder);
        let mut viewer = world.viewer();
        let terminal = viewer.opens(&["cmd.exe"]);
        viewer.has_room(terminal, room(100, 30));
        viewer.types(terminal, "mode con & echo held-%OS%\r");
        viewer.until_it_has_the_line(terminal, "held-Windows_NT");
        let printed = viewer.text(terminal);
        let words: Vec<&str> = printed.split_whitespace().collect();
        assert!(words.contains(&"100") && words.contains(&"30"), "{printed}");
        assert_eq!(console_hosts_of_the_holder_of(&world), 0);
    }
}
