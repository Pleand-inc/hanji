#![cfg(test)]

use std::collections::BTreeMap;
use std::process;

use hanji_holder::programs::{Answer, TerminalNumber, Wanted};

use crate::holder::{BASH, Holder, NUMBERED_PROMPTS, PROBE, Plan, command, lines_of};

const OF_THE_HOLDER_ALONE: [&str; 3] = ["XPC_SERVICE_NAME", "XPC_FLAGS", "OSC7577_TOKEN"];
const LANGUAGES: [&str; 3] = ["LANG", "LC_ALL", "LC_CTYPE"];
const PRINT_AND_END: &str = "/usr/bin/env; echo printed $((1 + 1)) times";

fn variables_shown(holder: &mut Holder, terminal: TerminalNumber) -> BTreeMap<String, String> {
    holder.until_it_shows(terminal, "printed 2 times");
    holder
        .text(terminal)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

fn variables_of_an_agent(holder: &mut Holder) -> BTreeMap<String, String> {
    let terminal = holder.begin(lines_of(PRINT_AND_END));
    variables_shown(holder, terminal)
}

fn has_what_the_holder_makes(variables: &BTreeMap<String, String>, holder: &Holder) {
    let home = holder.home.to_str().unwrap();
    for (name, value) in [
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("TERM_PROGRAM", "hanji"),
        ("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION")),
        ("HOME", home),
        ("USER", "ada"),
        ("LOGNAME", "ada"),
        ("SHELL", BASH),
        ("PWD", "/usr/share"),
        ("LC_CTYPE", "UTF-8"),
    ] {
        assert_eq!(
            variables.get(name).map(String::as_str),
            Some(value),
            "{name}"
        );
    }
    for name in OF_THE_HOLDER_ALONE {
        assert!(!variables.contains_key(name), "{name}");
    }
    assert!(!variables.keys().any(|name| name.starts_with("HANJI_START")));
}

fn plan_with_what_the_system_gave(name: &'static str) -> Plan {
    Plan {
        shell: BASH.into(),
        environment: vec![
            ("XPC_SERVICE_NAME", "holder"),
            ("XPC_FLAGS", "0x0"),
            ("OSC7577_TOKEN", "token"),
            ("HANJI_AGENT_SECRET", "of another holder"),
            ("HANJI_HOLDER", "/of/another/holder"),
            ("HOME", "/nowhere"),
            ("USER", "grace"),
            ("LOGNAME", "grace"),
            ("SHELL", "/bin/ksh"),
        ],
        ..Plan::named(name)
    }
}

#[test]
fn an_agent_has_the_variables_of_the_holder_its_secret_and_the_path_of_the_holder() {
    let mut holder = Holder::new(&plan_with_what_the_system_gave("agent-variables"));
    let request = holder.request(lines_of(PRINT_AND_END), "/usr/share");
    let terminal = request.terminal;
    let Answer::Begun(begun) = holder.start(request) else {
        panic!("another start goes on");
    };
    let variables = variables_shown(&mut holder, terminal);
    has_what_the_holder_makes(&variables, &holder);
    assert_eq!(
        variables.get("HANJI_AGENT_SECRET"),
        begun.agent_secret.as_ref()
    );
    assert!(begun.agent_secret.is_some());
    let path_of_the_holder = variables.get("HANJI_HOLDER");
    assert_eq!(path_of_the_holder.map(String::as_str), Some(PROBE));
}

#[test]
fn a_drawer_has_the_variables_of_the_holder_and_neither_a_secret_nor_its_path() {
    let mut holder = Holder::new(&plan_with_what_the_system_gave("drawer-variables"));
    let terminal = holder.run(Wanted::DrawerShell);
    holder.send(terminal, format!("{PRINT_AND_END}\n").as_bytes());
    let variables = variables_shown(&mut holder, terminal);
    has_what_the_holder_makes(&variables, &holder);
    assert!(!variables.contains_key("HANJI_AGENT_SECRET"));
    assert!(!variables.contains_key("HANJI_HOLDER"));
}

#[test]
fn an_agent_that_is_started_again_has_another_secret() {
    let mut holder = Holder::new(&Plan::named("new-secret"));
    let request = holder.request(lines_of(PRINT_AND_END), "/usr/share");
    let terminal = request.terminal;
    let secrets = [request.clone(), request].map(|request| {
        assert!(matches!(holder.start(request), Answer::Begun(_)));
        let variables = variables_shown(&mut holder, terminal);
        holder.until("the end of the agent", |holder| {
            holder.programs.process_of(terminal).is_none()
        });
        variables["HANJI_AGENT_SECRET"].clone()
    });
    assert_ne!(secrets[0], secrets[1]);
}

#[test]
fn a_language_that_the_system_gave_is_kept_alone() {
    for given in LANGUAGES {
        let mut holder = Holder::new(&Plan {
            shell: BASH.into(),
            environment: vec![(given, "ko_KR.UTF-8")],
            ..Plan::named(given)
        });
        let variables = variables_of_an_agent(&mut holder);
        for name in LANGUAGES {
            let expected = (name == given).then_some("ko_KR.UTF-8");
            assert_eq!(variables.get(name).map(String::as_str), expected, "{name}");
        }
    }
}

#[test]
fn korean_is_typed_and_printed_at_a_new_shell() {
    let mut holder = Holder::new(&Plan::named("korean-shell"));
    holder.write_in_the_home(".zshrc", NUMBERED_PROMPTS);
    let terminal = holder.run(Wanted::DrawerShell);
    holder.until_it_shows(terminal, "prompt 1");
    holder.send(terminal, "echo 한글\n".as_bytes());
    holder.until_it_shows(terminal, "prompt 2");
    let text = holder.text(terminal);
    assert!(text.contains("echo 한글"));
    assert!(text.contains("\n한글\r\n"));
}

#[test]
fn a_program_learns_the_name_of_the_login() {
    let mut holder = Holder::new(&Plan::named("logname"));
    let told = process::Command::new("/usr/bin/id")
        .arg("-un")
        .output()
        .unwrap();
    let name = String::from_utf8(told.stdout).unwrap();
    let terminal = holder.begin(command(&["/usr/bin/logname"]));
    holder.until_it_ended(terminal);
    assert_eq!(holder.text(terminal).trim(), name.trim());
}
