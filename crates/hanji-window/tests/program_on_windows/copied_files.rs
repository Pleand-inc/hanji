#![cfg(test)]

const HEADER_OF_PATHS_IN_UTF_16: [u8; 20] =
    [20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0];

pub fn files_as_the_explorer_copies_them(paths: &[&str]) -> Vec<u8> {
    let mut units = Vec::new();
    for path in paths {
        units.extend(path.encode_utf16());
        units.push(0);
    }
    units.push(0);
    let mut bytes = HEADER_OF_PATHS_IN_UTF_16.to_vec();
    bytes.extend(units.into_iter().flat_map(u16::to_le_bytes));
    bytes
}
