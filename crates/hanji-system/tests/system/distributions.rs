use hanji_system::distributions::{as_a_distribution_names, as_this_distribution_names};

#[test]
fn a_path_on_a_drive_is_named_as_a_distribution_mounts_the_drive() {
    for (path, named) in [
        (r"C:\work\a b.txt", "/mnt/c/work/a b.txt"),
        (r"C:\work\it's.txt", "/mnt/c/work/it's.txt"),
        (r"C:\work\한글.txt", "/mnt/c/work/한글.txt"),
        (r"c:\Work", "/mnt/c/Work"),
        (r"D:\work", "/mnt/d/work"),
        ("C:/work/b.txt", "/mnt/c/work/b.txt"),
        (r"D:\", "/mnt/d"),
        (r"\\?\C:\work", "/mnt/c/work"),
    ] {
        assert_eq!(as_a_distribution_names(path).as_deref(), Some(named));
        let told = as_this_distribution_names("dev", path);
        assert_eq!(told.as_deref(), Some(named));
    }
}

#[test]
fn a_path_on_no_drive_and_one_without_its_whole_way_have_no_name_in_a_distribution() {
    for path in [
        r"\\server\share\work",
        r"\work",
        "C:work",
        "C:",
        "work",
        r"CD:\work",
        r"1:\work",
        r"가:\work",
        "/Users/person/b.md",
    ] {
        assert_eq!(as_a_distribution_names(path), None, "{path}");
        assert_eq!(as_this_distribution_names("dev", path), None, "{path}");
    }
}

#[test]
fn a_path_of_the_share_of_a_distribution_is_named_from_the_top_of_that_distribution() {
    for (path, named) in [
        (
            r"\\wsl.localhost\dev\home\person\a.png",
            "/home/person/a.png",
        ),
        (r"\\wsl$\dev\etc\hosts", "/etc/hosts"),
        (
            r"\\WSL.LOCALHOST\Dev\home\person\B.png",
            "/home/person/B.png",
        ),
        (r"\\WSL$\DEV\etc\fstab", "/etc/fstab"),
        (r"\\wsl.localhost\dev\", "/"),
        (r"\\wsl$\dev", "/"),
    ] {
        let told = as_this_distribution_names("dev", path);
        assert_eq!(told.as_deref(), Some(named), "{path}");
    }
}

#[test]
fn the_letter_case_of_a_name_outside_ascii_makes_no_difference() {
    let told = as_this_distribution_names("Été", r"\\wsl.localhost\éTÉ\home");
    assert_eq!(told.as_deref(), Some("/home"));
}

#[test]
fn a_path_of_another_share_has_no_name_in_this_distribution() {
    for path in [
        r"\\server\dev\it's.txt",
        r"\\wsl.localhost\play\etc\hosts",
        r"\\wsl$\play\etc\hosts",
        r"\\wsl.localhost\dev2\etc\hosts",
        r"\\wsl.localhost",
        r"\wsl.localhost\dev\etc\hosts",
    ] {
        assert_eq!(as_this_distribution_names("dev", path), None, "{path}");
    }
}
