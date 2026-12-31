#![cfg(test)]

use std::{fmt, iter};

use hanji_protocol::versions::SPOKEN;

const FIRST_LISTED: u16 = 2;

const VERSIONS_THAT_BROUGHT_A_PROTOCOL: [Brought; 6] = [
    Brought {
        protocol: 2,
        programs: Version([0, 2, 0]),
    },
    Brought {
        protocol: 3,
        programs: Version([0, 3, 0]),
    },
    Brought {
        protocol: 4,
        programs: Version([0, 4, 0]),
    },
    Brought {
        protocol: 5,
        programs: Version([0, 5, 0]),
    },
    Brought {
        protocol: 6,
        programs: Version([0, 6, 0]),
    },
    Brought {
        protocol: 7,
        programs: Version([0, 7, 0]),
    },
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Version([u32; 3]);

impl Version {
    fn of_the_programs() -> Self {
        let numbers = env!("CARGO_PKG_VERSION")
            .split('.')
            .map(|number| number.parse().unwrap())
            .collect::<Vec<u32>>();
        Self(numbers.try_into().unwrap())
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self([first, second, third]) = self;
        write!(formatter, "{first}.{second}.{third}")
    }
}

#[derive(Clone, Copy)]
struct Brought {
    protocol: u16,
    programs: Version,
}

#[derive(Clone, Copy)]
struct Programs {
    version: Version,
    highest_protocol: u16,
}

#[derive(PartialEq, Eq, Debug)]
enum Fault {
    NotListed { protocol: u16, programs: Version },
    NotSpoken { protocol: u16, programs: Version },
    NotNewerThanTheEntryBefore { protocol: u16, programs: Version },
    ProgramsOlderThanTheirEntry { protocol: u16, programs: Version },
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotListed { protocol, programs } => write!(
                formatter,
                "{} has no entry for the version {protocol} of the protocol, and the programs have the version {programs}: raise the version in Cargo.toml and add the entry",
                file!()
            ),
            Self::NotSpoken { protocol, programs } => write!(
                formatter,
                "the list names the version {protocol} of the protocol, which the programs of the version {programs} do not speak"
            ),
            Self::NotNewerThanTheEntryBefore { protocol, programs } => write!(
                formatter,
                "the entry of the version {protocol} of the protocol names {programs}, which is not newer than the version of the entry before it"
            ),
            Self::ProgramsOlderThanTheirEntry { protocol, programs } => write!(
                formatter,
                "the programs have the version {programs}, which is older than the entry of the version {protocol} of the protocol"
            ),
        }
    }
}

fn every_protocol_is_listed(programs: Programs, list: &[Brought]) -> Result<(), Fault> {
    let newest = list.last().map_or(FIRST_LISTED, |brought| brought.protocol);
    let listed = list.iter().map(|brought| Some(brought.protocol));
    (FIRST_LISTED..=newest.max(programs.highest_protocol))
        .zip(listed.chain(iter::repeat(None)))
        .find(|(expected, listed)| *listed != Some(*expected))
        .map_or(Ok(()), |(protocol, _)| {
            Err(Fault::NotListed {
                protocol,
                programs: programs.version,
            })
        })
}

fn each_entry_is_newer(list: &[Brought]) -> Result<(), Fault> {
    list.iter()
        .zip(list.iter().skip(1))
        .find(|(before, brought)| brought.programs <= before.programs)
        .map_or(Ok(()), |(_, brought)| {
            Err(Fault::NotNewerThanTheEntryBefore {
                protocol: brought.protocol,
                programs: brought.programs,
            })
        })
}

fn programs_fit_the_last_entry(programs: Programs, list: &[Brought]) -> Result<(), Fault> {
    let Some(newest) = list.last() else {
        return Ok(());
    };
    let (protocol, version) = (newest.protocol, programs.version);
    if protocol > programs.highest_protocol {
        return Err(Fault::NotSpoken {
            protocol,
            programs: version,
        });
    }
    if version < newest.programs {
        return Err(Fault::ProgramsOlderThanTheirEntry {
            protocol,
            programs: version,
        });
    }
    Ok(())
}

fn check(programs: Programs, list: &[Brought]) -> Result<(), Fault> {
    every_protocol_is_listed(programs, list)?;
    each_entry_is_newer(list)?;
    programs_fit_the_last_entry(programs, list)
}

fn listed(entries: &[(u16, [u32; 3])]) -> Vec<Brought> {
    entries
        .iter()
        .map(|(protocol, programs)| Brought {
            protocol: *protocol,
            programs: Version(*programs),
        })
        .collect()
}

fn programs(version: [u32; 3], highest_protocol: u16) -> Programs {
    Programs {
        version: Version(version),
        highest_protocol,
    }
}

fn names(fault: &Fault, protocol: &str, programs: &str) {
    let told = fault.to_string();
    assert!(told.contains(&format!("version {protocol} of the protocol")));
    assert!(told.contains(programs), "{told}");
}

#[test]
fn each_protocol_that_the_programs_speak_came_with_a_newer_version_of_them() {
    let programs = Programs {
        version: Version::of_the_programs(),
        highest_protocol: SPOKEN.highest,
    };
    if let Err(fault) = check(programs, &VERSIONS_THAT_BROUGHT_A_PROTOCOL) {
        panic!("{fault}");
    }
}

#[test]
fn a_protocol_without_an_entry_is_named() {
    let list = listed(&[(2, [0, 2, 0])]);
    let fault = check(programs([0, 2, 0], 3), &list).unwrap_err();
    assert!(matches!(fault, Fault::NotListed { .. }));
    names(&fault, "3", "0.2.0");
}

#[test]
fn an_entry_that_the_programs_do_not_speak_is_named() {
    let list = listed(&[(2, [0, 2, 0]), (3, [0, 3, 0])]);
    let fault = check(programs([0, 3, 0], 2), &list).unwrap_err();
    assert!(matches!(fault, Fault::NotSpoken { .. }));
    names(&fault, "3", "0.3.0");
}

#[test]
fn a_protocol_that_the_list_leaves_out_is_named() {
    for (list, left_out) in [
        (listed(&[(2, [0, 2, 0]), (4, [0, 4, 0])]), "3"),
        (listed(&[(3, [0, 3, 0]), (4, [0, 4, 0])]), "2"),
        (listed(&[]), "2"),
    ] {
        let fault = check(programs([0, 4, 0], 4), &list).unwrap_err();
        assert!(matches!(fault, Fault::NotListed { .. }));
        names(&fault, left_out, "0.4.0");
    }
}

#[test]
fn an_entry_that_names_no_newer_version_than_the_entry_before_is_named() {
    let list = listed(&[(2, [0, 2, 0]), (3, [0, 2, 0])]);
    let fault = check(programs([0, 2, 0], 3), &list).unwrap_err();
    assert!(matches!(fault, Fault::NotNewerThanTheEntryBefore { .. }));
    names(&fault, "3", "0.2.0");
}

#[test]
fn an_entry_before_the_last_that_names_no_newer_version_is_named() {
    for (of_the_entry, named) in [([0, 2, 0], "0.2.0"), ([0, 1, 0], "0.1.0")] {
        let list = listed(&[(2, [0, 2, 0]), (3, of_the_entry), (4, [0, 4, 0])]);
        let fault = check(programs([0, 4, 0], 4), &list).unwrap_err();
        assert!(matches!(fault, Fault::NotNewerThanTheEntryBefore { .. }));
        names(&fault, "3", named);
    }
}

#[test]
fn programs_that_are_older_than_their_entry_are_named() {
    let list = listed(&[(2, [0, 2, 0]), (3, [0, 3, 0])]);
    let fault = check(programs([0, 2, 0], 3), &list).unwrap_err();
    assert!(matches!(fault, Fault::ProgramsOlderThanTheirEntry { .. }));
    names(&fault, "3", "0.2.0");
}

#[test]
fn a_protocol_that_came_with_a_newer_version_passes() {
    let list = listed(&[(2, [0, 2, 0]), (3, [0, 3, 0])]);
    assert_eq!(check(programs([0, 3, 0], 3), &list), Ok(()));
}

#[test]
fn a_newer_version_with_the_same_protocol_passes() {
    let list = listed(&[(2, [0, 2, 0])]);
    assert_eq!(check(programs([0, 2, 1], 2), &list), Ok(()));
}
