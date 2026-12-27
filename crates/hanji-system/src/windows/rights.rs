use std::ffi::OsString;
use std::io;
use std::path::Path;

use windows_permissions::constants::{SeObjectType, SecurityInformation};
use windows_permissions::wrappers::{
    ConvertSidToStringSid, GetNamedSecurityInfo, SetNamedSecurityInfo,
};
use windows_permissions::{LocalBox, SecurityDescriptor};

use super::user::User;

const NUMBERS_OF_THE_SYSTEM_AND_OF_ADMINISTRATORS: [&str; 2] = ["S-1-5-18", "S-1-5-32-544"];

pub fn of_a_pipe(user: User) -> String {
    let user = user.into_number();
    format!("D:P(A;;GA;;;SY)(A;;GA;;;{user})")
}

fn of_a_folder(user: &User) -> String {
    format!("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;{user})")
}

fn of_a_file(user: &User) -> String {
    format!("D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;FA;;;{user})")
}

fn set(path: &Path, rights: &str) -> io::Result<()> {
    let wanted: LocalBox<SecurityDescriptor> = rights.parse()?;
    SetNamedSecurityInfo(
        path,
        SeObjectType::SE_FILE_OBJECT,
        SecurityInformation::Dacl | SecurityInformation::ProtectedDacl,
        None,
        None,
        wanted.dacl(),
        None,
    )
}

pub fn give_the_folder_to(user: &User, folder: &Path) -> io::Result<()> {
    set(folder, &of_a_folder(user))
}

pub fn give_the_file_to(user: &User, file: &Path) -> io::Result<()> {
    set(file, &of_a_file(user))
}

fn owner_of(path: &Path) -> io::Result<Option<OsString>> {
    GetNamedSecurityInfo(
        path,
        SeObjectType::SE_FILE_OBJECT,
        SecurityInformation::Owner,
    )?
    .owner()
    .map(ConvertSidToStringSid)
    .transpose()
}

pub fn is_of_the_user_or_the_system(user: &User, path: &Path) -> io::Result<bool> {
    Ok(owner_of(path)?.is_some_and(|owner| {
        user.is_numbered(&owner)
            || NUMBERS_OF_THE_SYSTEM_AND_OF_ADMINISTRATORS
                .iter()
                .any(|number| owner == *number)
    }))
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn a_file_of_this_user_is_told_from_one_that_windows_owns() {
        let user = User::of_this_program();
        let own = env::current_exe().unwrap();
        let of_windows = Path::new(r"C:\Windows\System32\cmd.exe");
        assert!(is_of_the_user_or_the_system(&user, &own).unwrap());
        assert!(!is_of_the_user_or_the_system(&user, of_windows).unwrap());
    }
}
