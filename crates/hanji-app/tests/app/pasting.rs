#![cfg(test)]

use hanji_app::pasting::{
    paths_for_the_distribution, paths_for_windows, paths_in_quotes_of_a_posix_shell,
};

fn files(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn a_path_of_windows_that_no_shell_reads_a_sign_in_is_written_as_it_is() {
    for path in [
        r"C:\work\b.txt",
        "C:/work/b.txt",
        r"\\localhost\share\a-file_2.txt",
        r"C:\work\한글.txt",
        r"C:\work\été.txt",
    ] {
        assert_eq!(paths_for_windows(&files(&[path])), path);
    }
}

#[test]
fn a_path_of_windows_with_another_sign_stands_between_double_quotes() {
    for sign in " &^()[]{}%!$`~+=,;#@'".chars() {
        let path = format!(r"C:\work\a{sign}b.txt");
        let quoted = format!("\"{path}\"");
        assert_eq!(paths_for_windows(&[path]), quoted);
    }
}

#[test]
fn files_on_windows_stand_one_after_another_with_a_space_between_them() {
    assert_eq!(
        paths_for_windows(&files(&[r"C:\work\a file.txt", r"C:\work\b.txt"])),
        r#""C:\work\a file.txt" C:\work\b.txt"#
    );
}

#[test]
fn a_path_that_a_distribution_does_not_reach_stands_in_its_quotes_as_windows_writes_it() {
    let paths = [
        r"\\server\share\it's.txt",
        r"\\wsl$\play\etc\hosts",
        r"\\wsl$\dev\etc\hosts",
        r"C:\work\b.txt",
    ];
    assert_eq!(
        paths_for_the_distribution("dev", &files(&paths)),
        r"'\\server\share\it'\''s.txt' '\\wsl$\play\etc\hosts' '/etc/hosts' '/mnt/c/work/b.txt'"
    );
}

#[test]
fn each_path_for_a_posix_shell_is_one_word_in_single_quotes() {
    assert_eq!(
        paths_in_quotes_of_a_posix_shell(&files(&["/Users/person/b.md", "/Users/person/it's.md"])),
        r"'/Users/person/b.md' '/Users/person/it'\''s.md'"
    );
}
