use hanji_trust::bytes::Unreadable;
use hanji_trust::{
    ActNumber, Approval, BYTES_OF_A_NUMBER, BYTES_OF_A_SIGNATURE, Body, Card, Draft, Founding,
    GroupId, GroupKind, MOST_BYTES_OF_A_STATEMENT, Removal, Signature, Statement, StatementId,
    UnknownKind, bytes_of_statements, statements_in,
};

use crate::beginning::{Beginning, card_named};
use crate::fault::{Fault, demand};

const KIND_OF_A_LATER_VERSION: u8 = 99;

fn founding(kind: GroupKind, name: &str, founder: &Card) -> Body {
    Body::Found(Founding {
        kind,
        name: name.to_owned(),
        founder: founder.clone(),
    })
}

fn of_a_later_version(may_go_on_without_it: bool) -> Body {
    Body::Unknown(UnknownKind {
        kind: KIND_OF_A_LATER_VERSION,
        may_go_on_without_it,
        content: b"what a later version means".to_vec(),
    })
}

fn bodies(card: &Card) -> Vec<(&'static str, Body)> {
    vec![
        (
            "found-a-personal-group",
            founding(GroupKind::Personal, "", card),
        ),
        (
            "found-an-organisation",
            founding(GroupKind::Organisation, "플랜드", card),
        ),
        (
            "approve",
            Body::Approve(Approval {
                card: card.clone(),
                administrator: true,
            }),
        ),
        (
            "make-an-administrator",
            Body::MakeAdministrator(card.identity()),
        ),
        ("renew", Body::Renew(vec![card.identity(), card.identity()])),
        (
            "remove",
            Body::Remove(Removal {
                device: card.identity(),
                kept: vec![StatementId::from_bytes([8; 32])],
            }),
        ),
        ("of-a-later-version", of_a_later_version(true)),
        (
            "of-a-later-version-that-is-needed",
            of_a_later_version(false),
        ),
    ]
}

pub fn beginnings() -> Result<Vec<Beginning>, Unreadable> {
    let card = card_named("집 맥북")?;
    let mut statements = Vec::new();
    let mut beginnings = Vec::new();
    for (name, body) in bodies(&card) {
        let draft = Draft {
            group: GroupId::from_bytes([5; 32]),
            signer: card.identity(),
            signed_at: 1_800_000_000,
            number: ActNumber::from_bytes([1; BYTES_OF_A_NUMBER]),
            body,
        };
        let statement = draft.signed_with(&Signature::from_bytes([7; BYTES_OF_A_SIGNATURE]))?;
        beginnings.push(Beginning {
            name,
            bytes: statement.to_bytes(),
        });
        statements.push(statement);
    }
    beginnings.push(Beginning {
        name: "all-of-them",
        bytes: bytes_of_statements(&statements),
    });
    Ok(beginnings)
}

pub fn read_statements(bytes: &[u8]) -> Result<(), Fault> {
    read_one(bytes)?;
    read_as_many_as_there_are(bytes)
}

fn read_one(bytes: &[u8]) -> Result<(), Fault> {
    let Ok(statement) = Statement::read(bytes) else {
        return Ok(());
    };
    demand(
        bytes.len() <= MOST_BYTES_OF_A_STATEMENT,
        "a statement is within its bound",
    )?;
    demand(
        statement.to_bytes() == bytes,
        "a statement that is written again has the bytes that were read",
    )?;
    let signature = bytes
        .last_chunk()
        .ok_or(Fault::Broken("a statement ends with a signature"))?;
    let draft = Draft {
        group: statement.group(),
        signer: statement.signer(),
        signed_at: statement.signed_at(),
        number: statement.number(),
        body: statement.body().clone(),
    };
    let written_from_its_parts = draft
        .signed_with(&Signature::from_bytes(*signature))
        .map_err(Fault::NotWritten)?;
    demand(
        written_from_its_parts.to_bytes() == bytes,
        "the parts of a statement give the bytes that were read",
    )
}

fn read_as_many_as_there_are(bytes: &[u8]) -> Result<(), Fault> {
    let statements = statements_in(bytes);
    let written = bytes_of_statements(&statements);
    demand(
        written.len() <= bytes.len(),
        "statements hold no more bytes than came",
    )?;
    demand(
        statements_in(&written) == statements,
        "statements that are written again are read as they were",
    )
}

#[cfg(test)]
mod tests {
    use super::{beginnings, read_statements};
    use hanji_trust::{MOST_BYTES_OF_A_STATEMENT, Statement, statements_in};

    #[test]
    fn each_beginning_is_read_as_a_statement_and_the_last_as_all_of_them() {
        let beginnings = beginnings().unwrap();
        let (all, each) = beginnings.split_last().unwrap();
        for beginning in each {
            assert!(
                Statement::read(&beginning.bytes).is_ok(),
                "{}",
                beginning.name
            );
        }
        assert_eq!(statements_in(&all.bytes).len(), each.len());
        for beginning in &beginnings {
            if let Err(fault) = read_statements(&beginning.bytes) {
                panic!("{}: {fault}", beginning.name);
            }
        }
    }

    #[test]
    fn a_list_whose_first_length_was_changed_passes() {
        let all = beginnings().unwrap().pop().unwrap().bytes;
        for length in [0, 1, 300, u16::MAX] {
            let changed = [&length.to_be_bytes(), &all[2..]].concat();
            assert!(read_statements(&changed).is_ok(), "{length}");
        }
    }

    #[test]
    fn a_statement_with_one_byte_changed_passes() {
        let mut beginnings = beginnings().unwrap();
        beginnings.pop();
        for beginning in beginnings {
            for place in 0..beginning.bytes.len() {
                for change in [1, 0x80, 0xFF] {
                    let mut statement = beginning.bytes.clone();
                    statement[place] ^= change;
                    if let Err(fault) = read_statements(&statement) {
                        panic!("{} at {place}: {fault}", beginning.name);
                    }
                }
            }
        }
    }

    #[test]
    fn a_statement_past_its_bound_and_bytes_that_are_none_pass() {
        let of_a_later_version = beginnings().unwrap().remove(6).bytes;
        let too_many = MOST_BYTES_OF_A_STATEMENT + 1 - of_a_later_version.len();
        let too_long = [of_a_later_version, vec![7; too_many]].concat();
        assert!(Statement::read(&too_long).is_err());
        assert!(Statement::read(&too_long[..MOST_BYTES_OF_A_STATEMENT]).is_ok());
        for bytes in [b"".as_slice(), b"no statement", &[0xFF; 300], &too_long] {
            assert!(read_statements(bytes).is_ok());
        }
    }
}
