use super::failure::Failure;
use super::wanted::Wanted;

const BYTES: usize = 32;

fn drawn_from_the_system() -> Result<String, getrandom::Error> {
    let mut bytes = [0; BYTES];
    getrandom::fill(&mut bytes)?;
    Ok(bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|digit| char::from_digit(u32::from(digit), 16))
        .collect())
}

pub fn draw() -> Result<String, Failure> {
    drawn_from_the_system().map_err(|cause| Failure::NoSecret(cause.into()))
}

pub fn of_an_agent_that_is(wanted: &Wanted) -> Result<Option<String>, Failure> {
    match wanted {
        Wanted::Agent(_) => draw().map(Some),
        Wanted::DrawerShell => Ok(None),
    }
}
