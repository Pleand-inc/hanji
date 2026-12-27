use std::path::{Path, PathBuf};

const NAME_OF_THE_APP_PROGRAM: &str = "hanji-app.exe";

pub const REASON_OF_A_MISSING_APP: &str = "앱에 필요한 파일이 없어요.\nhanji를 다시 설치해 주세요";

#[must_use]
pub fn app_beside(own_program: &Path) -> PathBuf {
    own_program.with_file_name(NAME_OF_THE_APP_PROGRAM)
}
