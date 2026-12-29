#![cfg(test)]

use hanji_catalog::lists::ListName;

use crate::json::Json;
use crate::world::{
    COMMITTED, assert_told, faults_after, faults_in_the_file, faults_with, faults_with_the_default,
    shipped,
};

const KEYS: [&str; 8] = [
    "services",
    "screens",
    "scenarios",
    "patterns",
    "components",
    "sharedRules",
    "tokens",
    "joiningRules",
];

const KEYS_OF_A_PIECE: [&str; 15] = [
    "number",
    "name",
    "koreanName",
    "standing",
    "function",
    "examples",
    "summary",
    "structure",
    "use",
    "content",
    "states",
    "behavior",
    "accessibility",
    "userMustKeep",
    "checks",
];

type Object = (&'static str, &'static str, &'static [&'static str]);

const OBJECTS: [Object; 19] = [
    (
        "services/G-1",
        "",
        &[
            "number",
            "name",
            "koreanName",
            "standing",
            "who",
            "what",
            "screens",
        ],
    ),
    (
        "screens/V-1",
        "",
        &[
            "number",
            "name",
            "koreanName",
            "standing",
            "where",
            "patterns",
        ],
    ),
    (
        "scenarios/S-1",
        "",
        &[
            "number",
            "name",
            "koreanName",
            "standing",
            "wants",
            "steps",
            "patterns",
        ],
    ),
    ("scenarios/S-1/steps/0", "steps[0].", &["target", "input"]),
    ("patterns/P-1", "", &KEYS_OF_A_PIECE),
    (
        "patterns/P-1/structure",
        "structure.",
        &["sentences", "tokens", "slots"],
    ),
    (
        "patterns/P-1/structure/slots/drawer",
        "structure.slots[2].",
        &["name", "holds", "allows"],
    ),
    ("patterns/P-1/behavior", "behavior.", &["sentences"]),
    ("patterns/P-1/checks", "checks.", &["alone", "joined"]),
    ("components/C-3", "", &KEYS_OF_A_PIECE),
    (
        "components/C-3/structure",
        "structure.",
        &["sentences", "tokens", "slots"],
    ),
    (
        "components/C-4/structure/slots/foot",
        "structure.slots[1].",
        &["name", "holds", "allows"],
    ),
    (
        "components/C-3/behavior",
        "behavior.",
        &["sentences", "takes"],
    ),
    ("components/C-3/checks", "checks.", &["alone", "joined"]),
    ("components/C-3/use/0", "use[0].", &["text", "points"]),
    (
        "sharedRules/R-7",
        "",
        &[
            "number",
            "name",
            "koreanName",
            "standing",
            "about",
            "text",
            "criterion",
        ],
    ),
    ("tokens/size-row", "", &["name", "use"]),
    (
        "tokens/color-text-primary",
        "",
        &["name", "use", "standsOn"],
    ),
    (
        "joiningRules/J-1",
        "",
        &["number", "name", "koreanName", "standing", "text", "joins"],
    ),
];

fn told_name((list, called): (&str, &str), missing: &str) -> String {
    let mut catalogue = Json::read(COMMITTED);
    let items = catalogue.at(list).items();
    let place = 1 + items
        .iter()
        .position(|item| {
            let mut item = item.clone();
            let entries = item.entries();
            let is_called = |key: &str| entries.get(key) == Some(&Json::Text(called.to_owned()));
            is_called("number") || is_called("name")
        })
        .unwrap();
    let Json::Text(name) = catalogue.at(&format!("{list}/{called}/name")).clone() else {
        panic!("{called} has no name");
    };
    match (list, missing) {
        ("tokens", "name") => format!("the entry {place} of `tokens`"),
        ("tokens", _) => format!("T-{called} ({called})"),
        (_, "number") => format!("{name} of `{list}`"),
        (_, "name") => called.to_owned(),
        _ => format!("{called} ({name})"),
    }
}

fn entry_in(path: &str) -> (&str, &str) {
    let (list, rest) = path.split_once('/').unwrap();
    (list, rest.split('/').next().unwrap())
}

#[test]
fn the_committed_catalogue_has_no_fault_and_a_list_under_each_key() {
    let mut catalogue = Json::read(COMMITTED);
    let lists = catalogue.entries();

    assert_eq!(faults_with_the_default(&shipped()), Vec::<String>::new());
    assert_eq!(lists.len(), KEYS.len());
    for key in KEYS {
        assert!(matches!(lists.get(key), Some(Json::List(_))), "{key}");
    }
    assert_eq!(ListName::ALL.map(ListName::key), KEYS);
}

#[test]
fn a_key_that_is_missing_is_named_with_its_entry() {
    for (path, start, keys) in OBJECTS {
        for key in keys {
            let faults = faults_after(|catalogue| catalogue.take_out(&format!("{path}/{key}")));

            let missing = if start.is_empty() { *key } else { "" };
            let entry = told_name(entry_in(path), missing);
            assert_told(
                &faults,
                &format!("{entry}: the key `{start}{key}` is missing"),
            );
        }
    }
}

#[test]
fn a_key_that_no_table_gives_is_named_with_its_entry() {
    let places = OBJECTS.map(|(path, start, _)| (path, start, "note"));
    let of_other_entries = [
        ("sharedRules/R-4", "", "tokens"),
        ("patterns/P-1/behavior", "behavior.", "takes"),
    ];
    for (path, start, key) in places.into_iter().chain(of_other_entries) {
        let faults = faults_with(&format!("{path}/{key}"), "[]");

        let entry = told_name(entry_in(path), "");
        assert_eq!(faults, [format!("{entry}: it holds no key `{start}{key}`")]);
    }
}

#[test]
fn a_file_that_is_no_such_object_gives_one_fault() {
    let changed = |change: &dyn Fn(&mut Json)| {
        let mut catalogue = Json::read(COMMITTED);
        change(&mut catalogue);
        catalogue.bytes()
    };
    let files = [
        b"[]".to_vec(),
        b"[[], [], [], [], [], [], [], []]".to_vec(),
        br#"{ "services": [{ "number": "G-"#.to_vec(),
        [br#"{ "services": [""#.as_slice(), &[0xff], br#""] }"#].concat(),
        changed(&|catalogue| {
            catalogue.entries().remove("tokens").unwrap();
        }),
        changed(&|catalogue| {
            let ninth = Json::List(Vec::new());
            catalogue.entries().insert("notes".to_owned(), ninth);
        }),
        changed(&|catalogue| {
            let components = Json::read("{}");
            catalogue
                .entries()
                .insert("components".to_owned(), components);
        }),
        changed(&|catalogue| catalogue.at("services").items().push(Json::Null)),
    ];
    for file in files {
        let faults = faults_in_the_file(&file, &shipped());

        assert_eq!(faults.len(), 1, "{faults:#?}");
        assert!(
            faults[0].starts_with("the file is no catalogue: "),
            "{faults:#?}"
        );
    }
}

#[test]
fn a_value_of_another_type_is_named_with_its_entry_and_its_key() {
    let faults = faults_with("scenarios/S-1/steps", r#""C-1""#);

    assert_eq!(
        faults,
        ["S-1 (Show another tab): the value of `steps` does not fit"]
    );
}
