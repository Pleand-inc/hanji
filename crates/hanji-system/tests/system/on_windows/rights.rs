#![cfg(test)]

use std::collections::BTreeSet;
use std::fs::File;
use std::path::Path;

use hanji_system::User;
use windows_permissions::constants::{AccessRights, SeObjectType, SecurityInformation};
use windows_permissions::wrappers::{
    ConvertSidToStringSid, GetNamedSecurityInfo, GetSecurityInfo, SetNamedSecurityInfo,
};
use windows_permissions::{LocalBox, SecurityDescriptor};

const THE_SYSTEM: &str = "S-1-5-18";
const ADMINISTRATORS: &str = "S-1-5-32-544";

type WhoMayDoAll = BTreeSet<(String, bool)>;

fn all_for(numbers: &[&str]) -> WhoMayDoAll {
    numbers
        .iter()
        .map(|number| ((*number).to_owned(), true))
        .collect()
}

pub fn the_user_and_the_system() -> WhoMayDoAll {
    all_for(&[&User::of_this_program().to_string(), THE_SYSTEM])
}

pub fn the_user_the_system_and_administrators() -> WhoMayDoAll {
    all_for(&[
        &User::of_this_program().to_string(),
        THE_SYSTEM,
        ADMINISTRATORS,
    ])
}

fn named_in(descriptor: &SecurityDescriptor) -> WhoMayDoAll {
    let rights = descriptor.dacl().unwrap();
    (0..rights.len())
        .map(|place| {
            let entry = rights.get_ace(place).unwrap();
            let number = ConvertSidToStringSid(entry.sid().unwrap()).unwrap();
            (
                number.into_string().unwrap(),
                entry.mask().contains(AccessRights::FileAllAccess),
            )
        })
        .collect()
}

pub fn who_may_use(path: &Path) -> WhoMayDoAll {
    let descriptor = GetNamedSecurityInfo(
        path,
        SeObjectType::SE_FILE_OBJECT,
        SecurityInformation::Dacl,
    );
    named_in(&descriptor.unwrap())
}

pub fn who_may_use_the_pipe(pipe: &File) -> WhoMayDoAll {
    let descriptor = GetSecurityInfo(
        pipe,
        SeObjectType::SE_KERNEL_OBJECT,
        SecurityInformation::Dacl,
    );
    named_in(&descriptor.unwrap())
}

pub fn open_to_everyone(path: &Path) {
    let rights: LocalBox<SecurityDescriptor> = "D:P(A;;FA;;;WD)".parse().unwrap();
    SetNamedSecurityInfo(
        path,
        SeObjectType::SE_FILE_OBJECT,
        SecurityInformation::Dacl | SecurityInformation::ProtectedDacl,
        None,
        None,
        rights.dacl(),
        None,
    )
    .unwrap();
}
