#![cfg(test)]

use std::path::Path;

use hanji_app::configuration::folder::Folder;
use hanji_app::configuration::guide::guide_naming;

use crate::ready_folder::GUIDE_WITHOUT_A_LINE_FOR_WSL;
use crate::world::Home;

const PROGRAM: &str = r"C:\Users\person\hanji\hanji-app.exe";
const LINE_FOR_WSL: &str = "- WSL 안에서는 위의 명령에 있는 프로그램 경로 대신 `'/mnt/c/Users/person/hanji/hanji-app.exe'`를 써 주세요.\n";
const EARLIER_PROGRAM: &str = r"D:\my tools\it's here\hanji-app.exe";
const EARLIER_PROGRAM_IN_WSL: &str = r"'/mnt/d/my tools/it'\''s here/hanji-app.exe'";

fn guide_without_the_line(program: &str) -> String {
    GUIDE_WITHOUT_A_LINE_FOR_WSL.replace("{program}", &format!("\"{program}\""))
}

fn guide_after_it_was_made_ready(name: &str, held: &str) -> String {
    let home = Home::named(name);
    home.write("AGENTS.md", held);
    let folder = Folder::of_the_user(&home.path);
    folder.make_ready_for(Path::new(PROGRAM)).unwrap();
    home.text_of("AGENTS.md")
}

#[test]
fn the_guide_for_a_program_on_a_drive_ends_with_its_path_in_wsl() {
    assert_eq!(
        guide_naming(Path::new(PROGRAM)),
        guide_without_the_line(PROGRAM) + LINE_FOR_WSL
    );
}

#[test]
fn a_space_and_a_quote_in_the_path_are_written_for_the_single_quotes_of_a_posix_shell() {
    let guide = guide_naming(Path::new(EARLIER_PROGRAM));

    let line = guide.lines().last().unwrap();
    assert!(
        line.contains(&format!("`{EARLIER_PROGRAM_IN_WSL}`")),
        "{line}"
    );
}

#[test]
fn the_guide_for_a_program_on_a_share_has_no_line_for_wsl() {
    let program = r"\\server\share\hanji\hanji-app.exe";

    assert_eq!(
        guide_naming(Path::new(program)),
        guide_without_the_line(program)
    );
}

#[test]
fn a_guide_that_nobody_changed_gets_the_line_of_the_program_that_runs() {
    for (name, held) in [
        ("before-the-line", guide_without_the_line(PROGRAM)),
        (
            "before-the-line-elsewhere",
            guide_without_the_line(EARLIER_PROGRAM),
        ),
        (
            "with-the-line-elsewhere",
            guide_naming(Path::new(EARLIER_PROGRAM)),
        ),
    ] {
        let guide = guide_after_it_was_made_ready(name, &held);

        assert_eq!(guide, guide_naming(Path::new(PROGRAM)), "{name}");
    }
}

#[test]
fn a_guide_with_the_line_that_a_person_changed_stays() {
    let earlier = guide_naming(Path::new(EARLIER_PROGRAM));
    for (name, held) in [
        ("line-added", format!("{earlier}- 글꼴은 Consolas로 두기\n")),
        (
            "path-of-windows-changed",
            earlier.replace(EARLIER_PROGRAM, r"D:\hanji-app.exe"),
        ),
        (
            "path-in-wsl-changed",
            earlier.replace(EARLIER_PROGRAM_IN_WSL, "'/mnt/d/hanji-app.exe'"),
        ),
    ] {
        assert_ne!(held, earlier, "{name}");

        assert_eq!(guide_after_it_was_made_ready(name, &held), held, "{name}");
    }
}
