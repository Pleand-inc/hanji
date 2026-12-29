#![cfg(test)]

use hanji_protocol::numbers::TerminalNumber;

use crate::viewer::Viewer;
use crate::world::World;

pub const ASKS_FOR_MARKS: &str = "\\033[?2004h";
pub const IS_IDLE: &str = "\\033]7501;state=idle\\033\\\\";

pub const SAYS_MORE: &str = "says-more";
pub const READS: &str = "reads";
pub const TITLE_ONCE_IT_IS_READY: &str = "ready";
const LAST_WORD: &str = "the end";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Agent {
    pub terminal: TerminalNumber,
    pub session: String,
    pub file: String,
}

pub fn marked(text: &str) -> String {
    format!("\u{1b}[200~{text}\u{1b}[201~")
}

pub fn report_of(status: &str) -> String {
    format!("\\033]7501;{status}\\033\\\\")
}

pub fn lines_that_begin_by_saying(said: &str) -> String {
    format!("stty raw -echo; printf '{said}\\033]2;{TITLE_ONCE_IT_IS_READY}\\007'")
}

impl Agent {
    pub fn that_runs(
        (world, viewer): (&World, &mut Viewer),
        session: &str,
        make_lines: impl FnOnce(&str) -> String,
    ) -> Self {
        let file = format!("read-by-{session}");
        let secret = format!("secret-of-{session}");
        let lines = format!(
            "echo $HANJI_AGENT_SECRET > {}; {}",
            world.path(&secret),
            make_lines(&world.path(&file))
        );
        let terminal = viewer.opens_lines(&lines).agent;
        let agent = Self {
            terminal,
            session: session.to_owned(),
            file,
        };
        agent.until_its_title_is(viewer, TITLE_ONCE_IT_IS_READY);
        world.agent_reports_the_session(&secret, session);
        agent
    }

    pub fn that_says(seen: (&World, &mut Viewer), session: &str, said: &str) -> Self {
        Self::that_runs(seen, session, |file| {
            format!("{}; exec cat > {file}", lines_that_begin_by_saying(said))
        })
    }

    pub fn that_says_more_later(
        seen: (&World, &mut Viewer),
        session: &str,
        (said, more): (&str, &str),
    ) -> Self {
        let [says_more, reads] = [SAYS_MORE, READS].map(|file| seen.0.path(file));
        Self::that_runs(seen, session, |file| {
            format!(
                "{}; until [ -e {says_more} ]; do sleep 0.02; done; printf '{more}'
                 until [ -e {reads} ]; do sleep 0.02; done; exec cat > {file}",
                lines_that_begin_by_saying(said)
            )
        })
    }

    pub fn until_its_title_is(&self, viewer: &mut Viewer, title: &str) {
        viewer.until("a title", |viewer| {
            viewer
                .terminals
                .get(&self.terminal)
                .is_some_and(|told| told.title.as_deref() == Some(title))
        });
    }

    pub fn has_read_only(&self, (world, viewer): (&World, &mut Viewer), expected: &str) {
        viewer.types(self.terminal, LAST_WORD);
        world.wait_for_the_file(&self.file, LAST_WORD);
        assert_eq!(world.file(&self.file), format!("{expected}{LAST_WORD}"));
    }
}
