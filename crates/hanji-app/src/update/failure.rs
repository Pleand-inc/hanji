use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::update::version::Version;

#[derive(Debug)]
pub enum Failure {
    NotInstalled,
    AnotherGoesOn,
    NoSuchVersion(Version),
    Lacks(PathBuf, String),
    NotDownloaded(String),
    NotTheFileOfTheRelease,
    AnotherSignature(String),
    ForANewerMac(Version, String),
    NotAllowed(io::Error),
    NotExchanged(String),
    Stays(PathBuf),
    NotPrinted(io::Error),
}

impl Failure {
    #[must_use]
    pub fn cause(&self) -> Option<String> {
        match self {
            Self::NotDownloaded(said) | Self::AnotherSignature(said) | Self::NotExchanged(said) => {
                let said = said.trim();
                (!said.is_empty()).then(|| said.to_owned())
            }
            Self::NotAllowed(cause) => Some(cause.to_string()),
            Self::NotInstalled
            | Self::AnotherGoesOn
            | Self::NoSuchVersion(_)
            | Self::Lacks(..)
            | Self::NotTheFileOfTheRelease
            | Self::ForANewerMac(..)
            | Self::Stays(_)
            | Self::NotPrinted(_) => None,
        }
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NotExchanged(cause.to_string())
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInstalled => formatter
                .write_str("이 hanji는 설치 파일로 설치한 것이 아니라서 바꾸지 않았어요"),
            Self::AnotherGoesOn => formatter
                .write_str("다른 업데이트가 진행 중이에요. 끝난 뒤 다시 실행해 주세요"),
            Self::NoSuchVersion(version) => write!(formatter, "{version} 버전은 없어요"),
            Self::Lacks(folder, name) => {
                write!(formatter, "{}에 {name} 파일이 없어요", folder.display())
            }
            Self::NotDownloaded(_) => formatter.write_str(
                "새 버전을 받지 못했어요. 인터넷 연결을 확인한 뒤 다시 실행해 주세요",
            ),
            Self::NotTheFileOfTheRelease => formatter
                .write_str("받은 파일이 릴리스에 적힌 파일과 달라서 설치하지 않았어요"),
            Self::AnotherSignature(_) => formatter.write_str(
                "받은 앱의 서명이 지금 쓰는 앱과 달라서 바꾸지 않았어요. README의 방법으로 설치해 주세요",
            ),
            Self::ForANewerMac(version, oldest) => {
                write!(formatter, "{version} 버전은 macOS {oldest}부터 쓸 수 있어요")
            }
            Self::NotAllowed(_) => formatter.write_str(
                "macOS가 hanji를 바꾸지 못하게 했어요. 관리자로 실행했는지, 시스템 설정의 개인정보 보호 및 보안 > 앱 관리에서 이 터미널을 허용했는지 확인해 주세요",
            ),
            Self::NotExchanged(_) => formatter.write_str(
                "hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요",
            ),
            Self::Stays(place) => write!(
                formatter,
                "이전 버전을 지우지 못했어요. 이 폴더를 지워 주세요: {}",
                place.display()
            ),
            Self::NotPrinted(cause) => write!(formatter, "the output was not written: {cause}"),
        }
    }
}
