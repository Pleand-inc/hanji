const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";

#[must_use]
pub fn line_of_the_version_of(program: &str) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let commit = option_env!("HANJI_COMMIT").unwrap_or(COMMIT_OF_A_BUILD_WITHOUT_ONE);
    format!("{program} {version} {commit}")
}

#[must_use]
pub fn is_the_app_of_this_build(printed: &[u8]) -> bool {
    printed.trim_ascii_end() == line_of_the_version_of("hanji-app").as_bytes()
}
