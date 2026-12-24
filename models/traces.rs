#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

const FOLDER_OF_THE_MODELS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../models");
const SEED: &str = "0x5eed";
const STEPS_OF_A_TRACE: &str = "50";
const COUNT_OF_TRACES: &str = "40";
const NOTES_EACH_ACTION: &str = "--mbt";
const ACTION_THAT_QUINT_NOTES: &str = "actionTaken";
const LAST_ACT: &str = "last";

pub struct Model {
    pub file: &'static str,
    pub replay: fn(&[State]) -> Result<(), String>,
}

#[derive(Deserialize)]
#[serde(transparent)]
pub struct State {
    variables: BTreeMap<String, Box<RawValue>>,
}

#[derive(Deserialize)]
struct Trace {
    states: Vec<State>,
}

#[derive(Deserialize)]
struct NameOfAnAct {
    act: String,
}

#[derive(Deserialize)]
struct WrittenNumber {
    #[serde(rename = "#bigint")]
    digits: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize)]
#[serde(try_from = "WrittenNumber")]
pub struct Number(pub i32);

impl TryFrom<WrittenNumber> for Number {
    type Error = std::num::ParseIntError;

    fn try_from(written: WrittenNumber) -> Result<Self, Self::Error> {
        written.digits.parse().map(Self)
    }
}

impl State {
    fn written(&self, name: &str) -> Option<&RawValue> {
        self.variables
            .iter()
            .find(|(qualified, _)| qualified.rsplit("::").next() == Some(name))
            .map(|(_, written)| written.as_ref())
    }

    pub fn read<Variable: DeserializeOwned>(&self, name: &str) -> Variable {
        let written = self
            .written(name)
            .unwrap_or_else(|| panic!("the trace has no variable {name}"));
        serde_json::from_str(written.get())
            .unwrap_or_else(|error| panic!("{name} is {written}, which is not read: {error}"))
    }

    fn act(&self) -> String {
        if self.written(LAST_ACT).is_some() {
            self.read::<NameOfAnAct>(LAST_ACT).act
        } else {
            self.read(ACTION_THAT_QUINT_NOTES)
        }
    }
}

fn trace_in(file: &Path) -> Vec<State> {
    let text = fs::read_to_string(file).unwrap();
    serde_json::from_str::<Trace>(&text).unwrap().states
}

impl Model {
    fn traces_of(&self, module: &str, asked: (&str, &[&str])) -> Vec<Vec<State>> {
        let (command, arguments) = asked;
        let quint = std::env::var("QUINT").unwrap_or_else(|_| "quint".to_owned());
        let folder = std::env::temp_dir().join(format!(
            "hanji-traces-{}-{command}-{module}{}",
            std::process::id(),
            arguments.concat()
        ));
        fs::create_dir_all(&folder).unwrap();
        let output = Command::new(&quint)
            .arg(command)
            .arg(Path::new(FOLDER_OF_THE_MODELS).join(self.file))
            .args(["--main", module, "--backend", "typescript", "--seed", SEED])
            .args(arguments)
            .arg("--out-itf")
            .arg(folder.join("trace_{test}_{seq}.itf.json"))
            .stdin(Stdio::null())
            .output()
            .unwrap_or_else(|error| {
                panic!("{quint} does not run; name quint in QUINT or put it on the PATH: {error}")
            });
        assert!(
            output.status.success(),
            "quint {command} of {module} failed:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let mut files: Vec<PathBuf> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        let traces: Vec<Vec<State>> = files.iter().map(|file| trace_in(file)).collect();
        fs::remove_dir_all(&folder).unwrap();
        assert!(!traces.is_empty(), "{module}");
        traces
    }

    pub fn is_what_the_code_does(&self, taken: (&str, &str), acts: &[&str]) {
        let (module, step) = taken;
        let arguments = [
            ["--step", step],
            ["--invariant", "safe"],
            ["--max-steps", STEPS_OF_A_TRACE],
            ["--max-samples", COUNT_OF_TRACES],
            ["--n-traces", COUNT_OF_TRACES],
        ];
        let arguments = [&[NOTES_EACH_ACTION], arguments.as_flattened()].concat();
        let traces = self.traces_of(module, ("run", &arguments));
        for (index, states) in traces.iter().enumerate() {
            if let Err(difference) = (self.replay)(states) {
                panic!("trace {index} of {module}: {difference}");
            }
        }
        let taken: BTreeSet<String> = traces.iter().flatten().map(State::act).collect();
        for act in acts {
            assert!(
                taken.contains(*act),
                "no trace of {module} has the act {act}"
            );
        }
    }

    pub fn is_not_what_the_code_does_in(&self, modules: &[&str]) {
        for module in modules {
            let traces = self.traces_of(module, ("test", &[]));
            assert!(
                traces.iter().any(|states| (self.replay)(states).is_err()),
                "the code does what the runs of the model {module} do"
            );
        }
    }
}
