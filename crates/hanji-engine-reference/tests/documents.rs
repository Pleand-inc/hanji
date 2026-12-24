#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

const FOLDERS_WITHOUT_DOCUMENTS_OF_THE_PRODUCT: [&str; 6] = [
    "code-checks",
    "node_modules",
    "spec-units",
    "specs",
    "target",
    "units",
];
const WORDS_OF_A_RESULT: [&str; 11] = [
    "faster",
    "fastest",
    "slower",
    "slowest",
    "as fast",
    "times the speed",
    "throughput",
    "kb/s",
    "mb/s",
    "mib/s",
    "gb/s",
];

fn is_read(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            !name.starts_with('.') && !FOLDERS_WITHOUT_DOCUMENTS_OF_THE_PRODUCT.contains(&name)
        })
}

fn documents_in(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| is_read(path))
        .flat_map(|path| {
            if path.is_dir() {
                documents_in(&path)
            } else if path.extension().is_some_and(|extension| extension == "md") {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn tells_a_result(line: &str) -> bool {
    let line = line.to_lowercase();
    WORDS_OF_A_RESULT.iter().any(|word| line.contains(word))
}

#[test]
fn a_line_that_tells_a_speed_is_found() {
    assert!(tells_a_result("The engine takes 800 MB/s of plain text."));
    assert!(tells_a_result("hanji is Faster than the others."));
    assert!(!tells_a_result("The command that measures the speed."));
}

#[test]
fn no_document_of_the_repository_tells_a_result_on_the_speed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let documents = documents_in(root);
    for known in ["README.md", "crates/hanji-engine-reference/README.md"] {
        assert!(documents.contains(&root.join(known)), "{known}");
    }
    for document in documents {
        let text = fs::read_to_string(&document).unwrap();
        for line in text.lines() {
            assert!(!tells_a_result(line), "{}: {line}", document.display());
        }
    }
}
