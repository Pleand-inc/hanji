#![cfg(test)]

use hanji_protocol::terminal::Status;

use crate::world::World;

const SAYS_THAT_IT_WORKS: &str = "echo \x1b]7501;state=working\x1b\\ & pause";
const SAYS_THAT_IT_WORKS_AND_PRINTS: &str =
    "echo \x1b]7501;state=working\x1b\\ & echo held-alone & pause";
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

#[test]
fn a_holder_that_lacks_a_file_of_the_console_host_holds_a_tab_in_the_one_of_windows() {
    let lacking: [(&str, &[&str]); 3] = [
        ("lacks-both", &[]),
        ("lacks-the-host", &["conpty.dll"]),
        ("lacks-the-library", &["OpenConsole.exe"]),
    ];
    for holder in lacking {
        let world = World::whose_holder_stands_with(holder);
        let mut viewer = world.viewer();
        let terminal = viewer.opens(&["cmd.exe", "/c", SAYS_THAT_IT_WORKS_AND_PRINTS]);
        viewer.until_it_reports(terminal, Status::Working);
        viewer.until_it_has_the_line(terminal, "held-alone");
    }
}
