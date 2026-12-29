#![cfg(test)]

use std::time::{Duration, Instant};

use crate::stage::{Stage, answer_of_powershell};

const TIME_WITH_A_NAMED_RELAY: Duration = Duration::from_mins(1);

fn count_of(rows: &str) -> String {
    answer_of_powershell(&format!("@({rows}).Count"))
}

#[test]
fn neither_program_looks_up_the_relay_of_a_line_or_connects_to_it() {
    let stage = Stage::named("relay");
    stage.runs_cmd_with_the_lines("set relay relay.example.org\nset font-size 15");
    let mut window = stage.opens_a_window();
    window.until_the_text_has(15.0);
    window.until_it_shows_a_prompt();
    let programs = format!("{}, {}", window.number_of_the_app(), stage.holder());
    let connections =
        format!("Get-NetTCPConnection | Where-Object {{ $_.OwningProcess -in {programs} }}");
    let lookups = "Get-DnsClientCache | Where-Object { $_.Entry -eq 'relay.example.org' }";

    let begun = Instant::now();
    while begun.elapsed() < TIME_WITH_A_NAMED_RELAY {
        assert_eq!(count_of(&connections), "0");
        assert_eq!(count_of(lookups), "0");
    }
}
