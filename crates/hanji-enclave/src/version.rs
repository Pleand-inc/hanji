const COMMIT_OF_A_BUILD_WITHOUT_ONE: &str = "unbuilt";

#[must_use]
pub fn line_of_the_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let commit = option_env!("HANJI_COMMIT").unwrap_or(COMMIT_OF_A_BUILD_WITHOUT_ONE);
    format!("hanji-enclave {version} {commit}")
}
