#![cfg(test)]

use hanji_protocol::terminal::Status;

use crate::world::World;

const SAYS_THAT_IT_WORKS: &str = "echo \x1b]7501;state=working\x1b\\ & pause";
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
