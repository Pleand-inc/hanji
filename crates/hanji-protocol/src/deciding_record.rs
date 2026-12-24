use crate::terminal::{Status, StatusRecord};

#[must_use]
pub fn record_that_decides(records: &[StatusRecord]) -> Option<&StatusRecord> {
    let main = main_record(records);
    main.filter(|record| is_blocked(record))
        .or_else(|| {
            records
                .iter()
                .filter(|record| is_blocked(record))
                .max_by_key(|record| record.count_at_the_last_report)
        })
        .or(main)
}

#[must_use]
pub fn main_record(records: &[StatusRecord]) -> Option<&StatusRecord> {
    records.iter().find(|record| record.id.is_none())
}

fn is_blocked(record: &StatusRecord) -> bool {
    record.status == Status::Blocked
}
