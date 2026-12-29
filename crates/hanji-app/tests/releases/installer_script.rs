#![cfg(test)]

const SCRIPT: &str = include_str!("../../../hanji-window/installer/hanji.iss");
const MAKES_THE_INSTALLER: &str =
    include_str!("../../../hanji-window/installer/make-the-installer.ts");

const TEXT_OF_ANOTHER_WINDOWS: &str =
    "hanji를 설치하지 못했어요. x64 기반 프로세서를 쓰는 Windows 11에서 설치해 주세요";
const FIRST_LETTER_OF_KOREAN: char = '가';
const LAST_LETTER_OF_KOREAN: char = '힣';

fn lines_of(section: &str) -> Vec<&'static str> {
    let start = format!("[{section}]");
    let mut lines = SCRIPT.lines().skip_while(move |line| *line != start);
    lines.next();
    lines
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty())
        .collect()
}

fn values_of(directive: &str) -> Vec<&'static str> {
    let start = format!("{directive}=");
    let setup = lines_of("Setup").into_iter();
    setup.filter_map(|line| line.strip_prefix(&start)).collect()
}

fn messages() -> Vec<(&'static str, &'static str)> {
    let mut lines = lines_of("Messages");
    lines.extend(lines_of("CustomMessages"));
    let messages = lines.into_iter();
    messages.map(|line| line.split_once('=').unwrap()).collect()
}

#[test]
fn it_asks_for_the_lowest_rights_and_for_no_folder() {
    assert_eq!(values_of("PrivilegesRequired"), ["lowest"]);
    assert_eq!(
        values_of("PrivilegesRequiredOverridesAllowed"),
        Vec::<&str>::new()
    );
    assert_eq!(values_of("DisableDirPage"), ["yes"]);
    assert_eq!(
        values_of("DefaultDirName"),
        [r"{localappdata}\Programs\{#Name}"]
    );
}

#[test]
fn it_starts_and_offers_no_program() {
    for word in [
        "[Run]",
        "postinstall",
        "Exec(",
        "ExecAsOriginalUser(",
        "CreateProcess",
    ] {
        assert!(!SCRIPT.contains(word), "{word}");
    }
}

#[test]
fn it_asks_nobody_to_close_a_program() {
    assert_eq!(values_of("CloseApplications"), ["no"]);
    for word in [
        "AppMutex",
        "SetupMutex",
        "CheckForMutexes",
        "RestartApplications",
    ] {
        assert!(!SCRIPT.contains(word), "{word}");
    }
    for (name, text) in messages() {
        assert!(!text.contains("닫") && !text.contains("종료"), "{name}");
    }
}

#[test]
fn it_allows_windows_11_for_x86_64_alone_and_says_so_with_one_text_on_any_other() {
    assert_eq!(values_of("ArchitecturesAllowed"), ["x64os"]);
    assert_eq!(values_of("MinVersion"), ["10.0.22000"]);
    let texts: Vec<&str> = messages()
        .into_iter()
        .filter(|(name, _)| *name == "WindowsVersionNotSupported")
        .map(|(_, text)| text)
        .collect();
    assert_eq!(texts, [TEXT_OF_ANOTHER_WINDOWS]);
    for replaced in ["OnlyOnTheseArchitectures", "WinVersionTooLowError"] {
        assert!(!SCRIPT.contains(replaced), "{replaced}");
    }
}

#[test]
fn its_one_language_and_each_of_its_messages_are_korean() {
    assert_eq!(
        lines_of("Languages"),
        [r#"Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl""#]
    );
    let messages = messages();
    assert_eq!(messages.len(), 3);
    for (name, text) in messages {
        let mut letters = text.chars();
        assert!(
            letters
                .any(|letter| (FIRST_LETTER_OF_KOREAN..=LAST_LETTER_OF_KOREAN).contains(&letter)),
            "{name}"
        );
    }
}

#[test]
fn the_compiler_comes_from_one_address_and_is_compared_with_one_hash_before_it_starts() {
    assert_eq!(MAKES_THE_INSTALLER.matches("https://").count(), 1);
    assert!(MAKES_THE_INSTALLER.contains(
        "`https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-${RELEASE}-x64.exe`"
    ));
    assert_eq!(MAKES_THE_INSTALLER.matches("const SHA_256 =").count(), 1);
    assert!(MAKES_THE_INSTALLER.contains(
        "  const fetched = await fetchTheCompiler();
  refuseAnotherFile(fetched);
  const file = join(work, \"inno-setup.exe\");
  writeFileSync(file, fetched);
"
    ));
    assert!(MAKES_THE_INSTALLER.contains("return join(folder, \"ISCC.exe\");"));
    assert!(
        MAKES_THE_INSTALLER
            .contains("const compiler = await unpackTheCompilerInto(work);\n  run(compiler, [")
    );
    let lower = MAKES_THE_INSTALLER.to_lowercase();
    assert_eq!(lower.matches("iscc").count(), 1);
    for place in ["program files", "programfiles", "choco"] {
        assert!(!lower.contains(place), "{place}");
    }
}
