use hanji_lisp::Content;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceFile {
    pub name: String,
    pub text: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ClaudeCommands {
    pub start: Vec<String>,
    pub resume: Vec<String>,
}

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

impl ClaudeCommands {
    #[must_use]
    pub fn reporting_through(command: &str) -> Self {
        let command = serde_json::to_string(command).unwrap_or_default();
        let report = format!(r#"[{{"hooks":[{{"type":"command","command":{command}}}]}}]"#);
        let settings =
            format!(r#"{{"hooks":{{"SessionStart":{report},"UserPromptSubmit":{report}}}}}"#);
        Self {
            start: owned(&["claude", "--settings", &settings]),
            resume: owned(&["claude", "--resume", "{session}", "--settings", &settings]),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Shipped {
    pub files: Vec<SourceFile>,
    pub claude: ClaudeCommands,
}

#[cfg(windows)]
const FILE_OF_THE_SYSTEM: &str = include_str!("../../../configuration/windows/system.scm");
#[cfg(not(windows))]
const FILE_OF_THE_SYSTEM: &str = include_str!("../../../configuration/system.scm");

const FILES_OF_THE_DEFAULT: [(&str, &str); 19] = [
    ("init.scm", include_str!("../../../configuration/init.scm")),
    (
        "options.scm",
        include_str!("../../../configuration/options.scm"),
    ),
    ("system.scm", FILE_OF_THE_SYSTEM),
    (
        "folders.scm",
        include_str!("../../../configuration/folders.scm"),
    ),
    ("tabs.scm", include_str!("../../../configuration/tabs.scm")),
    (
        "commands.scm",
        include_str!("../../../configuration/commands.scm"),
    ),
    ("keys.scm", include_str!("../../../configuration/keys.scm")),
    (
        "tokens.scm",
        include_str!("../../../configuration/tokens.scm"),
    ),
    (
        "components.scm",
        include_str!("../../../configuration/components.scm"),
    ),
    (
        "setting-values.scm",
        include_str!("../../../configuration/setting-values.scm"),
    ),
    (
        "window.scm",
        include_str!("../../../configuration/window.scm"),
    ),
    (
        "tab-bar.scm",
        include_str!("../../../configuration/tab-bar.scm"),
    ),
    (
        "find-bar.scm",
        include_str!("../../../configuration/find-bar.scm"),
    ),
    (
        "settings-part.scm",
        include_str!("../../../configuration/settings-part.scm"),
    ),
    (
        "first-start.scm",
        include_str!("../../../configuration/first-start.scm"),
    ),
    (
        "command-palette.scm",
        include_str!("../../../configuration/command-palette.scm"),
    ),
    (
        "agent-list.scm",
        include_str!("../../../configuration/agent-list.scm"),
    ),
    (
        "example-values.scm",
        include_str!("../../../configuration/example-values.scm"),
    ),
    (
        "examples.scm",
        include_str!("../../../configuration/examples.scm"),
    ),
];

impl Shipped {
    #[must_use]
    pub fn with_the_default(claude: ClaudeCommands) -> Self {
        let files = FILES_OF_THE_DEFAULT.map(|(name, text)| SourceFile {
            name: name.to_owned(),
            text: text.to_owned(),
        });
        Self {
            files: files.into(),
            claude,
        }
    }

    #[must_use]
    pub fn with_the_text(mut self, name: &str, text: &str) -> Option<Self> {
        let held = self.files.iter_mut().find(|file| file.name == name)?;
        text.clone_into(&mut held.text);
        Some(self)
    }

    #[must_use]
    pub fn content_of(&self, name: &str) -> Content {
        let held = self.files.iter().find(|file| file.name == name);
        held.map_or(Content::Missing, |file| {
            Content::Bytes(file.text.as_bytes().to_vec())
        })
    }
}
