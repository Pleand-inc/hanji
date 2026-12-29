#![cfg(test)]

use std::fs;
#[cfg(unix)]
use std::fs::Permissions;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use hanji_app::configuration::folder::Folder;
use hanji_app::configuration::guide::guide_naming;
use hanji_configuration::request::{Act, Effect, FolderSource, TabRequest};

use crate::disk::App;
use crate::world::{DEFAULT, Home, order, text};

#[cfg(windows)]
const FOLDER: &str = "~/AppData/Roaming/hanji";
#[cfg(not(windows))]
const FOLDER: &str = "~/.config/hanji";
const PROGRAM: &str = "/Applications/Hanji.app/Contents/MacOS/hanji-app";
const EARLIER_PROGRAM: &str = "/Users/person/Old Apps/Hanji.app/Contents/MacOS/hanji-app";
const FILES: [&str; 3] = ["AGENTS.md", "CLAUDE.md", "init.scm"];
pub const GUIDE_WITHOUT_A_LINE_FOR_WSL: &str = "\
# hanji의 설정

이 폴더에는 터미널 앱 hanji의 설정이 있어요. 값, 색, 크기, 단축키는 한 줄에 하나씩 쓰고, 함수, 화면의 부분, 명령은 Scheme과 비슷한 언어로 써요.

- 값, 색, 크기, 단축키는 `hanjirc`에 써 주세요. `set font-size 15`나 `bind cmd+k new-tab`처럼 한 줄에 하나씩 쓰고, 파일이 없으면 만들어 주세요.
- 함수, 화면의 부분, 명령은 `init.scm`이나 `init.scm`이 `(load \"파일.scm\")`으로 읽는 파일에 써 주세요.
- `settings.scm`은 창의 설정 화면이 쓰는 파일이에요. 고치지 말아 주세요. 이 파일에 있는 옵션을 `hanjirc`에서도 정하면 그 줄이 빠지고, 다른 파일에서도 정하면 설정이 적용되지 않아요.
- `hanjirc`에 쓸 수 있는 줄은 `{program} lines`가 기본값과 함께 보여 줘요.
- Scheme 파일에 쓸 수 있는 이름은 `{program} names`가 보여 줘요. `{program} names bind-key`처럼 이름을 붙이면 그 이름의 설명만 보여 줘요.
- 고친 뒤에는 `{program} check`로 시험해 주세요. 잘못된 곳이 있으면 파일과 줄을 알려 줘요.
- 저장한 파일은 바로 적용돼요. `hanjirc`의 잘못된 줄은 빠지고 나머지 줄이 적용돼요. Scheme 파일이 잘못되면 아무것도 적용되지 않고, 앞의 설정이 그대로 남아요.
";
const GUIDE_BEFORE_THE_FILE_OF_LINES: &str = "\
# hanji의 설정

이 폴더에는 터미널 앱 hanji의 설정이 있어요. 창의 모양, 단축키, 명령, 옵션을 Scheme과 비슷한 언어로 정해요.

- 바꿀 내용은 `init.scm`이나 `init.scm`이 `(load \"파일.scm\")`으로 읽는 파일에 써 주세요.
- `settings.scm`은 창의 설정 화면이 쓰는 파일이에요. 고치지 말아 주세요. 이 파일에 있는 옵션을 다른 파일에서도 정하면 설정이 적용되지 않아요.
- 쓸 수 있는 이름은 `{program} names`가 보여 줘요. `{program} names bind-key`처럼 이름을 붙이면 그 이름의 설명만 보여 줘요.
- 고친 뒤에는 `{program} check`로 시험해 주세요. 잘못된 곳이 있으면 파일과 줄을 알려 줘요.
- 저장한 파일은 바로 적용돼요. 잘못된 설정은 적용되지 않고, 앞의 설정이 그대로 남아요.
";
const COMMANDS: &str = "
(define-command 'edit (lambda () (edit-configuration)))
(define-command 'ask (lambda () (open-tab-in-configuration)))";

fn made_ready(home: &Home) {
    let folder = Folder::of_the_user(&home.path);
    folder.make_ready_for(Path::new(PROGRAM)).unwrap();
}

fn names_in_the_folder(home: &Home) -> Vec<String> {
    let entries = fs::read_dir(home.configuration()).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn app_after(home: &Home, command: &str) -> App {
    let default = format!("{DEFAULT} {COMMANDS}");
    let mut app = App::started_with(home, (&default, false));
    app.on_disk.runtime.run(order(command));
    app.settle();
    app
}

#[test]
fn a_missing_folder_gets_an_empty_first_file_and_the_guide() {
    let home = Home::named("ready-first");

    made_ready(&home);

    assert_eq!(names_in_the_folder(&home), FILES);
    assert_eq!(home.text_of("init.scm"), "");
    assert_eq!(home.text_of("CLAUDE.md"), "@AGENTS.md\n");
}

#[test]
fn the_guide_says_how_the_configuration_is_changed() {
    let guide = guide_naming(Path::new(PROGRAM));
    let quote = if cfg!(windows) { '"' } else { '\'' };

    for part in [
        "이 폴더에는 터미널 앱 hanji의 설정이 있어요",
        "값, 색, 크기, 단축키는 `hanjirc`에 써 주세요",
        "함수, 화면의 부분, 명령은 `init.scm`이나 `init.scm`이 `(load \"파일.scm\")`으로 읽는 파일에",
        "`settings.scm`은 창의 설정 화면이 쓰는 파일이에요",
        "저장한 파일은 바로 적용돼요",
        &format!("쓸 수 있는 줄은 `{quote}{PROGRAM}{quote} lines`"),
        &format!("쓸 수 있는 이름은 `{quote}{PROGRAM}{quote} names`"),
        &format!("`{quote}{PROGRAM}{quote} check`"),
    ] {
        assert!(guide.contains(part), "{part}: {guide}");
    }
}

#[cfg(unix)]
#[test]
fn the_guide_on_macos_has_no_line_for_wsl() {
    let quoted = format!("'{PROGRAM}'");
    assert_eq!(
        guide_naming(Path::new(PROGRAM)),
        GUIDE_WITHOUT_A_LINE_FOR_WSL.replace("{program}", &quoted)
    );
}

#[test]
fn files_that_are_there_keep_their_bytes() {
    let home = Home::named("ready-there");
    let held = [
        ("init.scm", "(bind-key \"cmd+r\" 'new-tab)"),
        ("AGENTS.md", "내 안내\n"),
    ];
    for (file, text) in held {
        home.write(file, text);
    }

    made_ready(&home);

    for (file, text) in held {
        assert_eq!(home.text_of(file), text, "{file}");
    }
    assert_eq!(names_in_the_folder(&home), FILES);
}

#[test]
fn a_guide_of_an_earlier_place_names_the_new_one_and_one_that_was_changed_stays() {
    let earlier = guide_naming(Path::new(EARLIER_PROGRAM));
    let with_a_line = format!("{earlier}- 글꼴은 Monaco로 두기\n");
    let with_one_path_changed = earlier.replacen(EARLIER_PROGRAM, "/usr/local/bin/hanji-app", 1);
    for (name, held, wanted) in [
        ("moved", &earlier, &guide_naming(Path::new(PROGRAM))),
        ("moved-with-a-line", &with_a_line, &with_a_line),
        (
            "moved-with-another-path",
            &with_one_path_changed,
            &with_one_path_changed,
        ),
    ] {
        let home = Home::named(name);
        home.write("AGENTS.md", held);

        made_ready(&home);

        assert_eq!(&home.text_of("AGENTS.md"), wanted, "{name}");
    }
}

fn guide_before_the_file_of_lines(program: &str) -> String {
    GUIDE_BEFORE_THE_FILE_OF_LINES.replace("{program}", program)
}

#[test]
fn a_guide_of_the_version_before_the_file_of_lines_is_written_anew_for_any_path() {
    for (name, program) in [
        ("earlier-version", format!("'{PROGRAM}'")),
        ("earlier-version-elsewhere", format!("'{EARLIER_PROGRAM}'")),
    ] {
        let home = Home::named(name);
        home.write("AGENTS.md", &guide_before_the_file_of_lines(&program));

        made_ready(&home);

        let guide = home.text_of("AGENTS.md");
        assert_eq!(guide, guide_naming(Path::new(PROGRAM)), "{name}");
    }
}

#[test]
fn a_guide_of_the_version_before_the_file_of_lines_that_was_changed_stays() {
    let earlier = guide_before_the_file_of_lines("/usr/local/bin/hanji-app");
    for (name, held) in [
        (
            "earlier-with-a-line",
            format!("{earlier}- 글꼴은 Monaco로 두기\n"),
        ),
        (
            "earlier-with-a-word",
            earlier.replace("바로 적용돼요", "곧 적용돼요"),
        ),
    ] {
        assert_ne!(held, earlier);
        let home = Home::named(name);
        home.write("AGENTS.md", &held);

        made_ready(&home);

        assert_eq!(home.text_of("AGENTS.md"), held, "{name}");
    }
}

#[test]
fn the_folder_is_ready_when_the_file_is_to_be_opened() {
    let home = Home::named("ready-for-the-file");

    let app = app_after(&home, "edit");

    let opens = Effect::Do(Act::OpenTheFirstFile);
    assert!(app.effects.contains(&opens), "{:?}", app.effects);
    assert_eq!(names_in_the_folder(&home), FILES);
    assert_eq!(
        app.on_disk.path_of_the_first_file(),
        home.configuration().join("init.scm")
    );
    assert_eq!(app.notices(), 0);
}

#[test]
fn the_folder_is_ready_when_the_tab_is_asked_for() {
    let home = Home::named("ready-for-the-tab");

    let app = app_after(&home, "ask");

    let mut asked = app.effects.iter().filter_map(|effect| {
        if let Effect::Ask {
            request:
                TabRequest::Open {
                    folder,
                    folder_source,
                    ..
                },
            ..
        } = effect
        {
            Some((folder.as_str(), *folder_source))
        } else {
            None
        }
    });
    assert_eq!(asked.next(), Some((FOLDER, FolderSource::TheCall)));
    assert_eq!(names_in_the_folder(&home), FILES);
}

#[test]
fn the_view_names_the_first_file_from_the_home_folder() {
    for (name, held) in [("named-without-it", None), ("named-with-it", Some(""))] {
        let home = Home::named(name);
        if let Some(held) = held {
            home.write("init.scm", held);
        }

        let app = App::started(&home);

        let view = app.on_disk.runtime.view().data();
        let named = view.entry(":first-file").unwrap();
        assert_eq!(*named, text(&format!("{FOLDER}/init.scm")), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_made_opens_nothing() {
    let home = Home::named("ready-not-allowed");
    let above = home.path.join(".config");
    fs::create_dir_all(&above).unwrap();
    fs::set_permissions(&above, Permissions::from_mode(0o555)).unwrap();

    for command in ["edit", "ask"] {
        let app = app_after(&home, command);

        let mut opens = app.effects.iter().filter(|effect| {
            matches!(
                effect,
                Effect::Ask { .. } | Effect::Do(Act::OpenTheFirstFile)
            )
        });
        assert_eq!(opens.next(), None, "{command}");
        assert_eq!(app.notices(), 1, "{command}");
        assert!(!home.configuration().exists());
    }
    fs::set_permissions(&above, Permissions::from_mode(0o755)).unwrap();
}
