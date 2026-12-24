#![cfg(test)]

use hanji_trust::{Record, Statement, statements_in};

const CASES: &str = include_str!("../cases/members.txt");

pub fn bytes_of(hexadecimal: &str) -> Vec<u8> {
    (0..hexadecimal.len())
        .step_by(2)
        .map(|place| hexadecimal.get(place..place + 2).unwrap())
        .map(|digits| u8::from_str_radix(digits, 16).unwrap())
        .collect()
}

struct Case {
    name: String,
    statements: Vec<Vec<u8>>,
    at: u64,
    members: Vec<Vec<u8>>,
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::<Case>::new();
    for line in CASES.lines().filter(|line| !line.is_empty()) {
        let (kind, value) = line.split_once(' ').unwrap();
        if kind == "case" {
            cases.push(Case {
                name: value.to_owned(),
                statements: Vec::new(),
                at: 0,
                members: Vec::new(),
            });
            continue;
        }
        let case = cases.last_mut().unwrap();
        match kind {
            "statement" => case.statements.push(bytes_of(value)),
            "at" => case.at = value.parse().unwrap(),
            "member" => case.members.push(bytes_of(value)),
            other => panic!("{other} is no line of a case"),
        }
    }
    cases
}

#[test]
fn statements_that_another_program_wrote_give_the_members_that_it_names() {
    let cases = cases();
    assert_eq!(cases.len(), 8);
    for case in cases {
        let statements = case
            .statements
            .iter()
            .filter_map(|bytes| Statement::read(bytes).ok())
            .collect::<Vec<_>>();
        let record = Record::of(statements).unwrap();
        let mut members = record
            .members_at(case.at)
            .into_iter()
            .map(|member| member.device.bytes().to_vec())
            .collect::<Vec<_>>();
        members.sort();
        assert_eq!(members, case.members, "{}", case.name);
        assert_eq!(statements_in(&record.to_bytes()), record.to_give());
    }
}
