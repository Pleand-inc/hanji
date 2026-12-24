#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process;

use hanji_holder::programs::{Reason, TerminalNumber};

use crate::holder::{
    BASH, Holder, NUMBERED_PROMPTS, PROBE, Plan, command, told_by_ps, write_program,
};

const AGENT: &str = "#!/bin/sh\necho \"agent ran with [$ONLY_THERE]\"\n";
const FISH: &str = "/opt/homebrew/bin/fish";

fn line_that_adds(folder: &Path) -> String {
    format!("export PATH=\"{}:$PATH\"\n", folder.display())
}

fn holder_with_an_agent_in_tools(plan: &Plan) -> Holder {
    let holder = Holder::new(plan);
    write_program(&holder.folder.join("tools/agent"), AGENT);
    holder
}

fn shows_that_the_agent_ran(holder: &mut Holder, terminal: TerminalNumber) {
    holder.until_it_shows(terminal, "agent ran with");
}

#[test]
fn a_terminal_without_a_command_runs_the_login_shell_of_the_user() {
    let mut holder = Holder::new(&Plan::named("login-shell"));
    holder.write_in_the_home(".zprofile", "print read for a login\n");
    holder.write_in_the_home(
        ".zshrc",
        &format!("print read for an interactive shell\n{NUMBERED_PROMPTS}"),
    );
    let terminal = holder.run(hanji_holder::programs::Wanted::DrawerShell);
    holder.until_it_shows(terminal, "prompt 1");
    let text = holder.text(terminal);
    assert!(text.contains("read for a login"));
    assert!(text.contains("read for an interactive shell"));
    let process = holder.programs.process_of(terminal).unwrap();
    assert_eq!(told_by_ps(process, "comm"), "-zsh");
}

#[test]
fn the_shell_is_that_of_the_user_database_and_not_that_of_the_environment() {
    let mut holder = Holder::new(&Plan {
        shell: BASH.into(),
        environment: vec![("SHELL", "/bin/zsh")],
        ..Plan::named("other-shell")
    });
    let terminal = holder.run(hanji_holder::programs::Wanted::DrawerShell);
    holder.send(terminal, b"echo \"it is bash ${BASH_VERSION%%.*}\"\n");
    holder.until_it_shows(terminal, "it is bash 3");
}

#[test]
fn a_program_is_named_by_an_absolute_path_or_by_one_in_the_home() {
    let mut holder = holder_with_an_agent_in_tools(&Plan::named("paths"));
    write_program(&holder.home.join("bin/agent"), AGENT);
    let absolute = holder.folder.join("tools/agent");
    let first = holder.begin(command(&[absolute.to_str().unwrap()]));
    let second = holder.begin(command(&["~/bin/agent"]));
    let third = holder.begin(command(&["bin/agent"]));
    shows_that_the_agent_ran(&mut holder, first);
    shows_that_the_agent_ran(&mut holder, second);
    assert_eq!(holder.until_it_failed(third), Reason::CommandMissing);
}

#[test]
fn a_program_is_found_in_a_folder_that_a_startup_file_for_a_login_adds() {
    let mut holder = holder_with_an_agent_in_tools(&Plan::named("zprofile"));
    holder.write_in_the_home(".zprofile", &line_that_adds(&holder.folder.join("tools")));
    let terminal = holder.begin(command(&["agent"]));
    shows_that_the_agent_ran(&mut holder, terminal);
}

#[test]
fn a_program_has_the_folders_and_the_variables_of_an_interactive_startup_file() {
    let mut holder = holder_with_an_agent_in_tools(&Plan::named("zshrc"));
    holder.write_in_the_home(
        ".zshrc",
        &format!(
            "{}export ONLY_THERE=set\n",
            line_that_adds(&holder.folder.join("tools"))
        ),
    );
    let terminal = holder.begin(command(&["agent"]));
    holder.until_it_shows(terminal, "agent ran with [set]");
}

#[test]
fn a_program_that_is_not_there_or_may_not_be_run_is_missing() {
    let mut holder = holder_with_an_agent_in_tools(&Plan::named("missing"));
    holder.write_in_the_home(".zshrc", &line_that_adds(&holder.folder.join("tools")));
    let agent = holder.folder.join("tools/agent");
    fs::set_permissions(&agent, Permissions::from_mode(0o644)).unwrap();
    for name in ["no-such-agent", "agent", agent.to_str().unwrap()] {
        let terminal = holder.begin(command(&[name]));
        assert_eq!(
            holder.until_it_failed(terminal),
            Reason::CommandMissing,
            "{name}"
        );
    }
}

#[test]
fn a_program_is_found_through_bash() {
    let mut holder = holder_with_an_agent_in_tools(&Plan {
        shell: BASH.into(),
        ..Plan::named("bash")
    });
    holder.write_in_the_home(
        ".bash_profile",
        &line_that_adds(&holder.folder.join("tools")),
    );
    let terminal = holder.begin(command(&["agent"]));
    shows_that_the_agent_ran(&mut holder, terminal);
}

#[test]
#[ignore = "fish is no part of macOS and has to be installed"]
fn a_program_is_found_through_fish() {
    let mut holder = holder_with_an_agent_in_tools(&Plan {
        shell: FISH.into(),
        ..Plan::named("fish")
    });
    holder.write_in_the_home(
        ".config/fish/config.fish",
        &format!(
            "set -gx PATH '{}' $PATH\n",
            holder.folder.join("tools").display()
        ),
    );
    let terminal = holder.begin(command(&["agent"]));
    shows_that_the_agent_ran(&mut holder, terminal);
}

#[test]
fn a_program_gets_its_arguments_unread_and_has_no_shell_above_it() {
    let mut holder = Holder::new(&Plan::named("arguments"));
    let terminal = holder.begin(command(&[PROBE, "arguments", "$(date); it's"]));
    holder.until_it_shows(terminal, "argument [$(date); it's]");
    holder.until_it_runs(terminal);
    let process = holder
        .happened
        .iter()
        .find_map(|one| match one {
            hanji_holder::programs::Happened::Runs { process, .. } => Some(*process),
            hanji_holder::programs::Happened::NotStarted { .. }
            | hanji_holder::programs::Happened::Printed { .. }
            | hanji_holder::programs::Happened::Ended { .. } => None,
        })
        .unwrap();
    let line = format!("process {process} of {}", process::id());
    assert!(holder.text(terminal).contains(&line));
    assert_eq!(holder.text(terminal).matches("argument [").count(), 1);
}
