const FAMILIES_WITHOUT_A_DESCRIBED_ONE: [&str; 2] = ["Cascadia Mono", "Consolas"];

#[must_use]
pub fn are_of_one_width(widths: &[Option<u32>]) -> bool {
    widths
        .iter()
        .all(|width| width.is_some() && Some(width) == widths.first())
}

#[must_use]
pub fn families_in_use(described: &[String], is_installed: impl Fn(&str) -> bool) -> Vec<String> {
    let installed: Vec<String> = described
        .iter()
        .filter(|family| is_installed(family))
        .cloned()
        .collect();
    if !installed.is_empty() {
        return installed;
    }
    FAMILIES_WITHOUT_A_DESCRIBED_ONE
        .into_iter()
        .find(|family| is_installed(family))
        .map(str::to_owned)
        .into_iter()
        .collect()
}
