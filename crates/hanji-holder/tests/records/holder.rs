#![cfg(test)]

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::records::{
    Disk, Keeping, News, Opening, Program, Records, Shelf, SystemDisk, Tab, Text, Texts,
};

const LONGEST_WAIT_OF_A_TEST: Duration = Duration::from_secs(20);

pub fn tab(number: u64, given_name: &str) -> Tab {
    Tab {
        number,
        given_name: Some(given_name.to_owned()),
        name_of_its_title: None,
        folder: "~/work".to_owned(),
        start_command: vec!["claude".to_owned()],
        resume_command: None,
        session: None,
        texts: Texts::default(),
    }
}

pub fn texts() -> Texts {
    Texts {
        asked: Text {
            told: "로그인 고치기".to_owned(),
            of_a_prompt: "테스트를 돌려 줘".to_owned(),
        },
        place: Text {
            told: "fix-login".to_owned(),
            of_a_prompt: "shop".to_owned(),
        },
        session_of_the_last_request: Some("s1".to_owned()),
    }
}

pub fn records_of(tabs: Vec<Tab>) -> Records {
    Records {
        highest_tab_number: tabs.iter().map(|tab| tab.number).max().unwrap_or(0),
        tabs,
        programs: Vec::new(),
    }
}

pub fn records_with_everything() -> Records {
    Records {
        highest_tab_number: 9,
        tabs: vec![
            Tab {
                name_of_its_title: Some("Fix the login".to_owned()),
                resume_command: Some(vec!["claude".to_owned(), "--resume".to_owned()]),
                session: Some("s1".to_owned()),
                texts: texts(),
                ..tab(7, "로그인")
            },
            tab(4, "결제"),
        ],
        programs: vec![Program {
            process: 4321,
            started: "Tue Dec 22 07:25:11 2026".to_owned(),
            agent_of: Some(7),
        }],
    }
}

pub fn found_in(folder: &Path) -> Opening {
    let mut shelf = Shelf::in_folder(folder, SystemDisk);
    let found = shelf.read_records();
    let trust = shelf.read_trust().unwrap().unwrap_or_default();
    Opening::of_what_was_found(found, trust)
}

pub fn holder_over(disk: impl Disk + Send + 'static, folder: &Path) -> Keeping {
    let mut shelf = Shelf::in_folder(folder, disk);
    let found = shelf.read_records();
    let trust = shelf.read_trust().unwrap().unwrap_or_default();
    let opening = Opening::of_what_was_found(found, trust);
    Keeping::start(shelf, &folder.join("holder.log"), opening).unwrap()
}

pub fn news_until(keeping: &mut Keeping, now: Instant, last: impl Fn(&News) -> bool) -> Vec<News> {
    let begun = Instant::now();
    let mut news = Vec::new();
    while !news.iter().any(&last) {
        assert!(begun.elapsed() < LONGEST_WAIT_OF_A_TEST, "only {news:?}");
        news.extend(keeping.turn(now).unwrap());
        thread::sleep(Duration::from_millis(1));
    }
    news
}
