use std::path::{Path, PathBuf};

const NAME_OF_THE_APP_PROGRAM: &str = "hanji-app.exe";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MissingApp {
    WasNotStartedYet,
    HasNoFile,
    IsOfAnotherBuild,
}

impl MissingApp {
    #[must_use]
    pub fn reason(self) -> Option<&'static str> {
        match self {
            Self::WasNotStartedYet => None,
            Self::HasNoFile => Some("앱에 필요한 파일이 없어요.\nhanji를 다시 설치해 주세요"),
            Self::IsOfAnotherBuild => {
                Some("hanji가 업데이트됐어요.\nhanji를 종료하고 다시 열어 주세요")
            }
        }
    }
}

#[must_use]
pub fn app_beside(own_program: &Path) -> PathBuf {
    own_program.with_file_name(NAME_OF_THE_APP_PROGRAM)
}
